//! The Setup window: opens once on first run, and again from "Change defaults…". Language, the
//! Sedge theme and light or dark, how new workbooks start, and the name put on comments. Every
//! choice applies at once through its command; Done closes the window.

use egui::{Align2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::json;

use super::kit::{section, segmented};
use crate::SheetApp;
use crate::theme::{self, SEDGE_THEMES, Tokens};

/// Opens the window when it has not been seen yet, or `ui.setup` asked for it, and draws it.
pub fn show(app: &mut SheetApp, ctx: &egui::Context) {
    if !app.ui.setup_done {
        app.ui.setup_open = true;
        app.ui.setup_done = true;
    }
    if !app.ui.setup_open {
        return;
    }
    let t = Tokens::get(ctx);
    let modal = egui::Modal::new(egui::Id::unique("plot.setup"))
        .frame(egui::Frame::popup(&ctx.global_style()).fill(t.ribbon).corner_radius(14.0).inner_margin(22.0))
        .show(ctx, |ui| {
            ui.set_width(560.0_f32.min(ctx.content_rect().width() - 80.0));
            body(app, ui)
        });
    if modal.inner || modal.should_close() {
        app.ui.setup_open = false;
    }
}

/// The window's contents; true when Done is clicked.
fn body(app: &mut SheetApp, ui: &mut Ui) -> bool {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    ui.label(RichText::new(lang.tr("Welcome to Plot")).font(theme::display(28.0)).color(t.text));
    ui.label(
        RichText::new(lang.tr("Pick how Plot looks and how new workbooks start. You can change all of this later with Change defaults…"))
            .font(theme::ui_font(13.0))
            .color(t.text_dim),
    );
    ui.add_space(6.0);
    let max_h = (ui.ctx().content_rect().height() - 240.0).max(220.0);
    egui::ScrollArea::vertical().id_salt("plot.setup.body").max_height(max_h).auto_shrink([false, true]).show(ui, |ui| {
        language(app, ui);
        appearance(app, ui);
        new_workbooks(app, ui);
        identity(app, ui);
    });
    ui.add_space(14.0);
    let mut done = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(lang.tr("Changes apply as you pick them.")).font(theme::ui_font(12.0)).color(t.text_dim));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let done_btn = egui::Button::new(RichText::new(lang.tr("Done")).font(theme::ui_bold(13.5)).color(t.on_accent))
                .fill(t.accent)
                .corner_radius(8.0)
                .min_size(vec2(96.0, 32.0));
            if ui.add(done_btn).clicked() {
                done = true;
            }
        });
    });
    done
}

fn language(app: &mut SheetApp, ui: &mut Ui) {
    let heading = section(ui, "Language").id;
    let lang = app.ui.language;
    craft_ui::ComboBox::from_id_salt("plot.setup.language")
        .selected_text(lang.name())
        .width(240.0)
        .show_ui(ui, |ui| {
            for l in crate::i18n::Language::for_picker() {
                if ui.selectable_label(l == lang, l.name()).clicked() {
                    app.run_or_alert("app.language.set", json!({"language": l.code()}));
                }
            }
        })
        .response
        .labelled_by(heading);
}

fn appearance(app: &mut SheetApp, ui: &mut Ui) {
    section(ui, "Theme");
    let dark = ui.ctx().theme() == egui::Theme::Dark;
    let current = theme::palette_id();
    let (cols, gap, h) = (4usize, 8.0, 64.0);
    let w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor();
    let mut picked = None;
    for chunk in SEDGE_THEMES.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (id, label, _) in chunk {
                let on = *id == current;
                let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
                card(ui, rect, id, app.ui.language.tr(label), dark, on, resp.hovered());
                let name = app.ui.language.tr(label);
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, name));
                if resp.hovered() {
                    super::theme_menu::preview(ui.ctx(), id, name, dark, rect);
                }
                if resp.clicked() {
                    picked = Some(*id);
                }
            }
        });
        ui.add_space(gap - ui.spacing().item_spacing.y);
    }
    if let Some(id) = picked {
        app.run_or_alert("view.palette", json!({"id": id}));
    }
    ui.add_space(4.0);
    let modes = ["system", "light", "dark"];
    let selected = modes.iter().position(|m| *m == app.ui.theme_mode());
    if let Some(i) = segmented(ui, &["Match the desktop", "Light", "Dark"], selected) {
        app.run_or_alert("view.theme", json!({"mode": modes[i]}));
    }
}

/// A palette card: the palette's chrome with a strip of its accent and a sheet, and its name.
fn card(ui: &Ui, rect: Rect, id: &str, label: &str, dark: bool, on: bool, hovered: bool) {
    let t = Tokens::get(ui.ctx());
    let p = Tokens::for_palette(id, dark);
    let painter = ui.painter();
    painter.rect_filled(rect, 10.0, p.window);
    let sheet = Rect::from_min_max(rect.min + vec2(8.0, 8.0), pos2(rect.right() - 8.0, rect.bottom() - 24.0));
    painter.rect_filled(sheet, 4.0, p.grid_bg);
    painter.rect_filled(
        Rect::from_min_size(sheet.min, vec2(sheet.width(), 6.0)),
        egui::CornerRadius { nw: 4, ne: 4, ..Default::default() },
        p.header_bg,
    );
    painter.rect_filled(Rect::from_min_size(sheet.min + vec2(10.0, 10.0), vec2(26.0, 8.0)), 2.0, p.sel_fill);
    painter.rect_stroke(Rect::from_min_size(sheet.min + vec2(10.0, 10.0), vec2(26.0, 8.0)), 2.0, Stroke::new(1.2, p.sel_border), StrokeKind::Inside);
    painter.circle_filled(pos2(rect.left() + 14.0, rect.bottom() - 12.0), 5.0, p.accent);
    painter.text(pos2(rect.left() + 24.0, rect.bottom() - 12.0), Align2::LEFT_CENTER, label, theme::ui_font(12.0), p.text);
    let edge = if on {
        Stroke::new(2.0, t.accent)
    } else if hovered {
        Stroke::new(1.5, t.text_dim)
    } else {
        Stroke::new(1.0, t.ribbon_border)
    };
    painter.rect_stroke(rect, 10.0, edge, StrokeKind::Inside);
}

fn new_workbooks(app: &mut SheetApp, ui: &mut Ui) {
    section(ui, "New workbooks");
    let lang = app.ui.language;
    let prefs = app.session.prefs.clone();
    egui::Grid::new("plot.setup.defaults").num_columns(2).spacing(vec2(16.0, 10.0)).show(ui, |ui| {
        let label = ui.label(lang.tr("Font"));
        craft_ui::ComboBox::from_id_salt("plot.setup.font")
            .selected_text(&prefs.default_font)
            .width(200.0)
            .show_ui(ui, |ui| {
                for f in crate::ribbon::FONTS {
                    if ui.selectable_label(prefs.default_font == *f, *f).clicked() {
                        app.run_or_alert("options.general", json!({"defaultFont": f}));
                    }
                }
            })
            .response
            .labelled_by(label.id);
        ui.end_row();
        let label = ui.label(lang.tr("Font size"));
        let size_text = |v: f32| if v.fract() == 0.0 { format!("{}", v as i32) } else { format!("{v}") };
        craft_ui::ComboBox::from_id_salt("plot.setup.size")
            .selected_text(size_text(prefs.default_font_size))
            .width(200.0)
            .show_ui(ui, |ui| {
                for v in [8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0] {
                    if ui.selectable_label(prefs.default_font_size == v, size_text(v)).clicked() {
                        app.run_or_alert("options.general", json!({"defaultFontSize": v}));
                    }
                }
            })
            .response
            .labelled_by(label.id);
        ui.end_row();
        ui.label(lang.tr("Sheets"));
        let current = prefs.sheets_in_new_workbook.clamp(1, 255);
        ui.horizontal(|ui| {
            ui.set_width(200.0);
            if let Some(i) = segmented(ui, &["1", "2", "3", "4", "5"], (current <= 5).then(|| current - 1)) {
                app.run_or_alert("options.general", json!({"sheetsInNewWorkbook": i + 1}));
            }
        });
        ui.end_row();
    });
}

fn identity(app: &mut SheetApp, ui: &mut Ui) {
    section(ui, "Your name");
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    ui.label(
        RichText::new(lang.tr("Shown on your comments and notes, and saved as the author of new workbooks."))
            .font(theme::ui_font(12.0))
            .color(t.text_dim),
    );
    let field = egui::Id::unique("plot.setup.name");
    let current = app.session.prefs.user_name.clone();
    let typed = crate::widgets::committed_text(ui, field, &current, Some(260.0));
    ui.ctx().accesskit_node_builder(field, |node| node.set_label(lang.tr("Your name")));
    if let Some(name) = typed
        && name != current
    {
        app.run_or_alert("options.general", json!({"userName": name}));
    }
}
