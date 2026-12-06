//! The Sedge format bar: one row of Plot's own controls for the selection's look, in groups
//! (clipboard, font, style, color, alignment, number) divided by thin rules. Every control has a
//! visible icon or value, a tooltip, and an accessible name; they run the same commands as the
//! ribbon's Home tab and open the same menus.

use egui::{Align2, Color32, FontId, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use gridcraft_engine::model::{HAlign, VAlign};
use serde_json::json;

use crate::SheetApp;
use crate::icons::{self, Icon};
use crate::ribbon::controls::{ComboResult, act, active_style, control_keytip, editable_combo, invoke, menu_items, theme_colors};
use crate::ribbon::home::{ACCOUNTING_SYMBOLS, FONTS, size_box};
use crate::theme::{self, Tokens};
use crate::widgets::color_palette;

/// Height of a control.
const H: f32 = 28.0;

fn tr(ui: &Ui, s: &str) -> String {
    crate::i18n::current(ui.ctx()).tr(s).to_string()
}

/// Paints a control's hover, pressed or on background.
fn paint_state(ui: &Ui, rect: Rect, resp: &Response, on: bool) {
    let t = Tokens::get(ui.ctx());
    let fill = if on {
        t.accent_soft
    } else if resp.is_pointer_button_down_on() {
        t.pressed
    } else if resp.hovered() || resp.has_focus() {
        t.hover
    } else {
        return;
    };
    ui.painter().rect_filled(rect, 7.0, fill);
}

/// An icon button; `on` draws it switched on (Bold while the cell is bold).
fn btn(ui: &mut Ui, icon: Icon, name: &str, on: Option<bool>) -> Response {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(H, H), Sense::click());
    let is_on = on == Some(true);
    paint_state(ui, rect, &resp, is_on);
    let ink = if is_on { t.accent } else { t.text };
    icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(16.0, 16.0)), icon, ink);
    let label = tr(ui, name);
    let enabled = ui.is_enabled();
    match on {
        Some(v) => resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, v, &label)),
        None => resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &label)),
    }
    resp.on_hover_text(label)
}

/// A split button: the icon runs the default action, the narrow arrow beside it opens a menu.
/// `bar` paints a colour bar under the icon (the last fill or text colour). The arrow's name is
/// `arrow_name`.
fn split(ui: &mut Ui, icon: Icon, bar: Option<Color32>, name: &str, arrow_name: &str) -> (Response, Response) {
    let t = Tokens::get(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(H + 14.0, H), Sense::hover());
    let main_r = Rect::from_min_size(rect.min, vec2(H, H));
    let arrow_r = Rect::from_min_max(pos2(main_r.right(), rect.top()), rect.max);
    let main = ui.interact(main_r, ui.scope_id().with((name, "main")), Sense::click());
    let arrow = ui.interact(arrow_r, ui.scope_id().with((name, "arrow")), Sense::click());
    if main.hovered() || arrow.hovered() {
        ui.painter().rect_stroke(rect, 7.0, Stroke::new(1.0, t.ribbon_border), StrokeKind::Inside);
    }
    paint_state(ui, main_r, &main, false);
    paint_state(ui, arrow_r, &arrow, false);
    let icon_at = if bar.is_some() { main_r.center() - vec2(0.0, 2.5) } else { main_r.center() };
    icons::paint(ui.painter(), Rect::from_center_size(icon_at, vec2(16.0, 16.0)), icon, t.text);
    if let Some(c) = bar {
        let swatch = Rect::from_center_size(pos2(main_r.center().x, main_r.bottom() - 6.0), vec2(16.0, 3.5));
        ui.painter().rect_filled(swatch, 1.5, c);
        ui.painter().rect_stroke(swatch, 1.5, Stroke::new(0.5, t.ribbon_border), StrokeKind::Outside);
    }
    icons::paint(ui.painter(), Rect::from_center_size(arrow_r.center(), vec2(9.0, 9.0)), Icon::Chevron, t.text_dim);
    let (label, arrow_label) = (tr(ui, name), tr(ui, arrow_name));
    let enabled = ui.is_enabled();
    main.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &label));
    arrow.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &arrow_label));
    (main.on_hover_text(label), arrow.on_hover_text(arrow_label))
}

/// A value field that opens a list: the value (in `font` when given) and an arrow, framed like a
/// text box.
fn field(ui: &mut Ui, text: &str, font: Option<FontId>, width: f32, name: &str) -> Response {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(width, H), Sense::click());
    let fill = if resp.hovered() || resp.has_focus() { t.input_bg.lerp_to_gamma(t.hover, 0.5) } else { t.input_bg };
    ui.painter().rect_filled(rect, 7.0, fill);
    let edge = if resp.has_focus() { t.accent } else { t.input_border };
    ui.painter().rect_stroke(rect, 7.0, Stroke::new(1.0, edge), StrokeKind::Inside);
    let font = font.unwrap_or_else(|| theme::ui_font(13.0));
    let clip = Rect::from_min_max(rect.min + vec2(9.0, 0.0), pos2(rect.right() - 22.0, rect.bottom()));
    ui.painter().with_clip_rect(clip).text(pos2(clip.left(), rect.center().y), Align2::LEFT_CENTER, text, font, t.text);
    icons::paint(ui.painter(), Rect::from_center_size(pos2(rect.right() - 12.0, rect.center().y), vec2(9.0, 9.0)), Icon::Chevron, t.text_dim);
    // Named by what it shows (the current font or format), like the ribbon's boxes; the tooltip
    // says what it is.
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, text));
    resp.on_hover_text(tr(ui, name))
}

/// A thin rule between groups.
fn divider(ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    ui.add_space(3.0);
    let (r, _) = ui.allocate_exact_size(vec2(1.0, H - 8.0), Sense::hover());
    ui.painter().vline(r.center().x, r.y_range(), Stroke::new(1.0, t.separator));
    ui.add_space(3.0);
}

/// Opens `body` as a menu under `anchor` when it is clicked (or `forced` by a keytip).
fn menu(anchor: &Response, forced: bool, body: impl FnOnce(&mut Ui)) {
    let open = if forced { Some(egui::SetOpenCommand::Bool(true)) } else { anchor.clicked().then_some(egui::SetOpenCommand::Toggle) };
    egui::Popup::menu(anchor).open_memory(open).show(body);
}

/// A colour menu: the palette, applying `cmd` and remembering the pick for the split button.
fn color_menu(app: &mut SheetApp, anchor: &Response, forced: bool, cmd: &'static str, none_label: &str, fill: bool) {
    let open = if forced { Some(egui::SetOpenCommand::Bool(true)) } else { anchor.clicked().then_some(egui::SetOpenCommand::Toggle) };
    egui::Popup::menu(anchor).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).open_memory(open).show(|ui| {
        if let Some(c) = color_palette(ui, &theme_colors(app), none_label) {
            if c != "none" {
                if fill {
                    app.grid.last_fill = c.clone();
                } else {
                    app.grid.last_font_color = c.clone();
                }
            }
            let value = if c == "none" && !fill { "auto".to_string() } else { c };
            act(app, cmd, json!({"color": value}));
            ui.close();
        }
    });
}

/// A model colour (`#RRGGBB`) for a split button's bar.
fn bar_color(hex: &str) -> Option<Color32> {
    gridcraft_engine::model::Color::from_hex(hex).and_then(|c| c.resolve(&Default::default())).map(theme::color32)
}

/// Draws the format bar's controls (inside the bar's scrolling row).
pub fn controls(app: &mut SheetApp, ui: &mut Ui) {
    let st = active_style(app);
    ui.spacing_mut().item_spacing.x = 2.0;
    clipboard(app, ui);
    divider(ui);
    font(app, ui, &st);
    divider(ui);
    style(app, ui, &st);
    divider(ui);
    color(app, ui);
    divider(ui);
    alignment(app, ui, &st);
    divider(ui);
    number(app, ui, &st);
    divider(ui);
    let clear = btn(ui, Icon::Eraser, "Clear Formats", None);
    control_keytip(app, ui, &clear, "edit.clearFormats");
    if clear.clicked() {
        act(app, "edit.clearFormats", json!({}));
    }
}

fn clipboard(app: &mut SheetApp, ui: &mut Ui) {
    let (paste, paste_menu) = split(ui, Icon::Paste, None, "Paste", "Paste options");
    control_keytip(app, ui, &paste, "edit.paste");
    if paste.clicked() {
        app.paste_from_clipboard();
    }
    // The arrow opens the paste options; so do a right-click on Paste and its keytips (Alt, H, V).
    let keyed = matches!(app.keytips.prefix(), Some("HV" | "E"));
    let open = if keyed {
        Some(egui::SetOpenCommand::Bool(true))
    } else if paste_menu.clicked() || paste.secondary_clicked() {
        Some(egui::SetOpenCommand::Toggle)
    } else {
        None
    };
    egui::Popup::menu(&paste_menu).open_memory(open).show(|ui| {
        menu_items(
            app,
            ui,
            &[
                ("Paste", "edit.paste", json!({})),
                ("Paste Values", "edit.pasteSpecial", json!({"what": "values"})),
                ("Paste Formulas", "edit.pasteSpecial", json!({"what": "formulas"})),
                ("Paste Formatting", "edit.pasteSpecial", json!({"what": "formats"})),
                ("Transpose", "edit.pasteSpecial", json!({"what": "all", "transpose": true})),
                ("Paste Link", "edit.pasteSpecial", json!({"what": "all", "link": true})),
                ("-", "", json!(null)),
                ("Paste Special…", "dialog:pasteSpecial", json!({})),
            ],
        );
    });
    let cut = btn(ui, Icon::Cut, "Cut selection", None);
    control_keytip(app, ui, &cut, "edit.cut");
    if cut.clicked() {
        app.copy_to_clipboard(ui.ctx(), "edit.cut");
    }
    let copy = btn(ui, Icon::Copy, "Copy selection", None);
    control_keytip(app, ui, &copy, "edit.copy");
    if copy.clicked() {
        app.copy_to_clipboard(ui.ctx(), "edit.copy");
    }
    let painting = app.session.format_painter.is_some();
    let fp = btn(ui, Icon::Brush, "Format Painter", Some(painting));
    let fp = fp.on_hover_text(tr(ui, "Format Painter (double-click to keep it on)"));
    control_keytip(app, ui, &fp, "edit.formatPainter");
    if fp.double_clicked() {
        act(app, "edit.formatPainter", json!({"sticky": true}));
    } else if fp.clicked() {
        if painting {
            app.session.format_painter = None;
        } else {
            act(app, "edit.formatPainter", json!({}));
        }
    }
}

fn font(app: &mut SheetApp, ui: &mut Ui, st: &gridcraft_engine::model::Style) {
    let name = st.font.name.clone();
    // The font's name in its own face, when the face is installed.
    let face = FontId::new(13.5, theme::cell_family(&name, false, false));
    let f = field(ui, &name, Some(face), 150.0, "Font");
    control_keytip(app, ui, &f, "home.fontName");
    let forced = invoke(app, "home.fontName");
    let items: Vec<(&str, String)> = FONTS.iter().map(|f| (*f, f.to_string())).collect();
    if let ComboResult::Picked(value) = editable_combo(ui, &f, "font", &name, &items, forced) {
        act(app, "home.fontName", json!({"name": value}));
    }
    ui.add_space(2.0);
    let down = btn(ui, Icon::Minus, "Decrease Font Size", None);
    control_keytip(app, ui, &down, "home.decreaseFontSize");
    if down.clicked() {
        act(app, "home.decreaseFontSize", json!({}));
    }
    // The size box: type a size and press Enter, or pick one from its list.
    size_box(app, ui, st, H);
    let up = btn(ui, Icon::Plus, "Increase Font Size", None);
    control_keytip(app, ui, &up, "home.increaseFontSize");
    if up.clicked() {
        act(app, "home.increaseFontSize", json!({}));
    }
}

fn style(app: &mut SheetApp, ui: &mut Ui, st: &gridcraft_engine::model::Style) {
    for (icon, name, id, on) in [(Icon::Bold, "Bold", "home.bold", st.font.bold), (Icon::Italic, "Italic", "home.italic", st.font.italic)] {
        let r = btn(ui, icon, name, Some(on));
        control_keytip(app, ui, &r, id);
        if r.clicked() {
            act(app, id, json!({}));
        }
    }
    let (u, um) = split(ui, Icon::Underline, None, "Underline", "Underline styles");
    control_keytip(app, ui, &um, "home.underline");
    if u.clicked() {
        act(app, "home.underline", json!({}));
    }
    menu(&um, false, |ui| {
        menu_items(
            app,
            ui,
            &[("Underline", "home.underline", json!({"style": "single"})), ("Double Underline", "home.underline", json!({"style": "double"}))],
        );
    });
    let s = btn(ui, Icon::Strike, "Strikethrough", Some(st.font.strike));
    control_keytip(app, ui, &s, "home.strikethrough");
    if s.clicked() {
        act(app, "home.strikethrough", json!({}));
    }
}

fn color(app: &mut SheetApp, ui: &mut Ui) {
    let fc = app.grid.last_font_color.clone();
    let (c, cm) = split(ui, Icon::FontColor, bar_color(&fc), "Font Color", "Font colors");
    control_keytip(app, ui, &cm, "home.fontColor");
    if c.clicked() {
        act(app, "home.fontColor", json!({"color": fc}));
    }
    let forced = invoke(app, "home.fontColor");
    color_menu(app, &cm, forced, "home.fontColor", "Automatic", false);
    let fill = app.grid.last_fill.clone();
    let (f, fm) = split(ui, Icon::Fill, bar_color(&fill), "Fill Color", "Fill colors");
    control_keytip(app, ui, &fm, "home.fillColor");
    if f.clicked() {
        act(app, "home.fillColor", json!({"color": fill}));
    }
    let forced = invoke(app, "home.fillColor");
    color_menu(app, &fm, forced, "home.fillColor", "No Fill", true);
    let (b, bm) = split(ui, Icon::Borders, None, "Borders", "Border presets");
    control_keytip(app, ui, &bm, "home.borders");
    if b.clicked() {
        act(app, "home.borders", json!({"preset": app.grid.last_border.clone()}));
    }
    let prefix = app.keytips.prefix().unwrap_or_default().to_owned();
    let keyed = crate::keytips::keytip_table::opens_menu(&prefix, "home.borders");
    menu(&bm, keyed, |ui| {
        for (label, preset) in [
            ("Bottom Border", "bottom"),
            ("Top Border", "top"),
            ("Left Border", "left"),
            ("Right Border", "right"),
            ("No Border", "none"),
            ("All Borders", "all"),
            ("Outside Borders", "outside"),
            ("Thick Outside Borders", "thickOutside"),
            ("Bottom Double Border", "doubleBottom"),
            ("Thick Bottom Border", "thickBottom"),
            ("Top and Bottom Border", "topBottom"),
            ("Top and Thick Bottom Border", "topThickBottom"),
            ("Top and Double Bottom Border", "topDoubleBottom"),
            ("Inside Borders", "inside"),
        ] {
            if crate::border_preview::preset_button(ui, label, preset).clicked() {
                app.grid.last_border = preset.to_string();
                act(app, "home.borders", json!({"preset": preset}));
            }
        }
        ui.separator();
        if ui.button(tr(ui, "More Borders…")).clicked() {
            app.open_dialog("formatCells", json!({"tab": "Border"}));
        }
    });
}

fn alignment(app: &mut SheetApp, ui: &mut Ui, st: &gridcraft_engine::model::Style) {
    for (icon, h, id, name) in [
        (Icon::AlignLeft, HAlign::Left, "home.alignLeft", "Align Left"),
        (Icon::AlignCenter, HAlign::Center, "home.alignCenter", "Center"),
        (Icon::AlignRight, HAlign::Right, "home.alignRight", "Align Right"),
    ] {
        let r = btn(ui, icon, name, Some(st.align.h == h));
        control_keytip(app, ui, &r, id);
        if r.clicked() {
            act(app, id, json!({}));
        }
    }
    // Vertical alignment: one button showing the current choice, the three in its menu.
    let v_icon = match st.align.v {
        VAlign::Top => Icon::AlignTop,
        VAlign::Center => Icon::AlignMiddle,
        _ => Icon::AlignBottom,
    };
    let v = btn(ui, v_icon, "Vertical Alignment", None);
    menu(&v, false, |ui| {
        for (align, id, name) in [
            (VAlign::Top, "home.alignTop", "Top Align"),
            (VAlign::Center, "home.alignMiddle", "Middle Align"),
            (VAlign::Bottom, "home.alignBottom", "Bottom Align"),
        ] {
            let label = tr(ui, name);
            if ui.add(egui::Button::selectable(st.align.v == align, label).min_size(vec2(160.0, 24.0))).clicked() {
                act(app, id, json!({}));
                ui.close();
            }
        }
    });
    let wrap = btn(ui, Icon::Wrap, "Wrap Text", Some(st.align.wrap));
    control_keytip(app, ui, &wrap, "home.wrapText");
    if wrap.clicked() {
        act(app, "home.wrapText", json!({}));
    }
    let (m, mm) = split(ui, Icon::Merge, None, "Merge & Center", "Merge options");
    control_keytip(app, ui, &mm, "home.mergeCenter");
    if m.clicked() {
        act(app, "home.mergeCenter", json!({}));
    }
    menu(&mm, false, |ui| {
        menu_items(
            app,
            ui,
            &[
                ("Merge & Center", "home.mergeCenter", json!({})),
                ("Merge Across", "home.mergeAcross", json!({})),
                ("Merge Cells", "home.mergeCells", json!({})),
                ("Unmerge Cells", "home.unmergeCells", json!({})),
            ],
        );
    });
    let more = btn(ui, Icon::Orientation, "Indent and Orientation", None);
    let forced = invoke(app, "home.orientation");
    menu(&more, forced, |ui| {
        menu_items(
            app,
            ui,
            &[
                ("Decrease Indent", "home.decreaseIndent", json!({})),
                ("Increase Indent", "home.increaseIndent", json!({})),
                ("-", "", json!(null)),
                ("Angle Counterclockwise", "home.orientation", json!({"angle": "counterclockwise"})),
                ("Angle Clockwise", "home.orientation", json!({"angle": "clockwise"})),
                ("Vertical Text", "home.orientation", json!({"angle": "vertical"})),
                ("Rotate Text Up", "home.orientation", json!({"angle": "up"})),
                ("Rotate Text Down", "home.orientation", json!({"angle": "down"})),
                ("Horizontal", "home.orientation", json!({"angle": 0})),
                ("-", "", json!(null)),
                ("Format Cell Alignment…", "dialog:formatCells", json!({"tab": "Alignment"})),
            ],
        );
    });
}

fn number(app: &mut SheetApp, ui: &mut Ui, st: &gridcraft_engine::model::Style) {
    let lang = app.ui.language;
    let code = st.num_fmt.as_str().to_string();
    let current = format!("{:?}", gridcraft_engine::display::number_format(&code).kind());
    let f = field(ui, lang.tr(&current), None, 118.0, "Number Format");
    control_keytip(app, ui, &f, "home.numberFormat");
    let forced = invoke(app, "home.numberFormat");
    let sample = app.session.active().and_then(|d| d.wb.active().map(|sh| sh.value(d.selection.active))).unwrap_or_default();
    let names = ["General", "Number", "Currency", "Accounting", "Short Date", "Long Date", "Time", "Percentage", "Fraction", "Scientific", "Text"];
    let items: Vec<(&str, String)> = names
        .iter()
        .map(|n| {
            let code = gridcraft_engine::cmd::format::format_code_for(n);
            let preview = app.session.active().map(|d| gridcraft_engine::display::format(&sample, code, &d.wb).text).unwrap_or_default();
            (*n, format!("{:<12}   {preview}", lang.tr(n)))
        })
        .chain(std::iter::once(("__more", format!("{:>12}", lang.tr("More Number Formats…")))))
        .collect();
    if let ComboResult::Picked(value) = editable_combo(ui, &f, "number", &current, &items, forced) {
        match value.as_str() {
            "__more" => app.open_dialog("formatCells", json!({"tab": "Number"})),
            n => act(app, "home.numberFormat", json!({"format": n})),
        }
    }
    ui.add_space(2.0);
    let (c, cm) = split(ui, Icon::Currency, None, "Accounting Number Format", "Currencies");
    control_keytip(app, ui, &cm, "home.accounting");
    if c.clicked() {
        act(app, "home.accounting", json!({}));
    }
    menu(&cm, false, |ui| {
        let mut items: Vec<_> = ACCOUNTING_SYMBOLS.iter().map(|(label, code)| (*label, "home.numberFormat", json!({"code": code}))).collect();
        items.push(("-", "", json!(null)));
        items.push(("More Accounting Formats…", "dialog:formatCells", json!({"tab": "Number"})));
        menu_items(app, ui, &items);
    });
    for (icon, name, id) in [
        (Icon::Percent, "Percent Style", "home.percent"),
        (Icon::Comma, "Comma Style", "home.comma"),
        (Icon::DecInc, "Increase Decimal", "home.increaseDecimal"),
        (Icon::DecDec, "Decrease Decimal", "home.decreaseDecimal"),
    ] {
        let r = btn(ui, icon, name, None);
        control_keytip(app, ui, &r, id);
        if r.clicked() {
            act(app, id, json!({}));
        }
    }
}
