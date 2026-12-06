//! What the Assistant may do with the open workbook: read it (an outline, a range, a search, the
//! accessibility check, the list of commands), and propose changes as steps of registered
//! commands. An approved proposal runs inside one undo group, so it is one undo step, and if any
//! step fails every step is taken back.

use gridcraft_engine::core::{CellRef, RangeRef};
use serde_json::{Value, json};

use crate::SheetApp;

/// Most cells one `read_range` call returns.
const MAX_CELLS: usize = 2000;
/// Most matches one `find_cells` call returns.
const MAX_MATCHES: usize = 100;
/// Most commands one `list_commands` call returns.
const MAX_COMMANDS: usize = 40;

/// The tools offered to the model, in the Messages API's tool format.
pub fn tools_schema() -> Value {
    json!([
        {
            "name": "read_workbook",
            "description": "An outline of the open workbook: its sheets (name, used range, tables, charts), the active sheet and selection, and the defined names. Call this first.",
            "input_schema": {"type": "object", "properties": {}, "additionalProperties": false}
        },
        {
            "name": "read_range",
            "description": "The cells of a range on a sheet: each non-empty cell's address, shown value and formula (if any). At most 2000 cells; read large sheets in parts.",
            "input_schema": {
                "type": "object",
                "properties": {
                    "sheet": {"type": "string", "description": "Sheet name; the active sheet when left out."},
                    "range": {"type": "string", "description": "A1-style range such as A1:F40, or a single cell."}
                },
                "required": ["range"],
                "additionalProperties": false
            }
        },
        {
            "name": "find_cells",
            "description": "Cells on any sheet whose shown value or formula contains the text (case-insensitive). At most 100 matches.",
            "input_schema": {
                "type": "object",
                "properties": {"text": {"type": "string"}, "sheet": {"type": "string", "description": "Only this sheet."}},
                "required": ["text"],
                "additionalProperties": false
            }
        },
        {
            "name": "check_accessibility",
            "description": "The workbook's accessibility issues (missing alt text, merged cells, default sheet names, low-contrast text and so on).",
            "input_schema": {"type": "object", "properties": {}, "additionalProperties": false}
        },
        {
            "name": "list_commands",
            "description": "Commands Plot can run, with their parameters, matching a search such as \"sort\", \"chart\", \"number format\" or \"conditional\". Use it to find the command for each step before proposing changes.",
            "input_schema": {
                "type": "object",
                "properties": {"query": {"type": "string"}},
                "required": ["query"],
                "additionalProperties": false
            }
        },
        {
            "name": "propose_changes",
            "description": "Propose changes to the workbook. The user sees the summary and each change's explanation, then applies or rejects them; all steps run as one undo step, and if one fails none are kept. Each step runs one command from list_commands with its params (cell values: cell.set {cell, input}; ranges: range.setValues {range, values}). Select the target first where a command works on the selection (selection.set {range, sheet?}). Commands that open, save or export files are not allowed.",
            "input_schema": {
                "type": "object",
                "properties": {
                    "summary": {"type": "string"},
                    "changes": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "explanation": {"type": "string"},
                                "steps": {
                                    "type": "array",
                                    "items": {
                                        "type": "object",
                                        "properties": {"command": {"type": "string"}, "params": {"type": "object"}},
                                        "required": ["command"]
                                    }
                                }
                            },
                            "required": ["explanation", "steps"]
                        }
                    }
                },
                "required": ["summary", "changes"],
                "additionalProperties": false
            }
        }
    ])
}

/// Runs one of the reading tools.
pub fn run_read_tool(app: &mut SheetApp, name: &str, input: &Value) -> Result<String, String> {
    let out = match name {
        "read_workbook" => read_workbook(app)?,
        "read_range" => read_range(app, input)?,
        "find_cells" => find_cells(app, input)?,
        "check_accessibility" => app.session.execute("review.checkAccessibility", json!({})).map_err(|e| e.to_string())?,
        "list_commands" => list_commands(app, input),
        other => return Err(format!("there is no tool named `{other}`")),
    };
    Ok(out.to_string())
}

fn read_workbook(app: &SheetApp) -> Result<Value, String> {
    let d = app.session.active().ok_or("no workbook is open")?;
    let wb = &d.wb;
    let sheets: Vec<Value> = wb
        .sheets
        .iter()
        .map(|sh| {
            json!({
                "name": sh.name,
                "usedRange": sh.used_range().map(|r| r.a1()),
                "tables": sh.tables.iter().map(|t| json!({"name": t.name, "range": t.range.a1()})).collect::<Vec<_>>(),
                "charts": sh.charts.len(),
            })
        })
        .collect();
    let names: Vec<Value> = wb.names.iter().map(|n| json!({"name": n.name, "refersTo": n.formula})).collect();
    Ok(json!({
        "title": d.display_title(),
        "sheets": sheets,
        "activeSheet": wb.active().map(|s| s.name.clone()),
        "selection": d.selection.a1(),
        "names": names,
    }))
}

fn sheet_index(app: &SheetApp, name: Option<&str>) -> Result<usize, String> {
    let d = app.session.active().ok_or("no workbook is open")?;
    match name {
        None => Ok(d.wb.active_sheet()),
        Some(n) => d.wb.sheets.iter().position(|s| s.name.eq_ignore_ascii_case(n)).ok_or_else(|| format!("there is no sheet named `{n}`")),
    }
}

fn read_range(app: &SheetApp, input: &Value) -> Result<Value, String> {
    let si = sheet_index(app, input["sheet"].as_str())?;
    let text = input["range"].as_str().ok_or("`range` is required")?;
    let range = RangeRef::parse(text).or_else(|| CellRef::parse(text).map(RangeRef::cell)).ok_or_else(|| format!("`{text}` is not a range"))?;
    let d = app.session.active().ok_or("no workbook is open")?;
    let sh = d.wb.sheet(si).ok_or("the sheet is gone")?;
    let mut cells = Vec::new();
    let mut truncated = false;
    'rows: for row in range.start.row..=range.end.row {
        for col in range.start.col..=range.end.col {
            let c = CellRef::new(row, col);
            let Some(cell) = sh.cell(c) else { continue };
            if cells.len() >= MAX_CELLS {
                truncated = true;
                break 'rows;
            }
            let value = sh.value(c);
            let shown = gridcraft_engine::display::format(&value, d.wb.styles.get(sh.style_id(c)).num_fmt.as_str(), &d.wb).text;
            let mut entry = json!({"cell": c.a1(), "value": shown});
            if let Some(f) = &cell.formula {
                entry["formula"] = json!(format!("={}", f.text));
            }
            cells.push(entry);
        }
    }
    Ok(json!({"sheet": sh.name, "range": range.a1(), "cells": cells, "truncated": truncated}))
}

fn find_cells(app: &SheetApp, input: &Value) -> Result<Value, String> {
    let needle = input["text"].as_str().ok_or("`text` is required")?.to_lowercase();
    if needle.is_empty() {
        return Err("`text` is empty".into());
    }
    let only = input["sheet"].as_str().map(|n| sheet_index(app, Some(n))).transpose()?;
    let d = app.session.active().ok_or("no workbook is open")?;
    let mut matches = Vec::new();
    for (_, sh) in d.wb.sheets.iter().enumerate().filter(|(i, _)| only.is_none_or(|o| o == *i)) {
        for (c, cell) in sh.cells.iter() {
            let shown = gridcraft_engine::display::format(&sh.value(c), d.wb.styles.get(sh.style_id(c)).num_fmt.as_str(), &d.wb).text;
            let formula = cell.formula.as_ref().map(|f| f.text.clone());
            if shown.to_lowercase().contains(&needle) || formula.as_ref().is_some_and(|f| f.to_lowercase().contains(&needle)) {
                matches.push(json!({"sheet": sh.name, "cell": c.a1(), "value": shown, "formula": formula.map(|f| format!("={f}"))}));
                if matches.len() >= MAX_MATCHES {
                    return Ok(json!({"matches": matches, "truncated": true}));
                }
            }
        }
    }
    Ok(json!({"matches": matches, "truncated": false}))
}

fn list_commands(app: &SheetApp, input: &Value) -> Value {
    let query = input["query"].as_str().unwrap_or_default().to_lowercase();
    let words: Vec<&str> = query.split_whitespace().collect();
    let found: Vec<Value> = app
        .session
        .commands()
        .into_iter()
        .filter(|c| allowed(c.id))
        .filter(|c| {
            let hay = format!("{} {} {} {}", c.id, c.label, c.menu.join(" "), c.params).to_lowercase();
            words.iter().all(|w| hay.contains(w))
        })
        .take(MAX_COMMANDS)
        .map(|c| json!({"command": c.id, "label": c.label, "params": c.params, "available": c.enabled}))
        .collect();
    json!({"commands": found})
}

/// Commands a proposal may not run: files, the app, macros and scripts, and the clipboard.
fn allowed(id: &str) -> bool {
    const DENIED: [&str; 9] = ["file.", "app.", "ui.", "macro.", "automate.", "python.", "edit.copy", "edit.cut", "edit.paste"];
    !DENIED.iter().any(|p| id.starts_with(p)) && !matches!(id, "insert.picture" | "data.getData" | "data.refreshAll")
}

/// Whether `params` names a file (a path or URL to read or write), which proposals may not do.
fn names_a_file(params: &Value) -> bool {
    match params {
        Value::Object(m) => m.iter().any(|(k, v)| matches!(k.as_str(), "path" | "file" | "filename" | "url" | "folder") || names_a_file(v)),
        Value::Array(a) => a.iter().any(names_a_file),
        _ => false,
    }
}

/// Checks a proposal's steps before anything runs: every command exists and is allowed.
pub fn check_proposal(input: &Value) -> Result<(), String> {
    let ids: Vec<&str> = gridcraft_engine::cmd::command_specs().iter().map(|c| c.id).collect();
    for change in input["changes"].as_array().into_iter().flatten() {
        for step in change["steps"].as_array().into_iter().flatten() {
            let id = step["command"].as_str().ok_or("every step needs a `command`")?;
            if !ids.contains(&id) {
                return Err(format!("`{id}` is not a command; find one with list_commands"));
            }
            if !allowed(id) || names_a_file(&step["params"]) {
                return Err(format!(
                    "`{id}` isn't allowed in a proposal: the Assistant can't open, save, export or read files, run macros or use the clipboard"
                ));
            }
        }
    }
    Ok(())
}

/// Runs an approved proposal as one undo step. On the first failing step every step is taken
/// back, and the result says which step failed.
pub fn apply_proposal(app: &mut SheetApp, input: &Value) -> Value {
    if let Err(e) = check_proposal(input) {
        return json!({"applied": false, "error": e});
    }
    let summary = input["summary"].as_str().unwrap_or("Assistant changes");
    let label = format!("Assistant: {summary}");
    let token = match app.session.group_begin(&label) {
        Ok(t) => t,
        Err(e) => return json!({"applied": false, "error": e.to_string()}),
    };
    let mut ran = 0usize;
    for (ci, change) in input["changes"].as_array().into_iter().flatten().enumerate() {
        for (si, step) in change["steps"].as_array().into_iter().flatten().enumerate() {
            let id = step["command"].as_str().unwrap_or_default();
            let params = if step["params"].is_object() { step["params"].clone() } else { json!({}) };
            if let Err(e) = app.session.execute(id, params) {
                let _ = app.session.group_rollback(token);
                return json!({
                    "applied": false,
                    "error": format!("change {} step {} ({id}) failed: {e}; nothing was changed", ci + 1, si + 1),
                });
            }
            ran += 1;
        }
    }
    match app.session.group_end(token) {
        Ok(changed) => json!({"applied": true, "steps": ran, "changed": changed}),
        Err(e) => json!({"applied": false, "error": e.to_string()}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> SheetApp {
        let mut s = gridcraft_engine::Session::new();
        s.new_workbook();
        s.execute("range.setValues", json!({"range": "A1", "values": [["Item", "Cost"], ["Rent", 1200], ["Food", 300]]})).unwrap();
        s.execute("cell.set", json!({"cell": "B4", "input": "=SUM(B2:B3)"})).unwrap();
        SheetApp::new(s, Default::default())
    }

    #[test]
    fn reading_tools_see_values_and_formulas() {
        let mut a = app();
        let r: Value = serde_json::from_str(&run_read_tool(&mut a, "read_range", &json!({"range": "A1:B4"})).unwrap()).unwrap();
        let cells = r["cells"].as_array().unwrap();
        assert!(cells.iter().any(|c| c["cell"] == "B4" && c["formula"] == "=SUM(B2:B3)" && c["value"] == "1500"));
        let f: Value = serde_json::from_str(&run_read_tool(&mut a, "find_cells", &json!({"text": "rent"})).unwrap()).unwrap();
        assert_eq!(f["matches"][0]["cell"], "A2");
        assert!(run_read_tool(&mut a, "read_range", &json!({"range": "A1", "sheet": "Nope"})).is_err());
    }

    #[test]
    fn a_proposal_is_one_undo_step_and_a_failing_step_keeps_nothing() {
        let mut a = app();
        let undo_before = a.session.active().unwrap().undo.len();
        let good = json!({"summary": "Add a total label", "changes": [{"explanation": "Label", "steps": [
            {"command": "cell.set", "params": {"cell": "A4", "input": "Total"}},
            {"command": "cell.set", "params": {"cell": "A5", "input": "Done"}}
        ]}]});
        assert_eq!(apply_proposal(&mut a, &good)["applied"], true);
        assert_eq!(a.session.active().unwrap().undo.len(), undo_before + 1, "both steps are one undo step");
        let bad = json!({"summary": "Broken", "changes": [{"explanation": "x", "steps": [
            {"command": "cell.set", "params": {"cell": "C1", "input": "kept?"}},
            {"command": "cell.set", "params": {"cell": "not a cell", "input": "x"}}
        ]}]});
        assert_eq!(apply_proposal(&mut a, &bad)["applied"], false);
        let sh = a.session.active().unwrap().wb.active().unwrap();
        assert!(sh.cell(CellRef::parse("C1").unwrap()).is_none(), "the first step was taken back");
    }

    #[test]
    fn proposals_cannot_touch_files() {
        for step in [json!({"command": "file.save"}), json!({"command": "cell.set", "params": {"cell": "A1", "path": "/etc/passwd"}})] {
            let p = json!({"summary": "x", "changes": [{"explanation": "x", "steps": [step]}]});
            assert!(check_proposal(&p).is_err(), "{p}");
        }
    }
}
