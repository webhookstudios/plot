//! The Help panel: short articles and step-by-step guides, searchable, each opening in place. An
//! article can carry a button that opens the panel or window it is about.

use egui::{RichText, Ui};

use super::kit::{self, Trail, row, section};
use crate::SheetApp;
use crate::icons::Icon;
use crate::theme::{self, Tokens};

/// Where an article's button takes you.
#[derive(Clone, Copy)]
enum Go {
    Panel(&'static str),
    Dialog(&'static str),
    Setup,
}

struct Topic {
    group: &'static str,
    title: &'static str,
    text: &'static str,
    steps: &'static [&'static str],
    tip: Option<&'static str>,
    go: Option<(&'static str, Go)>,
}

const fn topic(group: &'static str, title: &'static str, text: &'static str, steps: &'static [&'static str]) -> Topic {
    Topic { group, title, text, steps, tip: None, go: None }
}

const TOPICS: &[Topic] = &[
    Topic {
        go: Some(("Change defaults…", Go::Setup)),
        ..topic(
            "Getting started",
            "Find your way around",
            "The bar along the top formats the selected cells. The icons down the left open panels with everything else: Format, Insert, Draw, Page, Formulas, Data, Review, View and Automate. Click an icon again, or the × in the panel, to close it and give the sheet the whole window.",
            &[
                "The menu icon at the top of the rail opens New, Open, Save, Print, Export and Preferences.",
                "Hover any button to see what it does.",
                "Press Alt to show a letter on every rail icon and control, then type the letters to use them without the mouse.",
            ],
        )
    },
    topic(
        "Getting started",
        "Open, save and share workbooks",
        "Plot opens and saves workbooks in the common spreadsheet formats, plus CSV and plain text.",
        &[
            "Ctrl+O opens a workbook; Ctrl+S saves it. The title at the top says Edited, Saved or Not saved.",
            "Turn on AutoSave (top left) to save a workbook that has a file after every change.",
            "Share (top right) exports a PDF, a CSV or a web page, or saves a copy.",
        ],
    ),
    topic(
        "Getting started",
        "Undo, redo and the command search",
        "Every change can be undone, one step at a time or several at once.",
        &[
            "Ctrl+Z undoes and Ctrl+Y redoes. The arrow beside Undo lists the recent steps.",
            "The magnifier at the top right searches every command by name and runs it.",
        ],
    ),
    topic(
        "Entering data",
        "Type, edit and fill cells",
        "Click a cell and start typing to replace it, or double-click (or press F2) to edit what is there.",
        &[
            "Enter moves down and Tab moves right; Shift goes the other way.",
            "Drag the small square at the corner of the selection to continue a series (1, 2, 3… or Mon, Tue…).",
            "Format › Fill › Flash Fill completes a column from a pattern you start typing.",
        ],
    ),
    topic(
        "Entering data",
        "Rows, columns and sheets",
        "Insert or remove rows, columns and sheets from Format › Rows, columns and sheets, or right-click a row or column heading.",
        &[
            "Drag the line between two headings to resize; double-click it to fit the contents.",
            "The + beside the sheet tabs adds a sheet. Right-click a tab to rename, move, color or hide it.",
            "View › Freeze panes keeps headings in view while you scroll.",
        ],
    ),
    Topic {
        go: Some(("Open Formulas", Go::Panel("Formulas"))),
        ..topic(
            "Formulas",
            "Write a formula",
            "A formula starts with =. It can do math (=A1*2), use functions (=SUM(B2:B10)) and refer to other sheets (=Sheet2!A1).",
            &[
                "Type = then click cells to put their references in the formula.",
                "Colored outlines on the sheet match each reference in the formula bar.",
                "Press F4 while editing a reference to switch it between relative and absolute ($A$1).",
            ],
        )
    },
    topic(
        "Formulas",
        "Find and use functions",
        "Formulas › Insert function searches every function and explains its arguments. The colored books list functions by kind: math, text, dates, lookup and more.",
        &[
            "AutoSum adds the cells above or to the left; its menu also averages, counts and finds the largest or smallest.",
            "Recently used remembers the functions you entered last.",
        ],
    ),
    topic(
        "Formulas",
        "Fix formula errors",
        "A green corner marks a cell that may have a mistake; errors such as #DIV/0! or #REF! show in the cell itself.",
        &[
            "Formulas › Error checking walks through each problem and explains it.",
            "Trace precedents and Trace dependents draw arrows to the cells a formula uses or feeds.",
            "Evaluate formula steps through a formula one part at a time.",
        ],
    ),
    topic(
        "Formulas",
        "Names for cells and ranges",
        "A name such as TaxRate reads better in a formula than $B$2.",
        &[
            "Select the cells, type a name in the box left of the formula bar and press Enter.",
            "Formulas › Name manager lists, edits and removes names.",
        ],
    ),
    Topic {
        go: Some(("Open Format", Go::Panel("Home"))),
        tip: Some("Clear formatting (the eraser at the end of the bar) removes every format from the selection and keeps the values."),
        ..topic(
            "Formatting",
            "Format cells",
            "The format bar sets the font, size, bold and italic, colors, borders, alignment and number format of the selected cells.",
            &[
                "The number box shows each format previewed on the active cell: currency, percent, dates and more.",
                "Format › Format cells… has every option in one window.",
                "Format Painter copies the look of one cell to others: click it, then click or drag over the cells. Double-click it to keep it on.",
            ],
        )
    },
    topic(
        "Formatting",
        "Conditional formatting",
        "Color cells by their values: highlight the largest, draw data bars, or mark duplicates.",
        &["Select the cells and choose Format › Conditional formatting.", "Manage rules in the same menu changes or removes them."],
    ),
    Topic {
        go: Some(("Open Insert", Go::Panel("Insert"))),
        ..topic(
            "Tables and data",
            "Turn a range into a table",
            "A table keeps a header row, banded rows, filter buttons and its own name, and grows as you add rows.",
            &[
                "Select the data and choose Insert › Table (or Format › Format as table to pick a style).",
                "With a cell in the table, the Table icon appears on the rail: switch the total row and banding on or off, rename it, or pick a style.",
            ],
        )
    },
    topic(
        "Tables and data",
        "Sort and filter",
        "Data › Sort A to Z and Sort Z to A sort by the active column; Custom sort sorts by several columns.",
        &[
            "Data › Filter adds a button to each heading: pick values, or a condition, to show only matching rows.",
            "Clear filter shows every row again.",
        ],
    ),
    topic(
        "Tables and data",
        "Clean up data",
        "Data › Remove duplicates, Text to columns and Data validation tidy and check what was entered.",
        &[
            "Text to columns splits one column at commas, spaces or fixed widths.",
            "Data validation limits a cell to a list, a range of numbers or dates, and can show a message.",
        ],
    ),
    topic(
        "Tables and data",
        "Summaries and what-if",
        "PivotTables summarize a table by any column; what-if tools find the input that gives a result you want.",
        &[
            "Insert › PivotTable, then drag fields into rows, columns and values.",
            "Data › What-if analysis › Goal seek changes one cell until a formula reaches a target.",
            "Data › Solver finds the best values for several cells within limits.",
        ],
    ),
    Topic {
        go: Some(("Open Insert", Go::Panel("Insert"))),
        ..topic(
            "Charts and pictures",
            "Make a chart",
            "Select the data, including its headings, and pick a chart under Insert › Charts. Recommended suggests one for your data.",
            &[
                "With the chart selected, the Chart icon appears on the rail: change its type, data, title, legend and labels.",
                "Drag the chart to move it and its corners to resize it.",
                "Sparklines draw a tiny chart inside a cell.",
            ],
        )
    },
    topic(
        "Charts and pictures",
        "Pictures, shapes and text",
        "Insert › Pictures places a picture over the cells or inside one; Shapes, Icons, Text box, Decorative text and Equation add the rest.",
        &["Right-click an object for its options; Delete removes it."],
    ),
    Topic {
        go: Some(("Open Page", Go::Panel("Page Layout"))),
        ..topic(
            "Printing",
            "Print and export a PDF",
            "Page sets orientation, margins, paper size, what to print and which rows repeat on every page.",
            &[
                "View › Page layout shows the pages with their margins, header and footer.",
                "Insert › Header and footer edits them in place: page numbers, dates, the file or sheet name.",
                "Menu › Print, or Share › Export as PDF.",
            ],
        )
    },
    topic(
        "Working together",
        "Comments, notes and protection",
        "Review › New comment starts a conversation on a cell; Notes are simple sticky notes.",
        &[
            "The comment icon at the top right shows every comment in one pane.",
            "Review › Protect sheet stops changes to locked cells; Protect workbook stops adding, moving or deleting sheets.",
        ],
    ),
    Topic {
        go: Some(("Open Automate", Go::Panel("Automate"))),
        ..topic(
            "Automating",
            "Record and run macros",
            "A macro repeats a series of steps. Automate › Record macro records what you do; Run macro plays it back on the selection.",
            &[
                "Relative references makes a recorded macro work from whichever cell is selected.",
                "New macro writes one step by step; Macros lists, edits and deletes them.",
                "The action journal lists every command run this session.",
            ],
        )
    },
    Topic {
        go: Some(("Open View", Go::Panel("View"))),
        ..topic(
            "Plot",
            "Themes, language and size",
            "The palette button at the top right picks one of 12 themes and light, dark or matching the desktop. Hover a theme to preview it.",
            &[
                "View › Interface size makes everything larger or smaller.",
                "View › Interface language changes the language of menus and buttons.",
                "Change defaults… sets how new workbooks start and the name on your comments.",
            ],
        )
    },
    Topic {
        go: Some(("Keyboard shortcuts", Go::Dialog("commandSearch"))),
        ..topic(
            "Plot",
            "Keyboard shortcuts",
            "The common shortcuts: Ctrl+C, Ctrl+X and Ctrl+V copy, cut and paste; Ctrl+B, Ctrl+I and Ctrl+U bold, italicize and underline; Ctrl+F finds and Ctrl+H replaces.",
            &[
                "Ctrl+Arrow jumps to the edge of the data; add Shift to select as you go.",
                "Ctrl+; enters today's date and Ctrl+Shift+; the time.",
                "F4 switches a reference between relative and absolute while you edit a formula.",
                "The command search lists every command with its shortcut.",
            ],
        )
    },
];

/// Whether a topic mentions every word of `query` (case-insensitive).
fn matches(t: &Topic, query: &str) -> bool {
    let hay = format!("{} {} {} {}", t.group, t.title, t.text, t.steps.join(" ")).to_lowercase();
    query.to_lowercase().split_whitespace().all(|w| hay.contains(w))
}

/// The Help panel's contents.
pub fn panel(app: &mut SheetApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    let query_id = egui::Id::unique("plot.help.query");
    let open_id = egui::Id::unique("plot.help.open");
    let mut query = ui.ctx().data(|d| d.get_temp::<String>(query_id)).unwrap_or_default();
    let mut open = ui.ctx().data(|d| d.get_temp::<Option<usize>>(open_id)).unwrap_or(None);
    ui.add_space(4.0);
    let search = ui.add(egui::TextEdit::singleline(&mut query).hint_text(lang.tr("Search help")).desired_width(f32::INFINITY));
    ui.ctx().accesskit_node_builder(search.id, |node| node.set_label(lang.tr("Search help")));
    let shown: Vec<usize> = (0..TOPICS.len()).filter(|i| query.trim().is_empty() || matches(&TOPICS[*i], &query)).collect();
    if shown.is_empty() {
        ui.add_space(8.0);
        ui.label(RichText::new(lang.tr("Nothing matches. Try other words, or the command search at the top right.")).color(t.text_dim));
    }
    let mut group = "";
    let mut go = None;
    for i in shown {
        let topic = &TOPICS[i];
        if topic.group != group {
            group = topic.group;
            section(ui, group);
        }
        let is_open = open == Some(i);
        let r = row(ui, Some(if is_open { Icon::ChevronUp } else { Icon::Help }), topic.title, topic.title, Trail::None);
        if r.clicked() {
            open = if is_open { None } else { Some(i) };
        }
        if is_open {
            egui::Frame::NONE.inner_margin(egui::Margin { left: 10, right: 6, top: 2, bottom: 8 }).show(ui, |ui| {
                ui.label(RichText::new(lang.tr(topic.text)).font(theme::ui_font(13.0)).color(t.text));
                for (n, step) in topic.steps.iter().enumerate() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(format!("{}.", n + 1)).font(theme::ui_bold(12.5)).color(t.accent));
                        ui.label(RichText::new(lang.tr(step)).font(theme::ui_font(12.5)).color(t.text));
                    });
                }
                if let Some(tip) = topic.tip {
                    ui.add_space(4.0);
                    ui.label(RichText::new(lang.tr(tip)).font(theme::ui_font(12.0)).italics().color(t.text_dim));
                }
                if let Some((label, target)) = topic.go {
                    ui.add_space(6.0);
                    if kit::row(ui, Some(Icon::Right), label, label, Trail::None).clicked() {
                        go = Some(target);
                    }
                }
            });
        }
    }
    ui.ctx().data_mut(|d| {
        d.insert_temp(query_id, query);
        d.insert_temp(open_id, open);
    });
    match go {
        Some(Go::Panel(tab)) => {
            app.ui.ribbon_tab = tab.to_string();
            app.ui.home_panel = tab == "Home";
            app.ui.ribbon_collapsed = false;
        }
        Some(Go::Dialog(name)) => app.open_dialog(name, serde_json::json!({})),
        Some(Go::Setup) => app.ui.setup_open = true,
        None => {}
    }
}
