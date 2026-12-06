//! The Sedge side-panel controls: section headings, tile grids, list rows, toggle rows and
//! segmented choices. Every control names itself for assistive technology with its visible label,
//! shows its tooltip on hover, and takes its colours from [`Tokens`].

use egui::{Align2, Color32, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::icons::{self, Icon};
use crate::theme::{self, Tokens};

/// Height of a list row.
const ROW_H: f32 = 30.0;
/// Height of a tile.
const TILE_H: f32 = 68.0;
/// Gap between tiles.
const GAP: f32 = 6.0;

fn tr(ui: &Ui, s: &str) -> String {
    crate::i18n::current(ui.ctx()).tr(s).to_string()
}

/// A section heading: the group's name, small and muted, with room above it.
pub fn section(ui: &mut Ui, title: &str) -> Response {
    let t = Tokens::get(ui.ctx());
    ui.add_space(10.0);
    let r = ui.label(egui::RichText::new(tr(ui, title)).font(theme::ui_bold(12.0)).color(t.text_dim));
    ui.add_space(2.0);
    r
}

/// Tiles laid out `per_row` to a row, filling the panel's width.
pub fn tiles<R>(ui: &mut Ui, add: impl FnOnce(&mut Tiles<'_>) -> R) -> R {
    let width = ui.available_width();
    let mut tiles = Tiles { ui, width, per_row: 3, index: 0, row: None };
    let r = add(&mut tiles);
    tiles.finish();
    r
}

/// The tile grid being drawn (see [`tiles`]).
pub struct Tiles<'a> {
    ui: &'a mut Ui,
    width: f32,
    per_row: usize,
    index: usize,
    row: Option<Rect>,
}

impl Tiles<'_> {
    /// The width of one tile.
    fn tile_w(&self) -> f32 {
        ((self.width - GAP * (self.per_row as f32 - 1.0)) / self.per_row as f32).floor()
    }

    /// The rectangle for the next tile, starting a new row when this one is full.
    fn next_rect(&mut self) -> Rect {
        let col = self.index % self.per_row;
        if col == 0 {
            if self.index > 0 {
                self.ui.add_space(GAP - self.ui.spacing().item_spacing.y);
            }
            let (r, _) = self.ui.allocate_exact_size(vec2(self.width, TILE_H), Sense::hover());
            self.row = Some(r);
        }
        self.index += 1;
        let row = self.row.unwrap_or(Rect::NOTHING);
        let w = self.tile_w();
        Rect::from_min_size(pos2(row.left() + col as f32 * (w + GAP), row.top()), vec2(w, TILE_H))
    }

    fn finish(&mut self) {
        self.ui.add_space(2.0);
    }

    /// A tile: an icon over its label. `menu` draws a small arrow: the caller opens a menu on click.
    pub fn tile(&mut self, icon: Icon, label: &str, tip: &str, menu: bool) -> Response {
        self.tile_with(icon, None, label, tip, menu, false)
    }

    /// A tile that stays highlighted while `on` (a drawing tool, a shown pane).
    pub fn toggle(&mut self, icon: Icon, label: &str, tip: &str, on: bool) -> Response {
        self.tile_with(icon, None, label, tip, false, on)
    }

    /// A tile whose icon takes an accent colour (a category book, a pen's ink).
    pub fn tile_with(&mut self, icon: Icon, accent: Option<Color32>, label: &str, tip: &str, menu: bool, on: bool) -> Response {
        let rect = self.next_rect();
        let ui = &mut *self.ui;
        let t = Tokens::get(ui.ctx());
        let id = ui.scope_id().with(("sedge_tile", label, self.index));
        let resp = ui.interact(rect, id, Sense::click());
        let base = t.ribbon.lerp_to_gamma(t.window, 0.55);
        let fill = if on {
            t.accent_soft
        } else if resp.is_pointer_button_down_on() {
            t.pressed
        } else if resp.hovered() {
            t.hover
        } else {
            base
        };
        ui.painter().rect_filled(rect, 10.0, fill);
        let edge = if on { t.accent } else { t.ribbon_border };
        ui.painter().rect_stroke(rect, 10.0, Stroke::new(1.0, edge), StrokeKind::Inside);
        let enabled = ui.is_enabled();
        let ink = if enabled { t.text } else { t.text_disabled };
        icons::paint_accent(ui.painter(), Rect::from_center_size(pos2(rect.center().x, rect.top() + 22.0), vec2(22.0, 22.0)), icon, ink, accent);
        let name = tr(ui, label);
        let galley = ui.painter().layout(name.to_string(), theme::ui_font(11.5), ink, rect.width() - 10.0);
        let text_top = rect.top() + 38.0;
        ui.painter().with_clip_rect(rect.shrink(2.0)).galley(pos2(rect.center().x - galley.size().x / 2.0, text_top), galley, ink);
        if menu {
            icons::paint(
                ui.painter(),
                Rect::from_center_size(pos2(rect.right() - 10.0, rect.top() + 10.0), vec2(9.0, 9.0)),
                Icon::Chevron,
                t.text_dim,
            );
        }
        if on {
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, true, &name));
        } else {
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &name));
        }
        resp.on_hover_text(tr(ui, tip))
    }
}

/// What sits at the right end of a [`row`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trail {
    None,
    /// An arrow: the row opens a menu.
    Menu,
    /// A switch, on or off: the row toggles a setting.
    Switch(bool),
}

/// A full-width list row: icon, label and, at the right, a menu arrow or a switch.
pub fn row(ui: &mut Ui, icon: Option<Icon>, label: &str, tip: &str, trail: Trail) -> Response {
    row_accent(ui, icon, None, label, tip, trail)
}

/// [`row`] whose icon takes an accent colour.
pub fn row_accent(ui: &mut Ui, icon: Option<Icon>, accent: Option<Color32>, label: &str, tip: &str, trail: Trail) -> Response {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
    if resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 8.0, t.pressed);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 8.0, t.hover);
    }
    let enabled = ui.is_enabled();
    let ink = if enabled { t.text } else { t.text_disabled };
    let mut x = rect.left() + 8.0;
    if let Some(icon) = icon {
        icons::paint_accent(ui.painter(), Rect::from_center_size(pos2(x + 8.0, rect.center().y), vec2(16.0, 16.0)), icon, ink, accent);
        x += 26.0;
    }
    let name = tr(ui, label);
    let right_room = match trail {
        Trail::None => 8.0,
        Trail::Menu => 24.0,
        Trail::Switch(_) => 48.0,
    };
    let galley = ui.painter().layout_no_wrap(name.to_string(), theme::ui_font(13.0), ink);
    let clip = Rect::from_min_max(pos2(x, rect.top()), pos2(rect.right() - right_room, rect.bottom()));
    ui.painter().with_clip_rect(clip).galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, ink);
    match trail {
        Trail::None => {
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &name));
        }
        Trail::Menu => {
            icons::paint(ui.painter(), Rect::from_center_size(pos2(rect.right() - 13.0, rect.center().y), vec2(10.0, 10.0)), Icon::Right, t.text_dim);
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &name));
        }
        Trail::Switch(on) => {
            let track = Rect::from_center_size(pos2(rect.right() - 24.0, rect.center().y), vec2(32.0, 18.0));
            ui.painter().rect_filled(track, 9.0, if on { t.accent } else { Color32::TRANSPARENT });
            ui.painter().rect_stroke(track, 9.0, Stroke::new(1.0, if on { t.accent } else { t.text_dim }), StrokeKind::Inside);
            let knob = if on { pos2(track.right() - 9.0, track.center().y) } else { pos2(track.left() + 9.0, track.center().y) };
            ui.painter().circle_filled(knob, 6.0, if on { t.on_accent } else { t.text_dim });
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, on, &name));
        }
    }
    resp.on_hover_text(tr(ui, tip))
}

/// A row of mutually exclusive choices drawn as one pill; returns the index clicked.
pub fn segmented(ui: &mut Ui, choices: &[&str], selected: Option<usize>) -> Option<usize> {
    let t = Tokens::get(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    ui.painter().rect_filled(rect, 9.0, t.ribbon.lerp_to_gamma(t.window, 0.55));
    ui.painter().rect_stroke(rect, 9.0, Stroke::new(1.0, t.ribbon_border), StrokeKind::Inside);
    let w = rect.width() / choices.len().max(1) as f32;
    let mut clicked = None;
    for (i, label) in choices.iter().enumerate() {
        let r = Rect::from_min_size(pos2(rect.left() + i as f32 * w, rect.top()), vec2(w, rect.height())).shrink(3.0);
        let resp = ui.interact(r, ui.scope_id().with(("sedge_segment", *label)), Sense::click());
        let on = selected == Some(i);
        if on {
            ui.painter().rect_filled(r, 7.0, t.accent);
        } else if resp.hovered() {
            ui.painter().rect_filled(r, 7.0, t.hover);
        }
        let name = tr(ui, label);
        let ink = if on { t.on_accent } else { t.text };
        let font = if on { theme::ui_bold(12.0) } else { theme::ui_font(12.0) };
        ui.painter().with_clip_rect(r).text(r.center(), Align2::CENTER_CENTER, &name, font, ink);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, &name));
        if resp.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

/// Opens `body` as a menu under `anchor` when it is clicked (or `forced` by a keytip).
pub fn menu(anchor: &Response, forced: bool, body: impl FnOnce(&mut Ui)) {
    let open = if forced { Some(egui::SetOpenCommand::Bool(true)) } else { anchor.clicked().then_some(egui::SetOpenCommand::Toggle) };
    egui::Popup::menu(anchor).open_memory(open).show(body);
}
