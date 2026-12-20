//! The Sedge theme picker: the 12 palettes, each with its accent swatch and a miniature preview of
//! Plot beside the hovered row, then System / Light / Dark. Shared by the title bar's Theme
//! button, the View tab and File › Options so they always agree.

use egui::{Color32, Pos2, Rect, Sense, Stroke, Ui, vec2};
use serde_json::json;

use crate::SheetApp;
use crate::theme::{self, SEDGE_THEMES, Tokens};

/// The palette rows. Clicking one runs `view.palette`; hovering shows the preview.
pub fn palette_rows(app: &mut SheetApp, ui: &mut Ui) {
    let lang = app.ui.language;
    let dark = ui.ctx().theme() == egui::Theme::Dark;
    let current = theme::palette_id();
    for (id, label, _) in SEDGE_THEMES {
        let selected = *id == current;
        let t = Tokens::get(ui.ctx());
        let width = ui.available_width().max(170.0);
        let (rect, resp) = ui.allocate_exact_size(vec2(width, 26.0), Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, selected, lang.tr(label)));
        if resp.hovered() {
            ui.painter().rect_filled(rect, 6.0, t.hover);
            preview(ui.ctx(), id, lang.tr(label), dark, rect);
        }
        let swatch = egui::pos2(rect.left() + 14.0, rect.center().y);
        ui.painter().circle_filled(swatch, 7.0, theme::palette_swatch(id, dark));
        ui.painter().circle_stroke(swatch, 7.0, Stroke::new(1.0, t.ribbon_border));
        let font = if selected { theme::ui_bold(13.0) } else { theme::ui_font(13.0) };
        ui.painter().text(egui::pos2(rect.left() + 30.0, rect.center().y), egui::Align2::LEFT_CENTER, lang.tr(label), font, t.text);
        if selected {
            crate::icons::paint(
                ui.painter(),
                Rect::from_center_size(egui::pos2(rect.right() - 14.0, rect.center().y), vec2(14.0, 14.0)),
                crate::icons::Icon::Check,
                t.accent,
            );
        }
        if resp.clicked() {
            app.run_or_alert("view.palette", json!({"id": id}));
        }
    }
}

/// System / Light / Dark radio rows (`view.theme`).
pub fn mode_rows(app: &mut SheetApp, ui: &mut Ui) {
    let lang = app.ui.language;
    let mode = app.ui.theme_mode();
    for (value, label) in [("system", "System"), ("light", "Light"), ("dark", "Dark")] {
        if ui.radio(mode == value, lang.tr(label)).clicked() {
            app.run_or_alert("view.theme", json!({"mode": value}));
        }
    }
}

/// The whole picker, as the body of a popup menu.
pub fn menu(app: &mut SheetApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    ui.set_min_width(200.0);
    ui.label(egui::RichText::new(lang.tr("Theme")).font(theme::ui_bold(12.0)).color(t.text_dim));
    palette_rows(app, ui);
    ui.separator();
    ui.label(egui::RichText::new(lang.tr("Appearance")).font(theme::ui_bold(12.0)).color(t.text_dim));
    mode_rows(app, ui);
    follow_rows(app, ui);
}

/// "Apply to all apps" (`view.followShared`) with how many apps follow the shared look, and a way
/// to Grove's Appearance page when Grove is installed. Nothing before the follower has started.
pub fn follow_rows(app: &mut SheetApp, ui: &mut Ui) {
    let Some((on, following, grove)) = app.follow_state() else { return };
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    ui.separator();
    let mut value = on;
    if ui.checkbox(&mut value, lang.tr("Apply to all apps")).changed() {
        app.run_or_alert("view.followShared", json!({"on": value}));
    }
    let note = if !on {
        lang.tr("Plot keeps its own look").to_string()
    } else if following > 1 {
        lang.tr("{count} apps follow it").replace("{count}", &following.to_string())
    } else {
        lang.tr("Only Plot so far").to_string()
    };
    ui.add(egui::Label::new(egui::RichText::new(note).font(theme::ui_font(11.5)).color(t.text_dim)).extend());
    if grove && ui.link(lang.tr("Manage in Grove…")).clicked() {
        app.run_or_alert("view.openGrove", json!({}));
        ui.close();
    }
}

/// A miniature of Plot in palette `id` beside `row`: title bar, ribbon tabs, a sheet, sheet tabs.
pub fn preview(ctx: &egui::Context, id: &str, label: &str, dark: bool, row: Rect) {
    let t = Tokens::for_palette(id, dark);
    let size = vec2(248.0, 168.0);
    let screen = ctx.content_rect();
    let x = if row.right() + 16.0 + size.x <= screen.right() { row.right() + 16.0 } else { row.left() - 16.0 - size.x };
    let at = Pos2::new(x.max(screen.left() + 4.0), (row.top() - 40.0).clamp(screen.top() + 4.0, (screen.bottom() - size.y - 4.0).max(screen.top())));
    egui::Area::new(egui::Id::unique("plot.themePreview")).order(egui::Order::Tooltip).fixed_pos(at).interactable(false).show(ctx, |ui| {
        let (frame, _) = ui.allocate_exact_size(size, Sense::hover());
        let p = ui.painter();
        p.rect_filled(frame.expand(1.0), 9.0, t.ribbon_border);
        p.rect_filled(frame, 8.0, t.window);
        // Title bar with the palette name and an accent button.
        let bar = Rect::from_min_size(frame.min, vec2(size.x, 18.0));
        p.text(bar.center(), egui::Align2::CENTER_CENTER, label, theme::ui_font(9.5), t.text);
        p.rect_filled(Rect::from_min_size(Pos2::new(frame.right() - 36.0, frame.top() + 4.0), vec2(28.0, 10.0)), 4.0, t.accent);
        // Ribbon tabs and a ribbon card.
        for i in 0..6 {
            let r = Rect::from_min_size(Pos2::new(frame.left() + 10.0 + i as f32 * 30.0, bar.bottom() + 3.0), vec2(22.0, 5.0));
            p.rect_filled(r, 1.5, if i == 0 { t.accent } else { t.text_dim });
        }
        let card = Rect::from_min_size(Pos2::new(frame.left() + 6.0, bar.bottom() + 12.0), vec2(size.x - 12.0, 24.0));
        p.rect_filled(card, 6.0, t.ribbon);
        for i in 0..9 {
            let r = Rect::from_min_size(card.min + vec2(8.0 + i as f32 * 16.0, 7.0), vec2(10.0, 10.0));
            p.rect_filled(r, 2.5, if i % 4 == 0 { t.cat[i % 8] } else { t.text_dim });
        }
        // Formula bar.
        let fbar = Rect::from_min_size(Pos2::new(frame.left() + 6.0, card.bottom() + 5.0), vec2(size.x - 12.0, 11.0));
        p.rect_filled(fbar, 3.0, t.input_bg);
        // Sheet: headers, gridlines and a selection.
        let sheet = Rect::from_min_max(Pos2::new(frame.left() + 6.0, fbar.bottom() + 5.0), Pos2::new(frame.right() - 6.0, frame.bottom() - 18.0));
        p.rect_filled(sheet, 0.0, t.grid_bg);
        let head = Rect::from_min_size(sheet.min, vec2(sheet.width(), 9.0));
        p.rect_filled(head, 0.0, t.header_bg);
        p.rect_filled(Rect::from_min_size(sheet.min, vec2(16.0, sheet.height())), 0.0, t.header_bg);
        let mut y = head.bottom() + 10.0;
        while y < sheet.bottom() {
            p.hline(sheet.x_range(), y, Stroke::new(1.0, t.gridline));
            y += 10.0;
        }
        let mut x = sheet.left() + 16.0 + 38.0;
        while x < sheet.right() {
            p.vline(x, sheet.y_range(), Stroke::new(1.0, t.gridline));
            x += 38.0;
        }
        let sel = Rect::from_min_size(Pos2::new(sheet.left() + 16.0 + 38.0, head.bottom() + 20.0), vec2(76.0, 30.0));
        p.rect_filled(sel, 0.0, t.sel_fill);
        p.rect_stroke(sel, 0.0, Stroke::new(1.5, t.sel_border), egui::StrokeKind::Inside);
        for i in 0..3 {
            let r = Rect::from_min_size(Pos2::new(sheet.left() + 22.0, head.bottom() + 3.0 + i as f32 * 10.0), vec2(24.0, 4.0));
            p.rect_filled(r, 1.0, Color32::from_gray(120));
        }
        // Sheet tabs.
        let tabs = Rect::from_min_max(Pos2::new(frame.left(), sheet.bottom()), frame.max);
        p.rect_filled(tabs, egui::CornerRadius { sw: 8, se: 8, ..Default::default() }, t.tab_bar);
        let active = Rect::from_min_size(tabs.min + vec2(24.0, 3.0), vec2(40.0, 11.0));
        p.rect_filled(active, 3.0, t.tab_active);
        p.hline(active.x_range(), active.bottom() - 1.0, Stroke::new(2.0, t.accent));
    });
}
