//! The Sedge shell's icon rail and side panels: opening and closing, controls running their
//! commands, and every panel keeping its controls inside its column.

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use plot_engine::Session;
use serde_json::json;

use crate::common::Harness;

fn harness(session: Session) -> Harness {
    crate::support::harness(session, 4)
}

fn open(h: &mut Harness, tab: &str) {
    h.state_mut().ui.ribbon_tab = tab.into();
    h.state_mut().ui.ribbon_collapsed = false;
    h.run_steps(3);
}

#[test]
fn plot_opens_with_no_panel_and_a_rail_button_opens_and_closes_one() {
    let mut h = crate::support::blank_harness(4);
    assert!(h.query_by_label("Close panel").is_none(), "the sheet starts at full width");
    h.get_by_label("Insert panel").click();
    h.run_steps(3);
    assert!(h.query_by_label("Close panel").is_some(), "the rail opened the Insert panel");
    assert!(h.query_by_label("PivotTable").is_some(), "the panel shows Insert's controls");
    h.get_by_label("Insert panel").click();
    h.run_steps(3);
    assert!(h.query_by_label("Close panel").is_none(), "a second click closes it");
}

#[test]
fn every_panel_keeps_its_controls_inside_its_column() {
    let mut s = crate::support::blank_session();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Name", "Qty"], ["a", 1], ["b", 2]]})).unwrap();
    s.execute("insert.table", json!({"range": "A1:B3", "header": true})).unwrap();
    s.execute("selection.set", json!({"range": "A2"})).unwrap();
    let mut h = harness(s);
    for tab in ["Home", "Insert", "Draw", "Page Layout", "Formulas", "Data", "Review", "View", "Automate", "Table Design"] {
        open(&mut h, tab);
        if tab == "Home" {
            h.state_mut().ui.home_panel = true;
            h.run_steps(3);
        }
        let panel = h.get_by_label("Close panel").rect();
        let mut outside = Vec::new();
        for role in [Role::Button, Role::CheckBox, Role::RadioButton] {
            for n in h.query_all_by_role(role) {
                let r = n.rect();
                // Controls that start in the panel's column (it begins about 313 pt left of the
                // close button's right edge and ends 7 pt right of it), below its heading.
                if r.left() > panel.right() - 320.0 && r.left() < panel.right() && r.top() > panel.bottom() && r.right() > panel.right() + 8.0 {
                    outside.push(format!("{:?} ends at {} past {}", n.value(), r.right(), panel.right() + 8.0));
                }
            }
        }
        assert!(outside.is_empty(), "{tab}: {outside:?}");
    }
}

#[test]
fn a_panel_switch_runs_its_command() {
    let mut h = crate::support::blank_harness(4);
    open(&mut h, "View");
    let shown = |h: &Harness| h.state().session.active().unwrap().wb.active().unwrap().show_gridlines;
    assert!(shown(&h));
    h.get_by_label("Gridlines").click();
    h.run_steps(3);
    assert!(!shown(&h), "View › Gridlines turned the sheet's gridlines off");
}

#[test]
fn a_segmented_choice_runs_its_command() {
    let mut h = crate::support::blank_harness(4);
    open(&mut h, "Page Layout");
    h.get_by_label("Landscape").click();
    h.run_steps(3);
    let orientation = h.state().session.active().unwrap().wb.active().unwrap().print.orientation;
    assert_eq!(orientation, plot_engine::model::Orientation::Landscape);
}

#[test]
fn the_table_panel_toggles_the_total_row() {
    let mut s = crate::support::blank_session();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Name", "Qty"], ["a", 1], ["b", 2]]})).unwrap();
    s.execute("insert.table", json!({"range": "A1:B3", "header": true})).unwrap();
    s.execute("selection.set", json!({"range": "A2"})).unwrap();
    let mut h = harness(s);
    open(&mut h, "Table Design");
    let totals = |h: &Harness| h.state().session.active().unwrap().wb.active().unwrap().tables[0].totals_row;
    assert!(!totals(&h));
    h.get_by_label("Total row").click();
    h.run_steps(3);
    assert!(totals(&h), "the Total row switch added the table's total row");
}

fn style_at(h: &Harness, cell: &str) -> plot_engine::model::Style {
    let d = h.state().session.active().unwrap();
    let sh = d.wb.active().unwrap();
    d.wb.styles.get(sh.style_id(plot_engine::core::CellRef::parse(cell).unwrap())).clone()
}

#[test]
fn the_format_bar_bolds_and_shows_it() {
    let mut h = crate::support::blank_harness(4);
    h.get_by_label("Bold").click();
    h.run_steps(3);
    assert!(style_at(&h, "A1").font.bold, "Bold made A1 bold");
    assert_eq!(h.get_by_label("Bold").accesskit_node().toggled(), Some(egui::accesskit::Toggled::True), "the button reads as on");
}

#[test]
fn the_format_bar_sets_vertical_alignment_from_its_menu() {
    let mut h = crate::support::blank_harness(4);
    h.get_by_label("Vertical Alignment").click();
    h.run_steps(3);
    h.get_by_label("Top Align").click();
    h.run_steps(3);
    assert_eq!(style_at(&h, "A1").align.v, plot_engine::model::VAlign::Top);
}

#[test]
fn every_format_bar_button_has_a_name() {
    let h = crate::support::blank_harness(4);
    let bar = h.get_by_label("Bold").rect();
    let unnamed: Vec<String> = h
        .query_all_by_role(Role::Button)
        .filter(|n| (n.rect().center().y - bar.center().y).abs() < 4.0)
        .filter(|n| n.accesskit_node().label().is_none_or(|l| l.trim().is_empty()))
        .map(|n| format!("{:?}", n.rect()))
        .collect();
    assert!(unnamed.is_empty(), "unnamed format bar buttons at {unnamed:?}");
}

#[test]
fn setup_opens_once_on_first_run_and_its_choices_apply() {
    let mut app = crate::common::app(crate::support::blank_session());
    app.ui.setup_done = false;
    let mut h = crate::support::app_harness(app, 4);
    assert!(h.query_by_label("Done").is_some(), "Setup opened on first run");
    h.get_by_label("Dusk").click();
    h.run_steps(3);
    assert_eq!(h.state().ui.palette, "dusk", "a theme card applies at once");
    h.get_by_label("3").click();
    h.run_steps(3);
    assert_eq!(h.state().session.prefs.sheets_in_new_workbook, 3);
    h.get_by_label("Done").click();
    h.run_steps(3);
    assert!(h.query_by_label("Done").is_none(), "Done closes it");
    h.state_mut().run("ui.setup", json!({})).unwrap();
    h.run_steps(3);
    assert!(h.query_by_label("Done").is_some(), "Change defaults opens it again");
}

#[test]
fn help_search_narrows_the_articles() {
    let mut h = crate::support::blank_harness(4);
    open(&mut h, "Help");
    assert!(h.query_by_label("Make a chart").is_some());
    h.get_by_label("Search help").click();
    h.run_steps(2);
    h.get_by_label("Search help").type_text("pivot");
    h.run_steps(3);
    assert!(h.query_by_label("Summaries and what-if").is_some(), "the PivotTable article matches");
    assert!(h.query_by_label("Make a chart").is_none(), "unrelated articles are hidden");
}

#[test]
fn the_header_menu_picks_dark_and_its_title_opens_file_details() {
    let mut h = crate::support::blank_harness(4);
    h.get_by_label("Main menu").click();
    h.run_steps(3);
    h.get_by_label("Light or dark").click();
    h.run_steps(3);
    h.get_by_label("Dark").click();
    h.run_steps(3);
    assert!(h.state().ui.dark && !h.state().ui.system_theme, "the main menu chose Dark");
    h.get_by_label_contains("Not saved").click();
    h.run_steps(3);
    assert!(h.state().backstage.is_some(), "the title opens File details");
}
