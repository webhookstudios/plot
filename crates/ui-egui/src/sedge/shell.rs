//! The Sedge format bar, icon rail and side panel, in place of GridCraft's ribbon.
//!
//! - The format bar is one row: the Home tab's clipboard, font, alignment and number controls,
//!   icon only (their names stay as accessible names and tooltips).
//! - The rail lists the ribbon's tabs as icons; the contextual tabs (Table Design, Chart Design,
//!   Header & Footer) join it, in the accent colour, while their object is selected.
//! - The side panel shows the chosen tab's controls, wrapped into a column. `ui.ribbonTab` is the
//!   open panel and `ui.ribbonCollapsed` closes it, so the ribbon commands, keytips and saved
//!   preferences keep working unchanged.

use egui::{Align2, Rect, Sense, Stroke, Ui, pos2, vec2};

use crate::SheetApp;
use crate::icons::{self, Icon};
use crate::ribbon;
use crate::theme::{self, Tokens};

/// Width of the icon rail.
pub const RAIL_W: f32 = 48.0;
/// Width of the side panel's content column.
pub const PANEL_W: f32 = 300.0;
/// Height of the format bar.
pub const BAR_H: f32 = 44.0;

/// The rail's entries: ribbon tab, icon, tooltip.
const RAIL: &[(&str, Icon, &str)] = &[
    ("Home", Icon::Brush, "Styles, cells and editing"),
    ("Insert", Icon::Plus, "Insert tables, charts, pictures and more"),
    ("Draw", Icon::Pen, "Draw on the sheet"),
    ("Page Layout", Icon::PageLayout, "Themes, margins and printing"),
    ("Formulas", Icon::Function, "Functions, names and auditing"),
    ("Data", Icon::Filter, "Sort, filter and data tools"),
    ("Review", Icon::Spell, "Spelling, comments and protection"),
    ("View", Icon::Zoom, "Views, panes, zoom and theme"),
    ("Automate", Icon::Macro, "Scripts and macros"),
];

/// The icon of a contextual tab on the rail.
fn contextual_icon(tab: &str) -> Icon {
    match tab {
        "Table Design" => Icon::Table,
        "Chart Design" => Icon::ChartBar,
        _ => Icon::Header,
    }
}

/// The one-row format bar under the header.
pub fn format_bar(app: &mut SheetApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    egui::Panel::top("sedge_format_bar")
        .exact_size(BAR_H)
        .frame(egui::Frame::NONE.fill(t.window).inner_margin(egui::Margin { left: 8, right: 8, top: 4, bottom: 4 }))
        .show(ui, |ui| {
            let card = ui.max_rect();
            ui.painter().rect_filled(card, 10.0, t.ribbon);
            ui.painter().rect_stroke(card, 10.0, Stroke::new(1.0, t.ribbon_border), egui::StrokeKind::Inside);
            let inner = card.shrink2(vec2(8.0, 0.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                egui::ScrollArea::horizontal()
                    .id_salt("sedge_format_bar_scroll")
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        ui.set_min_height(inner.height());
                        ui.horizontal_centered(|ui| super::format_bar::controls(app, ui));
                    });
            });
        });
}

/// The icon rail and, when a panel is open, the side panel beside it.
pub fn side(app: &mut SheetApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    // A contextual panel exists only while its object is selected.
    let contextual = ribbon::available_contextual_tabs(app);
    if ribbon::CONTEXTUAL.contains(&app.ui.ribbon_tab.as_str()) && !contextual.contains(&app.ui.ribbon_tab.as_str()) {
        app.ui.ribbon_tab = "Home".to_string();
    }
    egui::Panel::left("sedge_rail")
        .exact_size(RAIL_W)
        .resizable(false)
        .frame(egui::Frame::NONE.fill(t.window).inner_margin(egui::Margin { left: 6, right: 6, top: 6, bottom: 8 }))
        .show(ui, |ui| rail(app, ui, &contextual));
    if !panel_open(app) {
        return;
    }
    egui::Panel::left("sedge_side_panel")
        .exact_size(PANEL_W + 20.0)
        .resizable(false)
        .frame(egui::Frame::NONE.fill(t.window).inner_margin(egui::Margin { left: 0, right: 8, top: 6, bottom: 8 }))
        .show(ui, |ui| panel(app, ui));
}

/// Whether a side panel shows: any tab but Home while the ribbon is not collapsed, and Home only
/// once it was picked on the rail.
pub fn panel_open(app: &SheetApp) -> bool {
    !app.ui.ribbon_collapsed && (app.ui.ribbon_tab != "Home" || app.ui.home_panel)
}

fn rail(app: &mut SheetApp, ui: &mut Ui, contextual: &[&'static str]) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        // The main menu: File (Backstage: Home, New, Open, Save As, Print, Export, Options).
        if app.chrome.file_tab {
            let r = rail_button(ui, &t, Icon::Menu, lang.tr("File"), lang.tr("Menu: new, open, save, print, export and preferences"), false, false);
            if r.clicked() {
                app.open_backstage(crate::backstage::Page::Home);
            }
            ribbon::tab_keytip(app, ui, "File", r.rect.center_bottom());
            let (line, _) = ui.allocate_exact_size(vec2(RAIL_W - 16.0, 9.0), Sense::hover());
            ui.painter().hline(line.x_range(), line.center().y, Stroke::new(1.0, t.separator));
        }
        rail_tab(app, ui, &t, "Assistant", Icon::Assistant, "Ask about this workbook or have changes made", false);
        let entries: Vec<(&str, Icon, &str, bool)> = RAIL
            .iter()
            .map(|(tab, icon, tip)| (*tab, *icon, *tip, false))
            .chain(contextual.iter().map(|tab| (*tab, contextual_icon(tab), *tab, true)))
            .collect();
        for (i, (tab, icon, tip, is_ctx)) in entries.into_iter().enumerate() {
            if is_ctx && i == RAIL.len() {
                let (line, _) = ui.allocate_exact_size(vec2(RAIL_W - 16.0, 9.0), Sense::hover());
                ui.painter().hline(line.x_range(), line.center().y, Stroke::new(1.0, t.separator));
            }
            let open = app.ui.ribbon_tab == tab && panel_open(app);
            let name = format!("{} {}", lang.tr_tab(tab), lang.tr("panel"));
            let r = rail_button(ui, &t, icon, &name, &format!("{}: {}", lang.tr_tab(tab), lang.tr(tip)), open, is_ctx);
            if r.clicked() {
                if open {
                    app.ui.ribbon_collapsed = true;
                } else {
                    app.ui.ribbon_tab = tab.to_string();
                    app.ui.ribbon_collapsed = false;
                    app.ui.home_panel = tab == "Home";
                }
            }
            ribbon::tab_keytip(app, ui, tab, r.rect.center_bottom());
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
            rail_tab(app, ui, &t, "Help", Icon::Help, "Short guides to everything in Plot", false);
        });
    });
}

/// A rail button for a Sedge-only panel (Assistant, Help): opens it, or closes it when open.
fn rail_tab(app: &mut SheetApp, ui: &mut Ui, t: &Tokens, tab: &'static str, icon: Icon, tip: &str, contextual: bool) {
    let lang = app.ui.language;
    let open = app.ui.ribbon_tab == tab && panel_open(app);
    let name = format!("{} {}", lang.tr(tab), lang.tr("panel"));
    let r = rail_button(ui, t, icon, &name, &format!("{}: {}", lang.tr(tab), lang.tr(tip)), open, contextual);
    if r.clicked() {
        if open {
            app.ui.ribbon_collapsed = true;
        } else {
            app.ui.ribbon_tab = tab.to_string();
            app.ui.ribbon_collapsed = false;
            app.ui.home_panel = false;
        }
    }
}

/// One rail button: a 36 pt icon tile, with an accent pill at the left edge while its panel is open.
fn rail_button(ui: &mut Ui, t: &Tokens, icon: Icon, name: &str, tip: &str, open: bool, contextual: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
    if open {
        ui.painter().rect_filled(rect, 8.0, t.accent_soft);
        let pill = Rect::from_center_size(pos2(rect.left() - 4.0, rect.center().y), vec2(3.0, 18.0));
        ui.painter().rect_filled(pill, 1.5, t.accent);
    } else if resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 8.0, t.pressed);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 8.0, t.hover);
    }
    let color = if open || contextual { t.accent } else { t.text_dim };
    icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(20.0, 20.0)), icon, color);
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, open, name));
    let tip = tip.to_string();
    resp.on_hover_ui_at_pointer(|ui| {
        ui.label(tip);
    })
}

fn panel(app: &mut SheetApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    let card = ui.max_rect();
    ui.painter().rect_filled(card, 12.0, t.ribbon);
    ui.painter().rect_stroke(card, 12.0, Stroke::new(1.0, t.ribbon_border), egui::StrokeKind::Inside);
    let tab = app.ui.ribbon_tab.clone();
    // Heading and the close button.
    let head = Rect::from_min_size(card.min, vec2(card.width(), 40.0));
    ui.painter().text(
        pos2(head.left() + 14.0, head.center().y),
        Align2::LEFT_CENTER,
        lang.tr(super::panels::title(&tab)),
        theme::ui_bold(15.0),
        t.text,
    );
    let close_rect = Rect::from_center_size(pos2(head.right() - 20.0, head.center().y), vec2(26.0, 26.0));
    let close = ui.interact(close_rect, ui.scope_id().with("sedge_panel_close"), Sense::click());
    if close.hovered() {
        ui.painter().rect_filled(close_rect, 6.0, t.hover);
    }
    icons::paint(ui.painter(), Rect::from_center_size(close_rect.center(), vec2(14.0, 14.0)), Icon::Close, t.text_dim);
    close.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, lang.tr("Close panel")));
    if close.on_hover_text(lang.tr("Close panel")).clicked() {
        app.ui.ribbon_collapsed = true;
    }
    let body = Rect::from_min_max(pos2(card.left() + 10.0, head.bottom()), pos2(card.right() - 4.0, card.bottom() - 8.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
        // The Assistant scrolls its conversation itself, above a spend line that stays put.
        if tab == "Assistant" {
            ui.set_max_width(PANEL_W - 4.0);
            super::assistant::panel(app, ui);
            return;
        }
        egui::ScrollArea::vertical().id_salt(("sedge_panel_scroll", tab.as_str())).auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(PANEL_W - 4.0);
            super::panels::show(app, ui, &tab);
            ui.add_space(8.0);
        });
    });
}
