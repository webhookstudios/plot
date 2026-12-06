//! The Sedge side panels: each ribbon tab's commands laid out for a narrow column, in named
//! sections of tiles, rows, switches and segmented choices (see [`super::kit`]). The panels run
//! the same registered commands and open the same dialogs and menus as GridCraft's ribbon, which
//! stays available as `Chrome::ribbon`.

use egui::Ui;
use serde_json::json;

use super::kit::{self, Trail, row, row_accent, section, segmented, tiles};
use crate::SheetApp;
use crate::icons::Icon;
use crate::ribbon::controls::{act, control_keytip, invoke, menu_items};
use crate::ribbon::galleries::{cell_style_gallery, paint_table_swatch, table_gallery};
use crate::ribbon::{automate, formulas, home, insert, view};
use crate::theme::Tokens;

/// The panel title for ribbon tab `tab`.
pub fn title(tab: &str) -> &'static str {
    match tab {
        "Home" => "Format",
        "Page Layout" => "Page",
        "Automate" => "Automate",
        "Table Design" => "Table",
        "Chart Design" => "Chart",
        "Help" => "Help",
        "Assistant" => "Assistant",
        other => crate::ribbon::TABS.iter().chain(crate::ribbon::CONTEXTUAL.iter()).copied().find(|t| *t == other).unwrap_or("Format"),
    }
}

/// Draws the panel for ribbon tab `tab`.
pub fn show(app: &mut SheetApp, ui: &mut Ui, tab: &str) {
    match tab {
        "Insert" => insert_panel(app, ui),
        "Draw" => draw_panel(app, ui),
        "Page Layout" => page_panel(app, ui),
        "Formulas" => formulas_panel(app, ui),
        "Data" => data_panel(app, ui),
        "Review" => review_panel(app, ui),
        "View" => view_panel(app, ui),
        "Automate" => automate_panel(app, ui),
        "Table Design" => table_panel(app, ui),
        "Chart Design" => chart_panel(app, ui),
        crate::paper_view::TAB => crate::paper_view::sedge_panel(app, ui),
        "Help" => super::help::panel(app, ui),
        _ => format_panel(app, ui),
    }
}

/// A row that runs `id` (or opens `dialog:<name>`), with its keytip badge.
fn cmd_row(app: &mut SheetApp, ui: &mut Ui, icon: Icon, label: &str, tip: &str, id: &str, params: serde_json::Value) {
    let r = row(ui, Some(icon), label, tip, Trail::None);
    control_keytip(app, ui, &r, id);
    if r.clicked() {
        run(app, id, params);
    }
}

/// Runs `id`, or opens the dialog a `dialog:<name>` id names.
fn run(app: &mut SheetApp, id: &str, params: serde_json::Value) {
    if let Some(d) = id.strip_prefix("dialog:") {
        app.open_dialog(d, params);
    } else {
        act(app, id, params);
    }
}

/// A row that opens a menu of `(label, id, params)` items.
fn menu_row(app: &mut SheetApp, ui: &mut Ui, icon: Icon, label: &str, tip: &str, items: &[(&str, &str, serde_json::Value)]) {
    let r = row(ui, Some(icon), label, tip, Trail::Menu);
    kit::menu(&r, false, |ui| menu_items(app, ui, items));
}

fn format_panel(app: &mut SheetApp, ui: &mut Ui) {
    section(ui, "Styles");
    tiles(ui, |g| {
        let cf = g.tile(Icon::CondFormat, "Conditional formatting", "Conditional Formatting", true);
        kit::menu(&cf, false, |ui| home::cf_menu(app, ui));
        let ft = g.tile(Icon::FormatTable, "Format as table", "Format as Table", true);
        kit::menu(&ft, false, |ui| table_gallery(app, ui, "home.formatAsTable"));
        let cs = g.tile(Icon::CellStyles, "Cell styles", "Cell Styles", true);
        kit::menu(&cs, false, |ui| cell_style_gallery(app, ui));
    });
    section(ui, "Rows, columns and sheets");
    menu_row(
        app,
        ui,
        Icon::Insert,
        "Insert",
        "Insert cells, rows, columns or a sheet",
        &[
            ("Insert Cells…", "dialog:insertCells", json!({})),
            ("Insert Sheet Rows", "home.insertRows", json!({})),
            ("Insert Sheet Columns", "home.insertColumns", json!({})),
            ("Insert Sheet", "home.insertSheet", json!({})),
        ],
    );
    menu_row(
        app,
        ui,
        Icon::Delete,
        "Delete",
        "Delete cells, rows, columns or the sheet",
        &[
            ("Delete Cells…", "dialog:deleteCells", json!({})),
            ("Delete Sheet Rows", "home.deleteRows", json!({})),
            ("Delete Sheet Columns", "home.deleteColumns", json!({})),
            ("Delete Sheet", "home.deleteSheet", json!({})),
        ],
    );
    let protect = if app.active_sheet_protected() { "Unprotect Sheet…" } else { "Protect Sheet…" };
    menu_row(
        app,
        ui,
        Icon::Format,
        "Size, visibility and sheet",
        "Row height, column width, hiding, renaming and protecting",
        &[
            ("Row Height…", "dialog:rowHeight", json!({})),
            ("AutoFit Row Height", "home.autofitRowHeight", json!({})),
            ("Column Width…", "dialog:columnWidth", json!({})),
            ("AutoFit Column Width", "home.autofitColumnWidth", json!({})),
            ("Default Width…", "dialog:defaultWidth", json!({})),
            ("-", "", json!(null)),
            ("Hide Rows", "home.hideRows", json!({})),
            ("Hide Columns", "home.hideColumns", json!({})),
            ("Unhide Rows", "home.unhideRows", json!({})),
            ("Unhide Columns", "home.unhideColumns", json!({})),
            ("Hide Sheet", "sheet.hide", json!({})),
            ("Unhide Sheet…", "sheet.unhide", json!({})),
            ("-", "", json!(null)),
            ("Rename Sheet", "dialog:renameSheet", json!({})),
            ("Move or Copy Sheet…", "dialog:moveSheet", json!({})),
            ("-", "", json!(null)),
            (protect, "dialog:protectSheet", json!({})),
            ("Lock Cell", "home.lockCell", json!({})),
        ],
    );
    cmd_row(app, ui, Icon::Settings, "Format cells…", "Every number, alignment, font, border and fill option", "dialog:formatCells", json!({}));
    section(ui, "Editing");
    tiles(ui, |g| {
        let sum = g.tile(Icon::Sum, "AutoSum", "Sum, average, count, maximum or minimum of the cells above or to the left", true);
        kit::menu(&sum, false, |ui| crate::function_library::auto_sum_menu(app, ui));
        let fill = g.tile(Icon::FillDown, "Fill", "Fill down, right, up, left, a series or Flash Fill", true);
        kit::menu(&fill, false, |ui| {
            menu_items(
                app,
                ui,
                &[
                    ("Down", "edit.fillDown", json!({})),
                    ("Right", "edit.fillRight", json!({})),
                    ("Up", "edit.fillUp", json!({})),
                    ("Left", "edit.fillLeft", json!({})),
                    ("Series…", "dialog:series", json!({})),
                    ("Flash Fill", "edit.flashFill", json!({})),
                ],
            );
        });
        let clear = g.tile(Icon::Eraser, "Clear", "Clear contents, formats, comments or links", true);
        kit::menu(&clear, false, |ui| {
            menu_items(
                app,
                ui,
                &[
                    ("Clear All", "edit.clearAll", json!({})),
                    ("Clear Formats", "edit.clearFormats", json!({})),
                    ("Clear Contents", "edit.clearContents", json!({})),
                    ("Clear Comments and Notes", "edit.clearComments", json!({})),
                    ("Clear Hyperlinks", "edit.clearHyperlinks", json!({})),
                ],
            );
        });
    });
    menu_row(
        app,
        ui,
        Icon::SortFilter,
        "Sort and filter",
        "Sort and filter the selection",
        &[
            ("Sort A to Z", "data.sortAscending", json!({})),
            ("Sort Z to A", "data.sortDescending", json!({})),
            ("Custom Sort…", "dialog:sort", json!({})),
            ("-", "", json!(null)),
            ("Filter", "data.filter", json!({})),
            ("Clear", "data.clearFilter", json!({})),
            ("Reapply", "data.reapply", json!({})),
        ],
    );
    menu_row(
        app,
        ui,
        Icon::Find,
        "Find and select",
        "Find, replace, go to and select cells of a kind",
        &[
            ("Find…", "dialog:find", json!({})),
            ("Replace…", "dialog:find", json!({"replace": true})),
            ("Go To…", "dialog:goTo", json!({})),
            ("Go To Special…", "dialog:goToSpecial", json!({})),
            ("-", "", json!(null)),
            ("Formulas", "edit.goToSpecial", json!({"kind": "formulas"})),
            ("Notes", "edit.goToSpecial", json!({"kind": "notes"})),
            ("Conditional Formatting", "edit.goToSpecial", json!({"kind": "conditionalFormats"})),
            ("Constants", "edit.goToSpecial", json!({"kind": "constants"})),
            ("Data Validation", "edit.goToSpecial", json!({"kind": "dataValidation"})),
        ],
    );
}

fn insert_panel(app: &mut SheetApp, ui: &mut Ui) {
    section(ui, "Tables");
    tiles(ui, |g| {
        if g.tile(Icon::Table, "Table", "Turn the selection into a table", false).clicked() {
            act(app, "insert.table", json!({}));
        }
        if g.tile(Icon::PivotTable, "PivotTable", "Summarize the selection in a PivotTable", false).clicked() {
            act(app, "insert.pivotTable", json!({}));
        }
        if g.tile(Icon::Filter, "Slicer", "Insert a slicer to filter a table", false).clicked() {
            act(app, "insert.slicer", json!({}));
        }
    });
    section(ui, "Charts");
    tiles(ui, |g| {
        if g.tile(Icon::Chart, "Recommended", "Recommended Charts", false).clicked() {
            act(app, "insert.recommendedCharts", json!({}));
        }
        for (icon, label, cid, subs) in insert::chart_families() {
            // The tile names the family in a word; the tooltip has its full name.
            let short = match cid {
                "insert.chart.column" => "Column",
                "insert.chart.line" => "Line",
                "insert.chart.pie" => "Pie",
                "insert.chart.scatter" => "Scatter",
                "insert.chart.statistic" => "Statistic",
                _ => "More charts",
            };
            let r = g.tile(icon, short, label, true);
            let forced = invoke(app, cid);
            kit::menu(&r, forced, |ui| {
                for (name, k, s) in &subs {
                    if ui.button(crate::i18n::current(ui.ctx()).tr(name)).clicked() {
                        act(app, "insert.chart", json!({"type": k, "subtype": s}));
                    }
                }
            });
        }
        let sp = g.tile(Icon::Sparkline, "Sparklines", "Tiny charts inside cells", true);
        kit::menu(&sp, false, |ui| {
            for (label, kind) in [("Line", "line"), ("Column", "column"), ("Win/Loss", "winLoss")] {
                if ui.button(crate::i18n::current(ui.ctx()).tr(label)).clicked() {
                    app.open_dialog("sparkline", json!({"type": kind}));
                }
            }
        });
    });
    section(ui, "Pictures and shapes");
    tiles(ui, |g| {
        let pic = g.tile(Icon::Picture, "Pictures", "Insert a picture", true);
        kit::menu(&pic, false, |ui| {
            for (label, placement) in [("Place in Cell", "cell"), ("Place over Cells", "overCells")] {
                if ui.button(crate::i18n::current(ui.ctx()).tr(label)).clicked() {
                    app.open_dialog("insertPicture", json!({"placement": placement}));
                    ui.close();
                }
            }
        });
        let sh = g.tile(Icon::Shapes, "Shapes", "Shapes", true);
        kit::menu(&sh, false, |ui| insert::shapes_menu(app, ui));
        let ic = g.tile(Icon::Theme, "Icons", "Insert an icon", true);
        kit::menu(&ic, false, |ui| insert::icons_menu(app, ui));
        if g.tile(Icon::TextBox, "Text box", "Text Box", false).clicked() {
            act(app, "insert.textBox", json!({}));
        }
        let wa = g.tile(Icon::WordArt, "Decorative text", "Decorative Text", true);
        kit::menu(&wa, false, |ui| crate::wordart::gallery(app, ui));
        let eq = g.tile(Icon::Equation, "Equation", "Insert an equation, or pick one from the gallery", true);
        kit::menu(&eq, false, |ui| insert::equation_menu(app, ui));
        let sym = g.tile(Icon::Symbol, "Symbol", "Symbol", true);
        let forced = invoke(app, "insert.symbol");
        kit::menu(&sym, forced, |ui| insert::symbol_menu(app, ui));
        if g.tile(Icon::Link, "Link", "Insert Link", false).clicked() {
            app.open_dialog("insertLink", json!({}));
        }
        if g.tile(Icon::Comment, "Comment", "New Comment", false).clicked() {
            app.open_dialog("comment", json!({"threaded": true}));
        }
    });
    section(ui, "Controls on the sheet");
    use gridcraft_engine::model::ControlKind;
    let placing = app.grid.placing;
    for (icon, kind, label, tip) in [
        (Icon::Checkbox, None, "Checkboxes in cells", "Insert checkboxes in the selected cells"),
        (Icon::Button, Some(ControlKind::Button), "Button", "Draw a button that runs a macro or a command"),
        (Icon::Slider, Some(ControlKind::Slider), "Slider", "Draw a slider that sets a whole number in a linked cell"),
        (Icon::Spin, Some(ControlKind::Spin), "Spin button", "Draw a spin button that steps a whole number in a linked cell"),
    ] {
        let Some(kind) = kind else {
            if row(ui, Some(icon), label, tip, Trail::None).clicked() {
                act(app, "insert.checkbox", json!({}));
            }
            continue;
        };
        let on = placing == Some(kind);
        if row(ui, Some(icon), label, tip, Trail::Switch(on)).clicked() {
            app.grid.placing = if on { None } else { Some(kind) };
            app.selected_object = None;
        }
    }
    section(ui, "Page");
    if row(ui, Some(Icon::PageLayout), "Header and footer", "Edit the header and footer on the page", Trail::None).clicked() {
        crate::paper_view::start_editing(app);
    }
}

fn draw_panel(app: &mut SheetApp, ui: &mut Ui) {
    let tool = app.session.draw_tool.clone();
    section(ui, "Pens");
    tiles(ui, |g| {
        for (label, color, width) in
            [("Blue pen", "#1F5FC9", 2.0), ("Black pen", "#000000", 2.0), ("Red pen", "#D13B2F", 2.0), ("Highlighter", "#F2E33A", 12.0)]
        {
            let on = tool == "pen" && app.session.draw_color.eq_ignore_ascii_case(color);
            let ink = crate::widgets::parse_hex(color).map(crate::theme::color32);
            if g.tile_with(Icon::Pen, ink, label, "Draw with ink", false, on).clicked() {
                act(app, "draw.pen", json!({"on": !on, "color": color, "width": width}));
            }
        }
        if g.toggle(Icon::Eraser, "Eraser", "Erase ink strokes", tool == "eraser").clicked() {
            act(app, "draw.eraser", json!({}));
        }
    });
    section(ui, "Tools");
    cmd_row(app, ui, Icon::Shapes, "Select objects", "Select and move ink and shapes", "draw.lasso", json!({}));
    cmd_row(app, ui, Icon::Shapes, "Ink to shape", "Convert the last ink stroke to a shape", "draw.inkToShape", json!({}));
}

fn page_panel(app: &mut SheetApp, ui: &mut Ui) {
    let sheet = app.session.active().and_then(|d| d.wb.active()).map(|s| {
        (
            s.show_gridlines,
            s.show_headings,
            s.print.gridlines,
            s.print.headings,
            s.right_to_left,
            s.print.orientation == gridcraft_engine::model::Orientation::Landscape,
        )
    });
    let (grid, heads, print_grid, print_heads, rtl, landscape) = sheet.unwrap_or((true, true, false, false, false, false));
    section(ui, "Document theme");
    let th = row(ui, Some(Icon::Theme), "Colors and fonts", "The workbook's theme colors and fonts", Trail::Menu);
    kit::menu(&th, false, |ui| {
        for (name, colors) in gridcraft_engine::cmd::view::themes() {
            ui.horizontal(|ui| {
                for c in colors.iter().skip(4).take(6) {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, 3.0, egui::Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, *c as u8));
                }
                if ui.button(name).clicked() {
                    act(app, "pageLayout.theme", json!({"name": name}));
                }
            });
        }
    });
    section(ui, "Orientation");
    if let Some(i) = segmented(ui, &["Portrait", "Landscape"], Some(usize::from(landscape))) {
        act(app, "pageLayout.orientation", json!({"orientation": if i == 1 { "landscape" } else { "portrait" }}));
    }
    section(ui, "Page setup");
    menu_row(
        app,
        ui,
        Icon::Margins,
        "Margins",
        "Normal, wide, narrow or custom margins",
        &[
            ("Normal", "pageLayout.margins", json!({"preset": "normal"})),
            ("Wide", "pageLayout.margins", json!({"preset": "wide"})),
            ("Narrow", "pageLayout.margins", json!({"preset": "narrow"})),
            ("Custom Margins…", "dialog:pageSetup", json!({})),
        ],
    );
    let size = row(ui, Some(Icon::Paper), "Paper size", "Paper Size", Trail::Menu);
    kit::menu(&size, false, |ui| {
        egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
            for p in [
                "Letter",
                "Legal",
                "Tabloid",
                "Executive",
                "A3",
                "A4",
                "A5",
                "A6",
                "B4",
                "B5",
                "B6",
                "Japanese Postcard",
                "Japanese Double Postcard",
                "Japanese Envelope #3",
                "Japanese Envelope #4",
                "Japanese Envelope Kaku #2",
                "Japanese Envelope Kaku #3",
                "B4 (ISO)",
                "B5 (ISO)",
                "B6 (ISO)",
            ] {
                if ui.button(p).clicked() {
                    act(app, "pageLayout.size", json!({"paper": p}));
                }
            }
        });
    });
    menu_row(
        app,
        ui,
        Icon::PrintArea,
        "Print area",
        "Print only the selection",
        &[("Set Print Area", "pageLayout.printArea", json!({})), ("Clear Print Area", "pageLayout.printArea", json!({"clear": true}))],
    );
    menu_row(
        app,
        ui,
        Icon::PageBreak,
        "Page breaks",
        "Page Breaks",
        &[
            ("Insert Page Break", "pageLayout.breaks", json!({"insert": true})),
            ("Remove Page Break", "pageLayout.breaks", json!({"remove": true})),
            ("Reset All Page Breaks", "pageLayout.breaks", json!({"reset": true})),
        ],
    );
    cmd_row(app, ui, Icon::Sheet, "Print titles", "Rows and columns to repeat on every page", "dialog:pageSetup", json!({"tab": "Sheet"}));
    section(ui, "Sheet options");
    for (label, tip, id, on) in [
        ("Show gridlines", "Gridlines on the screen", "view.gridlines", grid),
        ("Print gridlines", "Gridlines on the printed page", "pageLayout.printGridlines", print_grid),
        ("Show headings", "Row and column headings on the screen", "view.headings", heads),
        ("Print headings", "Row and column headings on the printed page", "pageLayout.printHeadings", print_heads),
        ("Right-to-left sheet", "Sheet Right-to-Left", "view.rightToLeft", rtl),
    ] {
        let r = row(ui, None, label, tip, Trail::Switch(on));
        control_keytip(app, ui, &r, id);
        if r.clicked() || invoke(app, id) {
            act(app, id, json!({"on": !on}));
        }
    }
}

fn formulas_panel(app: &mut SheetApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    section(ui, "Functions");
    tiles(ui, |g| {
        if g.tile(Icon::Function, "Insert function", "Insert Function (⇧F3)", false).clicked() {
            app.open_dialog("insertFunction", json!({}));
        }
        let sum = g.tile(Icon::Sum, "AutoSum", "AutoSum", true);
        let forced = invoke(app, "formulas.autoSum");
        kit::menu(&sum, forced, |ui| crate::function_library::auto_sum_menu(app, ui));
        if g.tile(Icon::Name, "Name manager", "Name Manager", false).clicked() {
            app.open_dialog("nameManager", json!({}));
        }
    });
    for item in &formulas::LIBRARY {
        let (glyph, cat) = item.book;
        let r = row_accent(ui, Some(Icon::FnBook(glyph)), Some(t.cat(cat)), item.label, item.label, Trail::Menu);
        control_keytip(app, ui, &r, item.keytip);
        let forced = invoke(app, item.keytip);
        let menu = item.menu;
        kit::menu(&r, forced, |ui| formulas::library_menu(app, ui, menu));
    }
    section(ui, "Names");
    cmd_row(app, ui, Icon::Name, "Define name", "Define Name", "dialog:defineName", json!({}));
    let use_in = row(ui, Some(Icon::Function), "Use in formula", "Use in Formula", Trail::Menu);
    kit::menu(&use_in, false, |ui| formulas::use_in_formula_menu(app, ui));
    cmd_row(app, ui, Icon::Table, "Create from selection", "Create from Selection", "formulas.createFromSelection", json!({}));
    section(ui, "Checking formulas");
    if row(ui, Some(Icon::Trace), "Trace precedents", "Trace Precedents", Trail::None).clicked() {
        formulas::trace(app, "formulas.tracePrecedents");
    }
    if row(ui, Some(Icon::Trace), "Trace dependents", "Trace Dependents", Trail::None).clicked() {
        formulas::trace(app, "formulas.traceDependents");
    }
    if row(ui, Some(Icon::Close), "Remove arrows", "Remove Arrows", Trail::None).clicked() {
        app.grid.trace = None;
    }
    let showing = app.session.active().and_then(|d| d.wb.active()).is_some_and(|s| s.show_formulas);
    let r = row(ui, Some(Icon::Fx), "Show formulas", "Show Formulas", Trail::Switch(showing));
    control_keytip(app, ui, &r, "formulas.showFormulas");
    if r.clicked() {
        act(app, "formulas.showFormulas", json!({}));
    }
    let ec = row(ui, Some(Icon::Validation), "Error checking", "Error Checking", Trail::Menu);
    kit::menu(&ec, false, |ui| formulas::error_checking_menu(app, ui));
    cmd_row(app, ui, Icon::Calc, "Evaluate formula", "Evaluate Formula", "dialog:evaluateFormula", json!({}));
    if row(ui, Some(Icon::Search), "Watch window", "Watch Window", Trail::None).clicked() {
        app.grid.pane = Some("watch".into());
    }
    section(ui, "Calculation");
    use gridcraft_engine::model::CalcMode;
    let mode = app.session.active().map(|d| d.wb.calc.mode);
    let selected = mode.map(|m| match m {
        CalcMode::Automatic => 0,
        CalcMode::AutomaticExceptTables => 1,
        CalcMode::Manual => 2,
    });
    if let Some(i) = segmented(ui, &["Automatic", "Except tables", "Manual"], selected) {
        let m = ["automatic", "automaticExceptTables", "manual"][i];
        act(app, "formulas.calculationOptions", json!({"mode": m}));
    }
    ui.add_space(4.0);
    cmd_row(app, ui, Icon::Calc, "Calculate now", "Calculate Now (F9)", "formulas.calculateNow", json!({}));
    cmd_row(app, ui, Icon::Sheet, "Calculate sheet", "Calculate Sheet (⇧F9)", "formulas.calculateSheet", json!({}));
}

fn data_panel(app: &mut SheetApp, ui: &mut Ui) {
    section(ui, "Sort and filter");
    tiles(ui, |g| {
        if g.tile(Icon::SortAsc, "Sort A to Z", "Sort A to Z", false).clicked() {
            act(app, "data.sortAscending", json!({}));
        }
        if g.tile(Icon::SortDesc, "Sort Z to A", "Sort Z to A", false).clicked() {
            act(app, "data.sortDescending", json!({}));
        }
        if g.tile(Icon::SortFilter, "Custom sort", "Custom Sort", false).clicked() {
            app.open_dialog("sort", json!({}));
        }
    });
    cmd_row(app, ui, Icon::Filter, "Filter", "Filter", "data.filter", json!({}));
    cmd_row(app, ui, Icon::Eraser, "Clear filter", "Clear Filter", "data.clearFilter", json!({}));
    cmd_row(app, ui, Icon::Redo, "Reapply", "Reapply", "data.reapply", json!({}));
    cmd_row(app, ui, Icon::Filter, "Advanced filter", "Advanced Filter", "dialog:advancedFilter", json!({}));
    section(ui, "Data tools");
    tiles(ui, |g| {
        if g.tile(Icon::TextColumns, "Text to columns", "Text to Columns", false).clicked() {
            app.open_dialog("textToColumns", json!({}));
        }
        if g.tile(Icon::FillDown, "Flash fill", "Flash Fill", false).clicked() {
            act(app, "edit.flashFill", json!({}));
        }
        if g.tile(Icon::Duplicates, "Remove duplicates", "Remove Duplicates", false).clicked() {
            app.open_dialog("removeDuplicates", json!({}));
        }
    });
    menu_row(
        app,
        ui,
        Icon::Validation,
        "Data validation",
        "Data Validation",
        &[
            ("Data Validation…", "dialog:dataValidation", json!({})),
            ("Circle Invalid Data", "data.circleInvalid", json!({})),
            ("Clear Validation", "data.validation", json!({"clear": true})),
        ],
    );
    cmd_row(app, ui, Icon::Folder, "Get data from text or CSV", "Import a text or CSV file", "dialog:open", json!({}));
    section(ui, "Forecast and analysis");
    menu_row(
        app,
        ui,
        Icon::Calc,
        "What-if analysis",
        "What-If Analysis",
        &[
            ("Goal Seek…", "dialog:goalSeek", json!({})),
            ("Scenario Manager…", "data.scenarioManager", json!({})),
            ("Data Table…", "data.dataTable", json!({})),
        ],
    );
    cmd_row(app, ui, Icon::ChartLine, "Forecast sheet", "Forecast Sheet", "dialog:forecastSheet", json!({}));
    cmd_row(app, ui, Icon::ChartBar, "Data analysis", "Data Analysis", "dialog:analysisToolPak", json!({}));
    cmd_row(app, ui, Icon::Function, "Solver", "Solver", "dialog:solver", json!({}));
    section(ui, "Outline");
    tiles(ui, |g| {
        if g.tile(Icon::Group, "Group", "Group", false).clicked() {
            act(app, "data.group", json!({}));
        }
        if g.tile(Icon::Ungroup, "Ungroup", "Ungroup", false).clicked() {
            act(app, "data.ungroup", json!({}));
        }
        if g.tile(Icon::Subtotal, "Subtotal", "Subtotal", false).clicked() {
            app.open_dialog("subtotal", json!({}));
        }
    });
    cmd_row(app, ui, Icon::Plus, "Show detail", "Show Detail", "data.showDetail", json!({}));
    cmd_row(app, ui, Icon::Minus, "Hide detail", "Hide Detail", "data.hideDetail", json!({}));
    cmd_row(app, ui, Icon::Settings, "Outline settings", "Outline Settings", "dialog:outlineSettings", json!({}));
}

fn review_panel(app: &mut SheetApp, ui: &mut Ui) {
    section(ui, "Proofing");
    tiles(ui, |g| {
        if g.tile(Icon::Spell, "Spelling", "Spelling (F7)", false).clicked() {
            app.open_dialog("spelling", json!({}));
        }
        if g.tile(Icon::Validation, "Accessibility", "Check Accessibility", false).clicked() {
            app.open_dialog("accessibility", json!({}));
        }
        if g.tile(Icon::Calc, "Statistics", "Workbook Statistics", false).clicked() {
            app.open_dialog("statistics", json!({}));
        }
    });
    section(ui, "Comments");
    tiles(ui, |g| {
        if g.tile(Icon::Comment, "New comment", "New Comment", false).clicked() {
            app.open_dialog("comment", json!({"threaded": true}));
        }
        if g.tile(Icon::Left, "Previous", "Previous Comment", false).clicked() {
            act(app, "review.previousComment", json!({}));
            app.grid.ensure_visible = true;
        }
        if g.tile(Icon::Right, "Next", "Next Comment", false).clicked() {
            act(app, "review.nextComment", json!({}));
            app.grid.ensure_visible = true;
        }
    });
    let shown = app.session.comments_pane;
    if row(ui, Some(Icon::Comment), "Comments pane", "Comments pane", Trail::Switch(shown)).clicked() {
        act(app, "review.showComments", json!({"on": !shown}));
        if app.session.comments_pane {
            app.grid.pane = None;
        }
    }
    cmd_row(app, ui, Icon::Delete, "Delete comment", "Delete Comment", "review.deleteComment", json!({}));
    menu_row(
        app,
        ui,
        Icon::Note,
        "Notes",
        "Notes",
        &[
            ("New Note", "dialog:comment", json!({"threaded": false})),
            ("Show/Hide Note", "review.showNote", json!({})),
            ("Show All Notes", "review.showAllNotes", json!({})),
            ("-", "", json!({})),
            ("Convert to Comments", "review.convertToComments", json!({})),
        ],
    );
    section(ui, "Protect");
    let protected = app.active_sheet_protected();
    cmd_row(app, ui, Icon::Lock, if protected { "Unprotect sheet" } else { "Protect sheet" }, "Protect Sheet", "dialog:protectSheet", json!({}));
    if row(ui, Some(Icon::Book), "Protect workbook", "Protect Workbook structure", Trail::None).clicked() {
        crate::backstage::protect_workbook(app);
    }
    cmd_row(app, ui, Icon::Validation, "Allow edit ranges", "Allow Edit Ranges", "dialog:allowEditRanges", json!({}));
}

fn view_panel(app: &mut SheetApp, ui: &mut Ui) {
    use gridcraft_engine::model::SheetViewMode;
    let sheet = app.session.active().and_then(|d| d.wb.active()).map(|s| (s.view, s.show_gridlines, s.show_headings));
    let (mode, grid, heads) = sheet.unwrap_or((SheetViewMode::Normal, true, true));
    section(ui, "Workbook view");
    let selected = match mode {
        SheetViewMode::Normal => 0,
        SheetViewMode::PageBreakPreview => 1,
        SheetViewMode::PageLayout => 2,
    };
    if let Some(i) = segmented(ui, &["Normal", "Page breaks", "Page layout"], Some(selected)) {
        act(app, ["view.normal", "view.pageBreakPreview", "view.pageLayout"][i], json!({}));
    }
    section(ui, "Show");
    let ruler = !app.session.hide_ruler;
    let r = ui
        .add_enabled_ui(mode == SheetViewMode::PageLayout, |ui| row(ui, None, "Ruler", "Rulers show in Page Layout view", Trail::Switch(ruler)))
        .inner;
    if r.clicked() {
        act(app, "view.ruler", json!({"on": !ruler}));
    }
    let fb = app.session.prefs.formula_bar;
    for (label, tip, id, on) in [
        ("Formula bar", "Formula Bar", "view.formulaBar", fb),
        ("Gridlines", "Gridlines", "view.gridlines", grid),
        ("Headings", "Headings", "view.headings", heads),
    ] {
        let r = row(ui, None, label, tip, Trail::Switch(on));
        control_keytip(app, ui, &r, id);
        if r.clicked() || invoke(app, id) {
            act(app, id, json!({"on": !on}));
        }
    }
    let mut anim = app.ui.animations;
    if row(ui, None, "Animations", "Glide the selection outline to the cell you move to instead of jumping there", Trail::Switch(anim)).clicked() {
        anim = !anim;
        act(app, "view.animations", json!({"on": anim}));
    }
    section(ui, "Zoom");
    tiles(ui, |g| {
        if g.tile(Icon::Zoom, "Zoom…", "Zoom…", false).clicked() {
            app.open_dialog("zoom", json!({}));
        }
        if g.tile(Icon::Search, "100%", "Zoom to 100%", false).clicked() {
            act(app, "view.zoom", json!({"percent": 100}));
        }
        if g.tile(Icon::Zoom, "Fit selection", "Zoom to Selection", false).clicked() {
            let r = app.grid.cells_rect.unwrap_or(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1200.0, 700.0)));
            act(app, "view.zoomToSelection", json!({"viewWidth": r.width(), "viewHeight": r.height()}));
        }
    });
    section(ui, "Window");
    menu_row(
        app,
        ui,
        Icon::Freeze,
        "Freeze panes",
        "Freeze Panes",
        &[
            ("Freeze Panes", "view.freezePanes", json!({})),
            ("Freeze Top Row", "view.freezeTopRow", json!({})),
            ("Freeze First Column", "view.freezeFirstColumn", json!({})),
            ("Unfreeze Panes", "view.unfreezePanes", json!({})),
        ],
    );
    cmd_row(app, ui, Icon::NewFile, "New window", "New Window", "view.newWindow", json!({}));
    cmd_row(app, ui, Icon::Table, "Arrange all", "Arrange All", "dialog:arrangeAll", json!({}));
    let sw = row(ui, Some(Icon::Book), "Switch windows", "Switch Windows", Trail::Menu);
    let forced = std::mem::take(&mut app.open_switch_windows) | invoke(app, "view.switchWindows");
    kit::menu(&sw, forced, |ui| view::windows_menu(app, ui));
    section(ui, "Appearance");
    if row(ui, Some(Icon::Settings), "Change defaults…", "Language, theme, how new workbooks start and your name", Trail::None).clicked() {
        app.ui.setup_open = true;
    }
    let th = row(ui, Some(Icon::Theme), "Theme", "Theme and light or dark mode", Trail::Menu);
    kit::menu(&th, false, |ui| super::theme_menu::menu(app, ui));
    let lang = app.ui.language;
    let size = row(ui, Some(Icon::Zoom), "Interface size", "Interface size", Trail::Menu);
    kit::menu(&size, false, |ui| {
        let current = app.ui.interface_scale;
        for v in [100, 75, 90, 110, 125, 150, 175, 200] {
            let text = if v == 100 { lang.tr("Auto").to_string() } else { format!("{v}%") };
            if ui.selectable_label(v == current, text).clicked() {
                act(app, "view.interfaceScale", json!({"percent": v}));
            }
        }
    });
    let language = row(ui, Some(Icon::Book), "Interface language", "Interface language", Trail::Menu);
    kit::menu(&language, false, |ui| {
        egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
            for l in crate::i18n::Language::ALL {
                if ui.selectable_label(l == lang, l.name()).clicked() {
                    act(app, "app.language.set", json!({"language": l.code()}));
                }
            }
        });
    });
}

fn automate_panel(app: &mut SheetApp, ui: &mut Ui) {
    let recording = app.session.is_recording();
    section(ui, "Macros");
    tiles(ui, |g| {
        if g.tile(Icon::Script, "Macros", "Macros and scripts in this workbook (Alt+F8)", false).clicked() {
            app.open_dialog("macros", json!({}));
        }
        let run = g.tile(Icon::Macro, "Run macro", "Choose a macro to run on the selection", true);
        let forced = invoke(app, "macro.run");
        kit::menu(&run, forced, |ui| automate::run_macro_menu(app, ui));
        if g.tile(Icon::Macro, "New macro", "Write a macro step by step", false).clicked() {
            app.open_dialog("macroEditor", json!({}));
        }
    });
    let r = row(
        ui,
        Some(Icon::Record),
        if recording { "Stop recording" } else { "Record macro" },
        if recording { "Stop recording and save the macro" } else { "Record your actions as a macro" },
        Trail::Switch(recording),
    );
    control_keytip(app, ui, &r, "macro.record");
    if r.clicked() {
        crate::macro_ui::toggle_recording(app);
    }
    let rel = app.macros.relative;
    let tip = "Record steps relative to the cells selected when recording starts, so the macro works on other data";
    let r = ui.add_enabled_ui(!recording, |ui| row(ui, Some(Icon::Relative), "Relative references", tip, Trail::Switch(rel))).inner;
    if r.clicked() && !recording {
        app.macros.relative = !rel;
    }
    section(ui, "Automation");
    cmd_row(app, ui, Icon::Search, "Command palette", "Search and run any command", "dialog:commandSearch", json!({}));
    cmd_row(app, ui, Icon::Script, "Agent control", "How agents drive Plot (MCP / control channel)", "dialog:agents", json!({}));
    cmd_row(app, ui, Icon::Script, "Action journal", "Every command run in this session (replayable)", "dialog:journal", json!({}));
    section(ui, "Plot");
    if row(ui, Some(Icon::Redo), "Check for updates", "Look for a newer Plot release", Trail::None).clicked() {
        app.run_or_alert("app.checkForUpdates", json!({}));
    }
    cmd_row(app, ui, Icon::Info, "About Plot", "Version, contributors and the AI models that helped", "dialog:about", json!({}));
}

fn table_panel(app: &mut SheetApp, ui: &mut Ui) {
    let Some((tname, header, totals, banded, banded_c, first, last, filter, style)) = app.session.active().and_then(|d| {
        let sh = d.wb.active()?;
        let t = sh.table_at(d.selection.active)?;
        Some((t.name.clone(), t.header_row, t.totals_row, t.banded_rows, t.banded_cols, t.first_col, t.last_col, t.filter_button, t.style.clone()))
    }) else {
        return;
    };
    section(ui, "Name");
    let field = egui::Id::unique(("plot.sedge.table_name", &tname));
    let typed = crate::widgets::committed_text(ui, field, &tname, Some(ui.available_width() - 4.0));
    ui.ctx().accesskit_node_builder(field, |node| node.set_label(app.ui.language.tr("Table name")));
    if let Some(name) = typed
        && name != tname
    {
        act(app, "table.rename", json!({"table": tname, "name": name}));
    }
    section(ui, "Style");
    table_styles(app, ui, &tname, &style);
    section(ui, "Show");
    for (label, cmd, v) in [
        ("Header row", "table.headerRow", header && filter),
        ("Total row", "table.totalRow", totals),
        ("Banded rows", "table.bandedRows", banded),
        ("Banded columns", "table.bandedColumns", banded_c),
        ("First column", "table.firstColumn", first),
        ("Last column", "table.lastColumn", last),
    ] {
        if row(ui, None, label, label, Trail::Switch(v)).clicked() {
            act(app, cmd, json!({"table": tname, "on": !v}));
        }
    }
    section(ui, "Tools");
    cmd_row(app, ui, Icon::Table, "Resize table", "Resize Table", "dialog:tableResize", json!({}));
    cmd_row(app, ui, Icon::Duplicates, "Remove duplicates", "Remove Duplicates", "data.removeDuplicates", json!({}));
    cmd_row(app, ui, Icon::Filter, "Insert slicer", "Insert Slicer", "table.insertSlicer", json!({"table": tname}));
    cmd_row(app, ui, Icon::Table, "Convert to range", "Convert to Range", "table.convertToRange", json!({"table": tname}));
}

/// Light, medium and dark table styles as swatches, four to a row, with the rest in a menu.
fn table_styles(app: &mut SheetApp, ui: &mut Ui, tname: &str, current: &str) {
    const SHOWN: [&str; 8] = [
        "TableStyleLight1",
        "TableStyleLight9",
        "TableStyleLight15",
        "TableStyleMedium2",
        "TableStyleMedium7",
        "TableStyleMedium9",
        "TableStyleMedium16",
        "TableStyleDark1",
    ];
    let t = Tokens::get(ui.ctx());
    let w = ((ui.available_width() - 18.0) / 4.0).floor();
    let mut clicked = None;
    for chunk in SHOWN.chunks(4) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let Some(d) = app.session.active() else { return };
            for name in chunk {
                let (r, resp) = ui.allocate_exact_size(egui::vec2(w, 42.0), egui::Sense::click());
                paint_table_swatch(ui, r.shrink(2.0), &d.wb, name);
                let edge = if *name == current {
                    egui::Stroke::new(2.0, t.accent)
                } else if resp.hovered() {
                    egui::Stroke::new(1.5, t.text_dim)
                } else {
                    egui::Stroke::new(1.0, t.ribbon_border)
                };
                ui.painter().rect_stroke(r, 6.0, edge, egui::StrokeKind::Inside);
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, *name == current, *name));
                if resp.on_hover_text(*name).clicked() {
                    clicked = Some(*name);
                }
            }
        });
    }
    if let Some(name) = clicked {
        act(app, "table.style", json!({"table": tname, "style": name}));
    }
    let more = row(ui, Some(Icon::FormatTable), "More styles", "More Table Styles", Trail::Menu);
    kit::menu(&more, false, |ui| table_gallery(app, ui, "table.style"));
}

fn chart_panel(app: &mut SheetApp, ui: &mut Ui) {
    let Some(id) = app.selected_chart() else { return };
    section(ui, "Chart");
    tiles(ui, |g| {
        let ct = g.tile(Icon::ChartBar, "Chart type", "Change Chart Type", true);
        kit::menu(&ct, false, |ui| {
            for (label, k, s) in [
                ("Clustered Column", "column", ""),
                ("Stacked Column", "column", "stacked"),
                ("Bar", "bar", ""),
                ("Line", "line", "markers"),
                ("Area", "area", ""),
                ("Pie", "pie", ""),
                ("Doughnut", "doughnut", ""),
                ("Scatter", "scatter", ""),
                ("Radar", "radar", ""),
                ("Waterfall", "waterfall", ""),
                ("Funnel", "funnel", ""),
                ("Treemap", "treemap", ""),
            ] {
                if ui.button(crate::i18n::current(ui.ctx()).tr(label)).clicked() {
                    act(app, "chart.set", json!({"chart": id, "type": k, "subtype": s}));
                }
            }
        });
        if g.tile(Icon::Table, "Select data", "Select Data", false).clicked() {
            app.open_dialog("selectData", json!({"chart": id}));
        }
        if g.tile(Icon::Redo, "Switch rows and columns", "Switch Row/Column", false).clicked() {
            act(app, "chart.switchRowColumn", json!({"chart": id}));
        }
    });
    section(ui, "Elements");
    cmd_row(app, ui, Icon::TextBox, "Chart title", "Edit chart title", "dialog:chartTitle", json!({"chart": id}));
    menu_row(
        app,
        ui,
        Icon::Chart,
        "Legend",
        "Where the legend sits",
        &[
            ("Legend: Bottom", "chart.set", json!({"chart": id, "legend": "bottom"})),
            ("Legend: Right", "chart.set", json!({"chart": id, "legend": "right"})),
            ("Legend: Top", "chart.set", json!({"chart": id, "legend": "top"})),
            ("Legend: None", "chart.set", json!({"chart": id, "legend": "none"})),
        ],
    );
    menu_row(
        app,
        ui,
        Icon::Chart,
        "Labels and gridlines",
        "Data labels, data table and gridlines",
        &[
            ("Data Labels: Show", "chart.set", json!({"chart": id, "dataLabels": true})),
            ("Data Labels: None", "chart.set", json!({"chart": id, "dataLabels": false})),
            ("-", "", json!(null)),
            ("Data Table: With Legend Keys", "chart.addElement", json!({"chart": id, "element": "dataTable", "dataTableKeys": true})),
            ("Data Table: No Legend Keys", "chart.addElement", json!({"chart": id, "element": "dataTable", "dataTableKeys": false})),
            ("Data Table: None", "chart.addElement", json!({"chart": id, "element": "dataTable", "on": false})),
            ("-", "", json!(null)),
            ("Gridlines: Show", "chart.set", json!({"chart": id, "gridlines": true})),
            ("Gridlines: None", "chart.set", json!({"chart": id, "gridlines": false})),
        ],
    );
    if row(ui, Some(Icon::Settings), "Format pane", "Format Chart pane", Trail::None).clicked() {
        app.grid.pane = Some("formatChart".into());
    }
    section(ui, "Remove");
    if row(ui, Some(Icon::Delete), "Delete chart", "Delete chart", Trail::None).clicked() {
        act(app, "chart.delete", json!({"chart": id}));
        app.selected_object = None;
    }
}
