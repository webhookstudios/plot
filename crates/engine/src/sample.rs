//! Sample workbooks built in code (original content), for the start screen, demos, README
//! screenshots and tests.

use std::sync::Arc;

use plot_model::{Sheet, Workbook};
use serde_json::json;

use crate::{DocState, Session};

pub const SAMPLES: &[(&str, &str)] = &[
    ("budget", "Household Budget"),
    ("invoice", "Invoice"),
    ("project", "Project Tracker"),
    ("schedule", "Weekly Schedule"),
    ("inventory", "Inventory"),
    ("expenses", "Expense Report"),
    ("sales", "Quarterly Sales Dashboard"),
    ("grades", "Gradebook"),
];

pub fn title(name: &str) -> String {
    SAMPLES.iter().find(|(n, _)| *n == name).map(|(_, t)| t.to_string()).unwrap_or_else(|| "Sample".into())
}

/// Builds a sample by replaying commands (so samples also exercise the command layer).
pub fn build(name: &str) -> Option<Workbook> {
    let mut s = Session::new();
    let mut wb = Workbook::new();
    if let Some(sh) = wb.sheet_mut(0) {
        sh.name = match name {
            "budget" => "Budget".into(),
            "sales" => "Sales".into(),
            "grades" => "Grades".into(),
            "invoice" => "Invoice".into(),
            "project" => "Tasks".into(),
            "schedule" => "Week".into(),
            "inventory" => "Stock".into(),
            "expenses" => "Expenses".into(),
            _ => return None,
        };
    }
    s.add_document(DocState::new(wb, None, title(name), crate::Trust::Local));
    let ok = match name {
        "budget" => budget(&mut s),
        "sales" => sales(&mut s),
        "grades" => grades(&mut s),
        "invoice" => invoice(&mut s),
        "project" => project(&mut s),
        "schedule" => schedule(&mut s),
        "inventory" => inventory(&mut s),
        "expenses" => expenses(&mut s),
        _ => false,
    };
    if !ok {
        return None;
    }
    let mut wb = (*s.doc().ok()?.wb).clone();
    wb.set_active_sheet(0);
    if let Some(sh) = wb.sheet_mut(0) {
        sh.view_active = plot_core::CellRef::default();
    }
    Some(wb)
}

fn run(s: &mut Session, id: &str, p: serde_json::Value) -> bool {
    match s.execute(id, p) {
        Ok(_) => true,
        Err(e) => {
            log::warn!("sample: {id} failed: {e}");
            false
        }
    }
}

fn sales(s: &mut Session) -> bool {
    let rows = json!([
        ["Region", "Q1", "Q2", "Q3", "Q4", "Total", "Growth", "Trend"],
        ["North", 48200, 51340, 56010, 61870],
        ["South", 39150, 37980, 42400, 45120],
        ["East", 55300, 58910, 57230, 63480],
        ["West", 61020, 64400, 70150, 76390],
        ["Central", 28740, 31260, 33980, 36510],
        ["Online", 72410, 81630, 95220, 112840],
    ]);
    let mut ok = run(s, "range.setValues", json!({"range": "B4", "values": rows}));
    ok &= run(s, "range.setValues", json!({"range": "B2", "values": [["Quarterly Sales Dashboard"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B2", "name": "Title"}));
    ok &= run(s, "range.setValues", json!({"range": "B3", "values": [["Fiscal year 2026 · all figures in USD"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B3", "name": "Explanatory Text"}));
    for r in 5..=10 {
        ok &= run(s, "cell.set", json!({"cell": format!("G{r}"), "input": format!("=SUM(C{r}:F{r})")}));
        ok &= run(s, "cell.set", json!({"cell": format!("H{r}"), "input": format!("=F{r}/C{r}-1")}));
        ok &= run(s, "insert.sparkline", json!({"range": format!("C{r}:F{r}"), "location": format!("I{r}"), "type": "line", "markers": true}));
    }
    ok &= run(s, "insert.table", json!({"range": "B4:I10", "style": "TableStyleMedium2", "name": "Sales"}));
    ok &= run(s, "table.totalRow", json!({"table": "Sales", "on": true}));
    for col in ["Q1", "Q2", "Q3", "Q4", "Total"] {
        ok &= run(s, "table.totalFunction", json!({"table": "Sales", "column": col, "function": "sum"}));
    }
    ok &= run(s, "table.totalFunction", json!({"table": "Sales", "column": "Growth", "function": "average"}));
    ok &= run(s, "table.totalFunction", json!({"table": "Sales", "column": "Trend", "function": "none"}));
    ok &= run(s, "home.numberFormat", json!({"range": "C5:G11", "code": "\"$\"#,##0"}));
    ok &= run(s, "home.numberFormat", json!({"range": "H5:H11", "code": "0.0%"}));
    ok &= run(s, "home.conditionalFormat", json!({"range": "G5:G10", "rule": {"type": "dataBar", "color": "#5B9BD5"}}));
    ok &= run(s, "home.conditionalFormat", json!({"range": "H5:H10", "rule": {"type": "iconSet", "set": "3Arrows"}}));
    ok &= run(s, "home.columnWidth", json!({"cols": "A:A", "width": 20}));
    ok &= run(s, "home.columnWidth", json!({"cols": "B:B", "width": 132}));
    ok &= run(s, "home.columnWidth", json!({"cols": "C:G", "width": 84}));
    ok &= run(s, "home.columnWidth", json!({"cols": "H:I", "width": 76}));
    ok &= run(s, "selection.set", json!({"range": "B4:F10"}));
    ok &= run(s, "insert.chart", json!({"type": "column", "title": "Revenue by Region", "at": "K3", "width": 460, "height": 270}));
    ok &= run(s, "selection.set", json!({"range": "B4:B10"}));
    // Pie of totals.
    ok &=
        run(s, "insert.chart", json!({"range": "B4:B10", "type": "pie", "title": "Share of Annual Total", "at": "K19", "width": 460, "height": 260}));
    if let Ok(d) = s.doc_mut() {
        let wb = Arc::make_mut(&mut d.wb);
        if let Some(sh) = wb.sheet_mut(0)
            && let Some(c) = sh.charts.last_mut()
        {
            c.series = vec![plot_model::Series {
                name: Some("Sales!$G$4".into()),
                categories: Some("Sales!$B$5:$B$10".into()),
                values: "Sales!$G$5:$G$10".into(),
                bubble_sizes: None,
                color: None,
                secondary: false,
                kind: None,
                quartiles: Default::default(),
                smooth: false,
                trendlines: Vec::new(),
            }];
        }
    }
    ok &= run(s, "range.setValues", json!({"range": "B14", "values": [["Best region"], ["Average quarter"], ["Online share"], ["Year-over-year"]]}));
    ok &= run(s, "cell.set", json!({"cell": "C14", "input": "=INDEX(Sales[Region],MATCH(MAX(Sales[Total]),Sales[Total],0))"}));
    ok &= run(s, "cell.set", json!({"cell": "C15", "input": "=AVERAGE(C5:F10)"}));
    ok &= run(s, "cell.set", json!({"cell": "C16", "input": "=G10/SUM(G5:G10)"}));
    ok &= run(s, "cell.set", json!({"cell": "C17", "input": "=SUM(F5:F10)/SUM(C5:C10)-1"}));
    ok &= run(s, "home.numberFormat", json!({"range": "C15", "code": "\"$\"#,##0"}));
    ok &= run(s, "home.numberFormat", json!({"range": "C16:C17", "code": "0.0%"}));
    ok &= run(s, "home.bold", json!({"range": "B14:B17", "on": true}));
    ok &= run(s, "home.borders", json!({"range": "B14:C17", "preset": "outside"}));
    ok &= run(s, "home.fillColor", json!({"range": "B14:C17", "color": "#F2F7FC"}));
    ok &= run(s, "review.newNote", json!({"cell": "H4", "text": "Q4 vs Q1 growth for each region."}));
    ok &= run(s, "selection.set", json!({"cell": "B2"}));
    ok
}

fn budget(s: &mut Session) -> bool {
    let rows = json!([
        ["Category", "Budget", "Actual", "Difference", "% Used"],
        ["Rent", 1850, 1850],
        ["Groceries", 620, 684.35],
        ["Utilities", 240, 212.8],
        ["Transport", 180, 203.5],
        ["Internet & phone", 95, 95],
        ["Insurance", 210, 210],
        ["Dining out", 200, 265.9],
        ["Entertainment", 120, 88.25],
        ["Savings", 600, 600],
        ["Art supplies", 150, 172.4],
    ]);
    let mut ok = run(s, "range.setValues", json!({"range": "B2", "values": [["Monthly Budget — October 2026"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B2", "name": "Title"}));
    ok &= run(s, "range.setValues", json!({"range": "B4", "values": rows}));
    for r in 5..=14 {
        ok &= run(s, "cell.set", json!({"cell": format!("E{r}"), "input": format!("=C{r}-D{r}")}));
        ok &= run(s, "cell.set", json!({"cell": format!("F{r}"), "input": format!("=D{r}/C{r}")}));
    }
    ok &= run(s, "range.setValues", json!({"range": "B15", "values": [["Total"]]}));
    for c in ["C", "D", "E"] {
        ok &= run(s, "cell.set", json!({"cell": format!("{c}15"), "input": format!("=SUM({c}5:{c}14)")}));
    }
    ok &= run(s, "cell.set", json!({"cell": "F15", "input": "=D15/C15"}));
    ok &= run(s, "home.cellStyle", json!({"range": "B4:F4", "name": "Heading 3"}));
    ok &= run(s, "home.cellStyle", json!({"range": "B15:F15", "name": "Total"}));
    ok &= run(s, "home.numberFormat", json!({"range": "C5:E15", "format": "Accounting"}));
    ok &= run(s, "home.numberFormat", json!({"range": "F5:F15", "code": "0%"}));
    ok &= run(
        s,
        "home.conditionalFormat",
        json!({"range": "E5:E14", "rule": {"type": "cellIs", "operator": "less", "value": 0, "preset": "lightRedFillDarkRedText"}}),
    );
    ok &= run(s, "home.conditionalFormat", json!({"range": "F5:F14", "rule": {"type": "colorScale", "colors": ["#63BE7B", "#FFEB84", "#F8696B"]}}));
    ok &= run(s, "home.columnWidth", json!({"cols": "B:B", "width": 130}));
    ok &= run(s, "home.columnWidth", json!({"cols": "C:E", "width": 90}));
    ok &= run(s, "selection.set", json!({"range": "B4:D14"}));
    ok &= run(s, "insert.chart", json!({"type": "bar", "title": "Budget vs Actual", "at": "H3", "width": 440, "height": 300}));
    ok &= run(s, "view.freezePanes", json!({"cell": "A5"}));
    ok &= run(s, "selection.set", json!({"cell": "B2"}));
    ok
}

fn grades(s: &mut Session) -> bool {
    let rows = json!([
        ["Student", "Essay", "Midterm", "Project", "Final", "Average", "Grade"],
        ["Amara Okafor", 92, 88, 95, 91],
        ["Bruno Silva", 78, 82, 74, 80],
        ["Chen Wei", 85, 91, 89, 94],
        ["Dana Kowalski", 67, 72, 80, 70],
        ["Elif Yılmaz", 98, 95, 97, 99],
        ["Farid Haddad", 74, 69, 71, 77],
        ["Grace Mensah", 88, 84, 90, 86],
        ["Hiro Tanaka", 59, 64, 70, 62],
    ]);
    let mut ok = run(s, "range.setValues", json!({"range": "A1", "values": rows}));
    for r in 2..=9 {
        ok &= run(s, "cell.set", json!({"cell": format!("F{r}"), "input": format!("=AVERAGE(B{r}:E{r})")}));
        ok &= run(
            s,
            "cell.set",
            json!({"cell": format!("G{r}"), "input": format!("=IFS(F{r}>=90,\"A\",F{r}>=80,\"B\",F{r}>=70,\"C\",F{r}>=60,\"D\",TRUE,\"F\")")}),
        );
    }
    ok &= run(s, "home.numberFormat", json!({"range": "F2:F9", "code": "0.0"}));
    ok &= run(s, "insert.table", json!({"range": "A1:G9", "style": "TableStyleLight9", "name": "Grades"}));
    ok &= run(s, "home.columnWidth", json!({"cols": "A:A", "width": 120}));
    ok &= run(
        s,
        "home.conditionalFormat",
        json!({"range": "G2:G9", "rule": {"type": "cellIs", "operator": "equal", "value": "A", "preset": "greenFillDarkGreenText"}}),
    );
    ok &= run(s, "home.conditionalFormat", json!({"range": "F2:F9", "rule": {"type": "dataBar", "color": "#63BE7B"}}));
    ok
}

/// A blank sheet (for callers that need one without a session).
pub fn blank_sheet(name: &str) -> Sheet {
    Sheet::new(name)
}

/// The Sedge teal the templates use for headings and header rows.
const TEAL: &str = "#247268";
/// A pale tint of it for input areas and alternate rows.
const MIST: &str = "#E6F0EE";

/// A title, a muted line under it, and a teal header row with white bold text.
fn heading(s: &mut Session, title: &str, note: &str, header_range: &str) -> bool {
    let mut ok = run(s, "range.setValues", json!({"range": "B2", "values": [[title]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B2", "name": "Title"}));
    ok &= run(s, "home.fontColor", json!({"range": "B2", "color": TEAL}));
    ok &= run(s, "range.setValues", json!({"range": "B3", "values": [[note]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B3", "name": "Explanatory Text"}));
    ok &= run(s, "home.fillColor", json!({"range": header_range, "color": TEAL}));
    ok &= run(s, "home.fontColor", json!({"range": header_range, "color": "#FFFFFF"}));
    ok &= run(s, "home.bold", json!({"range": header_range, "on": true}));
    ok &= run(s, "home.columnWidth", json!({"cols": "A:A", "width": 20}));
    ok
}

fn invoice(s: &mut Session) -> bool {
    let mut ok = run(s, "range.setValues", json!({"range": "B2", "values": [["Invoice"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B2", "name": "Title"}));
    ok &= run(s, "home.fontColor", json!({"range": "B2", "color": TEAL}));
    ok &= run(
        s,
        "range.setValues",
        json!({"range": "B4", "values": [["Your business name"], ["123 Main Street"], ["Springfield, ST 00000"], ["hello@example.com"]]}),
    );
    ok &= run(s, "home.bold", json!({"range": "B4", "on": true}));
    ok &= run(s, "range.setValues", json!({"range": "D4", "values": [["Invoice no."], ["Date"], ["Due"]]}));
    ok &= run(s, "range.setValues", json!({"range": "E4", "values": [["1001"]]}));
    ok &= run(s, "cell.set", json!({"cell": "E5", "input": "12/1/2026"}));
    ok &= run(s, "cell.set", json!({"cell": "E6", "input": "=E5+30"}));
    ok &= run(s, "home.numberFormat", json!({"range": "E5:E6", "code": "mmm d, yyyy"}));
    ok &= run(s, "home.bold", json!({"range": "D4:D6", "on": true}));
    ok &= run(s, "range.setValues", json!({"range": "B9", "values": [["Bill to"], ["Client name"], ["Client address"]]}));
    ok &= run(s, "home.bold", json!({"range": "B9", "on": true}));
    let rows = json!([
        ["Description", "Qty", "Unit price", "Amount"],
        ["Design consultation (hours)", 6, 85],
        ["Logo package", 1, 450],
        ["Printed business cards (box)", 3, 39.5],
        ["", "", ""],
        ["", "", ""],
    ]);
    ok &= run(s, "range.setValues", json!({"range": "B13", "values": rows}));
    for r in 14..=18 {
        ok &= run(s, "cell.set", json!({"cell": format!("E{r}"), "input": format!("=IF(C{r}=\"\",\"\",C{r}*D{r})")}));
    }
    ok &= run(s, "home.fillColor", json!({"range": "B13:E13", "color": TEAL}));
    ok &= run(s, "home.fontColor", json!({"range": "B13:E13", "color": "#FFFFFF"}));
    ok &= run(s, "home.bold", json!({"range": "B13:E13", "on": true}));
    ok &= run(s, "home.borders", json!({"range": "B14:E18", "preset": "inside"}));
    ok &= run(s, "home.borders", json!({"range": "B13:E18", "preset": "outside"}));
    ok &= run(s, "range.setValues", json!({"range": "D20", "values": [["Subtotal"], ["Tax rate"], ["Tax"], ["Total due"]]}));
    ok &= run(s, "cell.set", json!({"cell": "E20", "input": "=SUM(E14:E18)"}));
    ok &= run(s, "cell.set", json!({"cell": "E21", "input": "8%"}));
    ok &= run(s, "cell.set", json!({"cell": "E22", "input": "=E20*E21"}));
    ok &= run(s, "cell.set", json!({"cell": "E23", "input": "=E20+E22"}));
    ok &= run(s, "home.numberFormat", json!({"range": "D14:E18", "code": "\"$\"#,##0.00"}));
    ok &= run(s, "home.numberFormat", json!({"range": "E20", "code": "\"$\"#,##0.00"}));
    ok &= run(s, "home.numberFormat", json!({"range": "E22:E23", "code": "\"$\"#,##0.00"}));
    ok &= run(s, "home.bold", json!({"range": "D23:E23", "on": true}));
    ok &= run(s, "home.fillColor", json!({"range": "D23:E23", "color": MIST}));
    ok &= run(s, "home.borders", json!({"range": "D23:E23", "preset": "topBottom"}));
    ok &= run(s, "range.setValues", json!({"range": "B26", "values": [["Thank you for your business. Payment is due within 30 days."]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B26", "name": "Explanatory Text"}));
    ok &= run(s, "home.columnWidth", json!({"cols": "A:A", "width": 20}));
    ok &= run(s, "home.columnWidth", json!({"cols": "B:B", "width": 230}));
    ok &= run(s, "home.columnWidth", json!({"cols": "C:C", "width": 60}));
    ok &= run(s, "home.columnWidth", json!({"cols": "D:E", "width": 100}));
    ok &= run(s, "selection.set", json!({"cell": "B10"}));
    ok
}

fn project(s: &mut Session) -> bool {
    let rows = json!([
        ["Task", "Owner", "Start", "Due", "Status", "Done"],
        ["Kickoff meeting", "Sam", "12/1/2026", "12/1/2026", "Done", 1],
        ["Gather requirements", "Ana", "12/2/2026", "12/8/2026", "Done", 1],
        ["First draft", "Lee", "12/7/2026", "12/18/2026", "In progress", 0.6],
        ["Review with client", "Sam", "12/21/2026", "12/23/2026", "Not started", 0],
        ["Revisions", "Lee", "1/4/2027", "1/12/2027", "Not started", 0],
        ["Budget sign-off", "Ana", "12/14/2026", "12/16/2026", "Blocked", 0.2],
        ["Launch", "Sam", "1/18/2027", "1/18/2027", "Not started", 0],
    ]);
    let mut ok = heading(s, "Project Tracker", "Pick a status from each Status cell's list; Done shows progress as a bar.", "B5:G5");
    ok &= run(s, "range.setValues", json!({"range": "B5", "values": rows}));
    ok &= run(s, "home.fillColor", json!({"range": "B5:G5", "color": TEAL}));
    ok &= run(s, "home.fontColor", json!({"range": "B5:G5", "color": "#FFFFFF"}));
    ok &= run(s, "home.bold", json!({"range": "B5:G5", "on": true}));
    ok &= run(s, "home.numberFormat", json!({"range": "D6:E12", "code": "mmm d"}));
    ok &= run(s, "home.numberFormat", json!({"range": "G6:G12", "code": "0%"}));
    ok &= run(s, "data.validation", json!({"range": "F6:F40", "type": "list", "formula1": "\"Not started,In progress,Blocked,Done\""}));
    ok &= run(
        s,
        "home.conditionalFormat",
        json!({"range": "F6:F40", "rule": {"type": "cellIs", "operator": "equal", "value": "Done", "preset": "greenFill"}}),
    );
    ok &= run(
        s,
        "home.conditionalFormat",
        json!({"range": "F6:F40", "rule": {"type": "cellIs", "operator": "equal", "value": "Blocked", "preset": "lightRedFill"}}),
    );
    ok &= run(s, "home.conditionalFormat", json!({"range": "G6:G40", "rule": {"type": "dataBar", "color": TEAL}}));
    ok &= run(s, "home.borders", json!({"range": "B5:G12", "preset": "all"}));
    ok &= run(s, "range.setValues", json!({"range": "B14", "values": [["Tasks done"], ["Overall progress"]]}));
    ok &= run(s, "cell.set", json!({"cell": "C14", "input": "=COUNTIF(F6:F40,\"Done\")&\" of \"&COUNTA(B6:B40)"}));
    ok &= run(s, "cell.set", json!({"cell": "C15", "input": "=AVERAGE(G6:G12)"}));
    ok &= run(s, "home.numberFormat", json!({"range": "C15", "code": "0%"}));
    ok &= run(s, "home.bold", json!({"range": "B14:B15", "on": true}));
    ok &= run(s, "home.columnWidth", json!({"cols": "B:B", "width": 190}));
    ok &= run(s, "home.columnWidth", json!({"cols": "C:E", "width": 80}));
    ok &= run(s, "home.columnWidth", json!({"cols": "F:F", "width": 100}));
    ok &= run(s, "home.columnWidth", json!({"cols": "G:G", "width": 80}));
    ok &= run(s, "view.freezePanes", json!({"cell": "A6"}));
    ok &= run(s, "selection.set", json!({"cell": "B6"}));
    ok
}

fn schedule(s: &mut Session) -> bool {
    let mut ok = heading(s, "Weekly Schedule", "Type into any slot; Saturday and Sunday are on the right.", "B5:I5");
    ok &= run(
        s,
        "range.setValues",
        json!({"range": "B5", "values": [["Time", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]]}),
    );
    let times: Vec<Vec<String>> = (8..=18).map(|h| vec![format!("{}:00", h)]).collect();
    ok &= run(s, "range.setValues", json!({"range": "B6", "values": times}));
    ok &= run(s, "home.numberFormat", json!({"range": "B6:B16", "code": "h:mm AM/PM"}));
    for (cell, text) in [
        ("C6", "Team stand-up"),
        ("E6", "Team stand-up"),
        ("G6", "Team stand-up"),
        ("C8", "Focus time"),
        ("D9", "Client call"),
        ("F10", "Lunch with Ana"),
        ("E13", "Design review"),
        ("G14", "Week wrap-up"),
        ("H8", "Gym"),
        ("I10", "Family brunch"),
    ] {
        ok &= run(s, "cell.set", json!({"cell": cell, "input": text}));
    }
    for r in (7..=16).step_by(2) {
        ok &= run(s, "home.fillColor", json!({"range": format!("C{r}:I{r}"), "color": "#F4F8F7"}));
    }
    ok &= run(s, "home.fillColor", json!({"range": "H6:I16", "color": MIST}));
    ok &= run(s, "home.bold", json!({"range": "B6:B16", "on": true}));
    ok &= run(s, "home.fontColor", json!({"range": "B6:B16", "color": TEAL}));
    ok &= run(s, "home.borders", json!({"range": "B5:I16", "preset": "all"}));
    ok &= run(s, "home.rowHeight", json!({"rows": "6:16", "height": 24}));
    ok &= run(s, "home.columnWidth", json!({"cols": "B:B", "width": 80}));
    ok &= run(s, "home.columnWidth", json!({"cols": "C:I", "width": 110}));
    ok &= run(s, "selection.set", json!({"cell": "C7"}));
    ok
}

fn inventory(s: &mut Session) -> bool {
    let rows = json!([
        ["Item", "SKU", "Category", "In stock", "Reorder at", "Unit cost", "Stock value", "Reorder"],
        ["Notebook, A5 lined", "NB-A5L", "Paper", 140, 50, 2.4],
        ["Gel pen, black", "PN-GB", "Pens", 35, 60, 0.85],
        ["Sticky notes, 3x3", "SN-33", "Paper", 220, 80, 1.1],
        ["Stapler, desktop", "ST-D", "Tools", 12, 10, 7.5],
        ["Highlighter set", "HL-4", "Pens", 18, 25, 3.2],
        ["Printer paper, ream", "PP-R", "Paper", 64, 40, 4.75],
        ["Scissors, 8 inch", "SC-8", "Tools", 9, 10, 5.9],
        ["Binder clips, box", "BC-B", "Tools", 30, 20, 2.15],
    ]);
    let mut ok = heading(s, "Inventory", "Stock value and the reorder flag update as counts change.", "B5:I5");
    ok &= run(s, "range.setValues", json!({"range": "B5", "values": rows}));
    for r in 6..=13 {
        ok &= run(s, "cell.set", json!({"cell": format!("H{r}"), "input": format!("=E{r}*G{r}")}));
        ok &= run(s, "cell.set", json!({"cell": format!("I{r}"), "input": format!("=IF(E{r}<=F{r},\"Reorder\",\"\")")}));
    }
    ok &= run(s, "insert.table", json!({"range": "B5:I13", "style": "TableStyleLight9", "name": "Stock"}));
    ok &= run(s, "home.fillColor", json!({"range": "B5:I5", "color": TEAL}));
    ok &= run(s, "home.fontColor", json!({"range": "B5:I5", "color": "#FFFFFF"}));
    ok &= run(s, "table.totalRow", json!({"table": "Stock", "on": true}));
    ok &= run(s, "table.totalFunction", json!({"table": "Stock", "column": "Stock value", "function": "sum"}));
    ok &= run(s, "table.totalFunction", json!({"table": "Stock", "column": "In stock", "function": "sum"}));
    ok &= run(s, "table.totalFunction", json!({"table": "Stock", "column": "Reorder", "function": "none"}));
    ok &= run(s, "home.numberFormat", json!({"range": "G6:H14", "code": "\"$\"#,##0.00"}));
    ok &= run(
        s,
        "home.conditionalFormat",
        json!({"range": "I6:I13", "rule": {"type": "cellIs", "operator": "equal", "value": "Reorder", "preset": "lightRedFillDarkRedText"}}),
    );
    ok &= run(s, "home.conditionalFormat", json!({"range": "E6:E13", "rule": {"type": "dataBar", "color": TEAL}}));
    ok &= run(s, "home.columnWidth", json!({"cols": "B:B", "width": 170}));
    ok &= run(s, "home.columnWidth", json!({"cols": "C:D", "width": 80}));
    ok &= run(s, "home.columnWidth", json!({"cols": "E:I", "width": 100}));
    ok &= run(s, "selection.set", json!({"cell": "E6"}));
    ok
}

fn expenses(s: &mut Session) -> bool {
    let rows = json!([
        ["Date", "Category", "Description", "Amount"],
        ["11/3/2026", "Travel", "Train to client site", 64.5],
        ["11/3/2026", "Meals", "Lunch with client", 38.2],
        ["11/7/2026", "Supplies", "Printer ink", 42.99],
        ["11/12/2026", "Travel", "Taxi from airport", 31],
        ["11/12/2026", "Lodging", "Hotel, two nights", 296],
        ["11/13/2026", "Meals", "Team dinner", 118.4],
        ["11/20/2026", "Software", "Design app subscription", 24],
        ["11/25/2026", "Supplies", "Shipping boxes", 19.75],
    ]);
    let mut ok = heading(s, "Expense Report", "November 2026 · pick a category from each cell's list.", "B5:E5");
    ok &= run(s, "range.setValues", json!({"range": "B5", "values": rows}));
    ok &= run(s, "home.fillColor", json!({"range": "B5:E5", "color": TEAL}));
    ok &= run(s, "home.fontColor", json!({"range": "B5:E5", "color": "#FFFFFF"}));
    ok &= run(s, "home.bold", json!({"range": "B5:E5", "on": true}));
    ok &= run(s, "home.numberFormat", json!({"range": "B6:B13", "code": "mmm d"}));
    ok &= run(s, "home.numberFormat", json!({"range": "E6:E14", "code": "\"$\"#,##0.00"}));
    ok &= run(s, "data.validation", json!({"range": "C6:C40", "type": "list", "formula1": "\"Travel,Lodging,Meals,Supplies,Software,Other\""}));
    ok &= run(s, "home.borders", json!({"range": "B5:E13", "preset": "all"}));
    ok &= run(s, "range.setValues", json!({"range": "D14", "values": [["Total"]]}));
    ok &= run(s, "cell.set", json!({"cell": "E14", "input": "=SUM(E6:E13)"}));
    ok &= run(s, "home.bold", json!({"range": "D14:E14", "on": true}));
    ok &= run(s, "home.fillColor", json!({"range": "D14:E14", "color": MIST}));
    let cats = ["Travel", "Lodging", "Meals", "Supplies", "Software"];
    ok &= run(s, "range.setValues", json!({"range": "G5", "values": [["Category", "Spent"]]}));
    ok &= run(s, "home.fillColor", json!({"range": "G5:H5", "color": TEAL}));
    ok &= run(s, "home.fontColor", json!({"range": "G5:H5", "color": "#FFFFFF"}));
    ok &= run(s, "home.bold", json!({"range": "G5:H5", "on": true}));
    for (i, c) in cats.iter().enumerate() {
        let r = 6 + i;
        ok &= run(s, "cell.set", json!({"cell": format!("G{r}"), "input": c}));
        ok &= run(s, "cell.set", json!({"cell": format!("H{r}"), "input": format!("=SUMIF($C$6:$C$40,G{r},$E$6:$E$40)")}));
    }
    ok &= run(s, "home.numberFormat", json!({"range": "H6:H10", "code": "\"$\"#,##0.00"}));
    ok &= run(s, "home.borders", json!({"range": "G5:H10", "preset": "all"}));
    ok &= run(
        s,
        "insert.chart",
        json!({"range": "G5:H10", "type": "doughnut", "title": "Spending by category", "at": "G13", "width": 340, "height": 240}),
    );
    ok &= run(s, "home.columnWidth", json!({"cols": "B:B", "width": 70}));
    ok &= run(s, "home.columnWidth", json!({"cols": "C:C", "width": 90}));
    ok &= run(s, "home.columnWidth", json!({"cols": "D:D", "width": 200}));
    ok &= run(s, "home.columnWidth", json!({"cols": "E:E", "width": 90}));
    ok &= run(s, "home.columnWidth", json!({"cols": "G:H", "width": 90}));
    ok &= run(s, "selection.set", json!({"cell": "B6"}));
    ok
}
