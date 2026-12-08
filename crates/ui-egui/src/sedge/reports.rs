//! Readable layouts for the dialogs that report on the workbook: Comments, Workbook Statistics,
//! Check Accessibility, Error Checking and Evaluate Formula. Each reads the same command result
//! the dialog already holds (or the sheet's comments) and lays it out as rows, with a button to
//! go to each cell or sheet it names.

use egui::{RichText, Ui};
use serde_json::{Value as Json, json};

use crate::SheetApp;
use crate::theme::{self, Tokens};

/// Draws the report for dialog `name` from `result`; true when the dialog should close (the user
/// went to a cell).
pub fn show(app: &mut SheetApp, ui: &mut Ui, name: &str, result: Option<&Json>) -> bool {
    let mut close = false;
    egui::ScrollArea::vertical().max_height(380.0).auto_shrink([false, true]).show(ui, |ui| {
        close = match name {
            "comments" => comments(app, ui),
            "statistics" => {
                statistics(app, ui, result);
                false
            }
            "accessibility" => accessibility(app, ui, result),
            "errorChecking" => errors(app, ui, result),
            "evaluateFormula" => {
                evaluate(app, ui, result);
                false
            }
            _ => false,
        };
    });
    close
}

fn muted(ui: &mut Ui, text: &str) {
    let t = Tokens::get(ui.ctx());
    ui.label(RichText::new(text).font(theme::ui_font(12.5)).color(t.text_dim));
}

/// An empty report: a check mark and what was looked for.
fn all_clear(ui: &mut Ui, text: &str) {
    let t = Tokens::get(ui.ctx());
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        crate::icons::paint(
            ui.painter(),
            egui::Rect::from_min_size(ui.cursor().min + egui::vec2(0.0, 2.0), egui::vec2(16.0, 16.0)),
            crate::icons::Icon::Check,
            t.accent,
        );
        ui.add_space(22.0);
        ui.label(RichText::new(text).font(theme::ui_font(13.5)).color(t.text));
    });
    ui.add_space(8.0);
}

/// A card: a heading line with an optional Go to button, then detail lines. Returns whether Go to
/// was clicked.
fn card(ui: &mut Ui, heading: &str, details: &[String], go: Option<&str>) -> bool {
    let t = Tokens::get(ui.ctx());
    let mut clicked = false;
    egui::Frame::new()
        .fill(t.input_bg)
        .stroke(egui::Stroke::new(1.0, t.ribbon_border))
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(heading).font(theme::ui_bold(13.0)).color(t.text));
                if let Some(label) = go {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(label).clicked() {
                            clicked = true;
                        }
                    });
                }
            });
            for d in details {
                ui.add(egui::Label::new(RichText::new(d).font(theme::ui_font(12.5)).color(t.text)).wrap());
            }
        });
    ui.add_space(6.0);
    clicked
}

/// Selects `cell` on the sheet named `sheet` (the active sheet when `None`).
fn go_to(app: &mut SheetApp, sheet: Option<&str>, cell: &str) {
    let index = sheet.and_then(|n| app.session.active().and_then(|d| d.wb.sheets.iter().position(|s| s.name == n)));
    let mut p = json!({"range": cell});
    if let Some(i) = index {
        p["sheet"] = json!(i);
    }
    app.run_or_alert("selection.set", p);
    app.grid.ensure_visible = true;
}

fn comments(app: &mut SheetApp, ui: &mut Ui) -> bool {
    let lang = app.ui.language;
    let list: Vec<(String, String, String)> = app
        .session
        .active()
        .and_then(|d| d.wb.active().map(|s| s.comments.iter().map(|(c, m)| (c.a1(), m.author.clone(), m.text.clone())).collect()))
        .unwrap_or_default();
    if list.is_empty() {
        all_clear(ui, lang.tr("This sheet has no comments or notes."));
        muted(ui, lang.tr("Right-click a cell and choose New Comment, or use Review › New comment."));
        return false;
    }
    let mut target = None;
    for (cell, author, text) in &list {
        let heading = if author.is_empty() { cell.clone() } else { format!("{cell} · {author}") };
        if card(ui, &heading, std::slice::from_ref(text), Some(lang.tr("Go to"))) {
            target = Some(cell.clone());
        }
    }
    if let Some(c) = target {
        go_to(app, None, &c);
        return true;
    }
    false
}

fn statistics(app: &SheetApp, ui: &mut Ui, result: Option<&Json>) {
    let lang = app.ui.language;
    let Some(r) = result else {
        muted(ui, lang.tr("No workbook is open."));
        return;
    };
    let n = |v: &Json| v.as_u64().map_or_else(|| v.as_str().unwrap_or("—").to_string(), |n| n.to_string());
    let sheet_name = r["sheet"]["name"].as_str().unwrap_or_default().to_string();
    egui::Grid::new("plot.statistics").num_columns(3).spacing(egui::vec2(24.0, 6.0)).striped(true).show(ui, |ui| {
        ui.label("");
        ui.label(RichText::new(lang.tr_fill("Sheet {name}", &[("name", &sheet_name)])).font(theme::ui_bold(12.5)));
        ui.label(RichText::new(lang.tr("Workbook")).font(theme::ui_bold(12.5)));
        ui.end_row();
        for (label, sheet_key, book_key) in [
            ("Sheets", None, Some("sheets")),
            ("End of sheet", Some("endOfSheet"), None),
            ("Cells with data", Some("cellsWithData"), Some("cellsWithData")),
            ("Formulas", Some("formulas"), None),
            ("Tables", Some("tables"), Some("tables")),
            ("Charts", Some("charts"), Some("charts")),
            ("Comments", Some("comments"), None),
            ("Names", None, Some("names")),
        ] {
            ui.label(lang.tr(label));
            ui.label(sheet_key.map_or_else(|| "—".to_string(), |k| n(&r["sheet"][k])));
            ui.label(book_key.map_or_else(|| "—".to_string(), |k| n(&r["workbook"][k])));
            ui.end_row();
        }
    });
}

fn accessibility(app: &mut SheetApp, ui: &mut Ui, result: Option<&Json>) -> bool {
    let lang = app.ui.language;
    let issues = result.and_then(Json::as_array).cloned().unwrap_or_default();
    if issues.is_empty() {
        all_clear(ui, lang.tr("No accessibility issues found."));
        return false;
    }
    muted(ui, &lang.tr_fill("{count} things to check, so the workbook reads well with a screen reader.", &[("count", &issues.len().to_string())]));
    ui.add_space(6.0);
    let mut target = None;
    for issue in &issues {
        let kind = issue["issue"].as_str().unwrap_or_default();
        let sheet = issue["sheet"].as_str().unwrap_or_default();
        let (detail, tip) = match kind {
            "Missing alternative text" => (
                issue["object"].as_str().unwrap_or_default().to_string(),
                lang.tr("Right-click the picture and add a short description of what it shows."),
            ),
            "Merged cells" => (
                lang.tr_fill("{count} merged ranges", &[("count", &issue["count"].as_u64().unwrap_or(0).to_string())]),
                lang.tr("Merged cells confuse reading order; Center Across Selection keeps the look without merging."),
            ),
            "Default sheet name" => (String::new(), lang.tr("Give the sheet a name that says what's on it: double-click its tab.")),
            _ => (String::new(), ""),
        };
        let heading = format!("{} · {sheet}", lang.tr(kind));
        let mut lines = Vec::new();
        if !detail.is_empty() {
            lines.push(detail);
        }
        if !tip.is_empty() {
            lines.push(tip.to_string());
        }
        if card(ui, &heading, &lines, Some(lang.tr("Go to"))) {
            target = Some(sheet.to_string());
        }
    }
    if let Some(sheet) = target {
        go_to(app, Some(&sheet), "A1");
        return true;
    }
    false
}

fn errors(app: &mut SheetApp, ui: &mut Ui, result: Option<&Json>) -> bool {
    let lang = app.ui.language;
    let list = result.and_then(|r| r["errors"].as_array()).cloned().unwrap_or_default();
    let circular = result.and_then(|r| r["circular"].as_array()).cloned().unwrap_or_default();
    if list.is_empty() && circular.is_empty() {
        all_clear(ui, lang.tr("No formula errors found."));
        return false;
    }
    let mut target = None;
    for e in &list {
        let (sheet, cell) = (e["sheet"].as_str().unwrap_or_default(), e["cell"].as_str().unwrap_or_default());
        let heading = format!("{} · {sheet}!{cell}", e["error"].as_str().unwrap_or_default());
        let lines: Vec<String> = e["formula"].as_str().map(str::to_string).into_iter().collect();
        if card(ui, &heading, &lines, Some(lang.tr("Go to"))) {
            target = Some((sheet.to_string(), cell.to_string()));
        }
    }
    if !circular.is_empty() {
        ui.add_space(6.0);
        ui.label(RichText::new(lang.tr("Circular references")).font(theme::ui_bold(13.0)));
        muted(ui, lang.tr("These formulas refer back to themselves, directly or through other cells."));
        for c in circular.iter().filter_map(Json::as_str) {
            if let Some((sheet, cell)) = c.rsplit_once('!')
                && card(ui, c, &[], Some(lang.tr("Go to")))
            {
                target = Some((sheet.trim_matches('\'').to_string(), cell.to_string()));
            }
        }
    }
    if let Some((sheet, cell)) = target {
        go_to(app, Some(&sheet), &cell);
        return true;
    }
    false
}

/// A value from the evaluation steps as text.
fn shown(v: &Json) -> String {
    match v {
        Json::Null => "(empty)".into(),
        Json::String(s) => format!("\"{s}\""),
        Json::Object(o) => o.get("error").and_then(Json::as_str).unwrap_or("?").to_string(),
        Json::Array(rows) => format!("{{{} rows}}", rows.len()),
        other => other.to_string(),
    }
}

fn evaluate(app: &SheetApp, ui: &mut Ui, result: Option<&Json>) {
    let lang = app.ui.language;
    let t = Tokens::get(ui.ctx());
    let Some(r) = result.filter(|r| r["formula"].is_string()) else {
        muted(ui, lang.tr("Select a cell with a formula, then open Evaluate Formula again."));
        return;
    };
    ui.label(
        RichText::new(r["formula"].as_str().unwrap_or_default())
            .font(egui::FontId::new(13.0, egui::FontFamily::Name(theme::MONO.into())))
            .color(t.text),
    );
    ui.add_space(8.0);
    egui::Grid::new("plot.evaluate").num_columns(2).spacing(egui::vec2(18.0, 6.0)).striped(true).show(ui, |ui| {
        ui.label(RichText::new(lang.tr("Part")).font(theme::ui_bold(12.5)));
        ui.label(RichText::new(lang.tr("Value")).font(theme::ui_bold(12.5)));
        ui.end_row();
        for step in r["steps"].as_array().into_iter().flatten() {
            ui.label(
                RichText::new(step["expression"].as_str().unwrap_or_default())
                    .font(egui::FontId::new(12.5, egui::FontFamily::Name(theme::MONO.into()))),
            );
            ui.label(shown(&step["value"]));
            ui.end_row();
        }
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(lang.tr("Result")).font(theme::ui_bold(13.0)));
        ui.label(RichText::new(shown(&r["result"])).font(theme::ui_bold(13.0)).color(t.accent));
    });
}
