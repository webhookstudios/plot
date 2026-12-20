//! The Sedge header bar: Undo and Redo, the workbook's name and state in the middle (a click opens
//! File details), then AutoSave, Find, Comments, the one teal Export button and the main menu
//! with the theme picker at its top. The classic ribbon keeps GridCraft's title bar.

use egui::{Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, text::LayoutJob, vec2};
use serde_json::json;

use crate::SheetApp;
use crate::backstage::Page;
use crate::icons::{self, Icon};
use crate::ribbon::{CONTROL_W, TITLE_BAR_H, TITLE_CONTROL_H, TITLE_LEFT_PAD};
use crate::theme::{self, Tokens};

/// A header icon button; `enabled` greys it and tells assistive technology.
fn icon(ui: &mut Ui, glyph: Icon, name: &str, enabled: bool) -> Response {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(TITLE_CONTROL_H + 4.0, TITLE_CONTROL_H), Sense::click());
    if enabled && resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 7.0, t.pressed);
    } else if enabled && resp.hovered() {
        ui.painter().rect_filled(rect, 7.0, t.hover);
    }
    let ink = if enabled { t.text } else { t.text_disabled };
    icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(16.0, 16.0)), glyph, ink);
    let label = crate::i18n::current(ui.ctx()).tr(name).to_string();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &label));
    resp.on_hover_text(label)
}

/// The workbook's state beside its name: Edited (unsaved changes), Saved, or Not saved (never
/// written to a file).
fn status(app: &SheetApp) -> &'static str {
    let lang = app.ui.language;
    match app.session.active() {
        Some(d) if d.is_dirty() => lang.tr("Edited"),
        Some(d) if d.path.is_some() => lang.tr("Saved"),
        Some(_) => lang.tr("Not saved"),
        None => "",
    }
}

/// Draws the header bar.
pub fn show(app: &mut SheetApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    egui::Panel::top("title_bar").exact_size(TITLE_BAR_H).frame(egui::Frame::NONE.fill(t.window)).show(ui, |ui| {
        let rect = ui.max_rect();
        // Dragging the empty header moves the window; a double click maximizes it.
        let bg = ui.interact(rect, ui.scope_id().with("drag_title"), Sense::click_and_drag());
        if bg.drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if bg.double_clicked() {
            let max = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
        }
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.add_space(TITLE_LEFT_PAD);
            undo_redo(app, ui);
            let left_end = ui.min_rect().right();
            let right = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if app.window_controls {
                    ui.add_space(3.0 * CONTROL_W);
                }
                ui.add_space(6.0);
                main_menu(app, ui);
                export(app, ui);
                ui.add_space(6.0);
                if icon(ui, Icon::Comment, "Comments", true).clicked() {
                    app.open_dialog("comments", json!({}));
                }
                if icon(ui, Icon::Search, "Find", true).clicked() {
                    app.open_dialog("find", json!({}));
                }
                ui.add_space(6.0);
                autosave(app, ui);
                ui.min_rect().left()
            });
            title(app, ui, rect, left_end, right.inner);
        });
    });
}

fn undo_redo(app: &mut SheetApp, ui: &mut Ui) {
    // The commands' own availability: a step to take back, and no undo group still open.
    let can_undo = plot_engine::cmd::can_undo(&app.session).is_ok();
    let can_redo = plot_engine::cmd::can_redo(&app.session).is_ok();
    let undo = icon(ui, Icon::Undo, "Undo", can_undo);
    if undo.clicked() && can_undo {
        app.run_or_alert("edit.undo", json!({}));
    }
    // A right-click lists the steps Undo would take back.
    undo.context_menu(|ui| {
        let labels: Vec<String> = if can_undo {
            app.session.active().map(|d| d.undo.iter().rev().take(20).map(|e| e.label.clone()).collect()).unwrap_or_default()
        } else {
            Vec::new()
        };
        if labels.is_empty() {
            ui.label(app.ui.language.tr("Nothing to undo"));
        }
        for (i, l) in labels.iter().enumerate() {
            if ui.button(app.ui.language.tr_fill("Undo {step}", &[("step", l)])).clicked() {
                app.run_or_alert("edit.undo", json!({"steps": i + 1}));
            }
        }
    });
    let redo = icon(ui, Icon::Redo, "Redo", can_redo);
    if redo.clicked() && can_redo {
        app.run_or_alert("edit.redo", json!({}));
    }
}

/// The workbook's name and state, centred between the two button groups; a click opens File
/// details (properties, protection).
fn title(app: &mut SheetApp, ui: &mut Ui, bar: Rect, left: f32, right: f32) {
    let t = Tokens::get(ui.ctx());
    let Some(name) = app.session.active().map(|d| d.display_title()) else { return };
    let state = status(app);
    // Room centred on the bar, never under the buttons on either side.
    let half = (bar.center().x - left).min(right - bar.center().x) - 12.0;
    if half < 40.0 {
        return;
    }
    let status_g = ui.painter().layout_no_wrap(state.to_string(), theme::ui_font(12.0), t.text_dim);
    let mut job = LayoutJob::simple_singleline(name.clone(), theme::ui_bold(13.0), t.text);
    job.wrap = egui::text::TextWrapping::truncate_at_width((2.0 * half - status_g.size().x - 10.0).max(20.0));
    let name_g = ui.painter().layout_job(job);
    let w = name_g.size().x + 10.0 + status_g.size().x;
    let r = Rect::from_center_size(bar.center(), vec2(w + 16.0, TITLE_CONTROL_H));
    let resp = ui.interact(r, ui.scope_id().with("header_title"), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 7.0, t.hover);
    }
    let x = r.left() + 8.0;
    let name_w = name_g.size().x;
    ui.painter().galley(pos2(x, bar.center().y - name_g.size().y / 2.0), name_g, t.text);
    ui.painter().galley(pos2(x + name_w + 10.0, bar.center().y - status_g.size().y / 2.0), status_g, t.text_dim);
    let lang = app.ui.language;
    let label = format!("{name} — {state}");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    if resp.on_hover_text(lang.tr("File details")).clicked() {
        app.open_backstage(Page::Info);
    }
}

/// AutoSave: save a workbook that has a file shortly after every change.
fn autosave(app: &mut SheetApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    let on = app.ui.autosave;
    let word = ui.painter().layout_no_wrap(lang.tr("AutoSave").to_string(), theme::ui_font(12.0), t.text_dim);
    let (rect, resp) = ui.allocate_exact_size(vec2(word.size().x + 50.0, TITLE_CONTROL_H), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 7.0, t.hover);
    }
    let track = Rect::from_min_size(pos2(rect.right() - 34.0, rect.center().y - 8.0), vec2(28.0, 16.0));
    ui.painter().galley(pos2(rect.left() + 4.0, rect.center().y - word.size().y / 2.0), word, t.text_dim);
    ui.painter().rect_filled(track, 8.0, if on { t.accent } else { egui::Color32::TRANSPARENT });
    ui.painter().rect_stroke(track, 8.0, Stroke::new(1.0, if on { t.accent } else { t.text_dim }), StrokeKind::Inside);
    let knob = if on { pos2(track.right() - 8.0, track.center().y) } else { pos2(track.left() + 8.0, track.center().y) };
    ui.painter().circle_filled(knob, 5.0, if on { t.on_accent } else { t.text_dim });
    let name = lang.tr("AutoSave");
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, name));
    if resp.on_hover_text(lang.tr("AutoSave: save after every change (workbooks saved to a file)")).clicked() {
        app.toggle_autosave();
    }
}

/// The teal Export button and its menu.
fn export(app: &mut SheetApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    let label = lang.tr("Export");
    let g = ui.painter().layout_no_wrap(label.to_string(), theme::ui_bold(12.5), t.on_accent);
    let (rect, resp) = ui.allocate_exact_size(vec2(g.size().x + 48.0, TITLE_CONTROL_H), Sense::click());
    let fill = if resp.is_pointer_button_down_on() {
        t.accent_dark
    } else if resp.hovered() {
        t.accent.lerp_to_gamma(t.accent_dark, 0.5)
    } else {
        t.accent
    };
    ui.painter().rect_filled(rect, 8.0, fill);
    icons::paint(ui.painter(), Rect::from_center_size(pos2(rect.left() + 15.0, rect.center().y), vec2(14.0, 14.0)), Icon::Share, t.on_accent);
    ui.painter().galley(pos2(rect.left() + 27.0, rect.center().y - g.size().y / 2.0), g, t.on_accent);
    icons::paint(ui.painter(), Rect::from_center_size(pos2(rect.right() - 11.0, rect.center().y + 1.0), vec2(9.0, 9.0)), Icon::Chevron, t.on_accent);
    // Named "Export menu" so it isn't confused with File › Export.
    let name = lang.tr("Export menu");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    let resp = resp.on_hover_text(lang.tr("Export as PDF, CSV or a web page, save a copy, or print"));
    egui::Popup::menu(&resp).show(|ui| {
        ui.set_min_width(220.0);
        if ui.button(lang.tr("Export as PDF…")).clicked() && app.commit_edit(0, 0, false, false) {
            app.run_or_alert("file.exportPdf", json!({}));
        }
        for (item, fmt) in [("Export as CSV…", "csv"), ("Export as Web Page (.html)…", "html"), ("Save a Copy as Workbook (.xlsx)…", "xlsx")] {
            if ui.button(lang.tr(item)).clicked() && app.commit_edit(0, 0, false, false) {
                app.open_dialog("saveCopy", json!({"format": fmt}));
            }
        }
        ui.separator();
        if ui.button(lang.tr("Print…")).clicked() && app.commit_edit(0, 0, false, false) {
            app.print_now(json!({}));
        }
    });
}

/// The main menu: theme and appearance first, then the file commands and the app's windows.
fn main_menu(app: &mut SheetApp, ui: &mut Ui) {
    let lang = app.ui.language;
    let opener = icon(ui, Icon::More, "Main menu", true);
    egui::Popup::menu(&opener).show(|ui| {
        ui.set_min_width(220.0);
        ui.menu_button(lang.tr("Theme"), |ui| {
            // The rows fill the menu's width, so without a cap the submenu grows to the window's.
            ui.set_max_width(240.0);
            super::theme_menu::palette_rows(app, ui);
            super::theme_menu::follow_rows(app, ui);
        });
        ui.menu_button(lang.tr("Light or dark"), |ui| super::theme_menu::mode_rows(app, ui));
        if ui.button(lang.tr("Change defaults…")).clicked() {
            app.ui.setup_open = true;
        }
        ui.separator();
        if ui.button(lang.tr("New Workbook")).clicked() {
            app.run_or_alert("file.new", json!({}));
        }
        if ui.button(lang.tr("Open…")).clicked() {
            app.open_dialog("open", json!({}));
        }
        // Save and Save As include the cell still being typed, as the File menu's do.
        if ui.button(lang.tr("Save")).clicked() && app.commit_edit(0, 0, false, false) {
            app.run_or_alert("file.save", json!({}));
        }
        if ui.button(lang.tr("Save As…")).clicked() && app.commit_edit(0, 0, false, false) {
            app.run_or_alert("file.saveAs", json!({}));
        }
        if ui.button(lang.tr("Print…")).clicked() && app.commit_edit(0, 0, false, false) {
            app.print_now(json!({}));
        }
        ui.separator();
        if ui.button(lang.tr("Search commands…")).clicked() {
            app.open_dialog("commandSearch", json!({}));
        }
        if ui.button(lang.tr("File details…")).clicked() {
            app.open_backstage(Page::Info);
        }
        if ui.button(lang.tr("Preferences…")).clicked() {
            app.open_backstage(Page::Options);
        }
        if ui.button(lang.tr("Help")).clicked() {
            app.ui.ribbon_tab = "Help".into();
            app.ui.ribbon_collapsed = false;
        }
        if ui.button(lang.tr("About Plot")).clicked() {
            app.open_dialog("about", json!({}));
        }
    });
}
