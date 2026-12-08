use egui::{RichText, vec2};

use super::show::ok_cancel;
use super::{Dialog, SheetApp, json, theme};
use crate::sedge::kit::{section, segmented};
use crate::theme::Tokens;

/// The six pages, as `d.tab` names them (English: what `open_dialog` and tests pass) and as the
/// pill shows them. The Fill page is keyed by context: the Alignment page's "Fill" is a different
/// word in some languages.
const TABS: [(&str, &str); 6] = [
    ("Number", "Number"),
    ("Alignment", "Alignment"),
    ("Font", "Font"),
    ("Border", "Border"),
    ("Fill", "Format Cells|Fill"),
    ("Protection", "Protection"),
];

/// Height kept for a page, so switching pages doesn't make the window jump.
const PAGE_H: f32 = 360.0;

/// Draws the Format Cells editor: a pill of six pages (number, alignment, font, border, fill,
/// protection), each laid out in Sedge sections with a live preview, then OK and Cancel.
pub(super) fn format_cells(app: &mut SheetApp, ui: &mut egui::Ui, d: &mut Dialog, confirm: &mut bool) {
    let lang = app.ui.language;
    let current = TABS.iter().position(|(tab, _)| *tab == d.tab).or(Some(0));
    let keys: Vec<&str> = TABS.iter().map(|(_, key)| *key).collect();
    if let Some(i) = segmented(ui, &keys, current) {
        d.tab = TABS[i].0.to_string();
    }
    ui.add_space(4.0);
    let mut st: plot_engine::model::Style = d.values.get("style").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
    let sample = app.session.active().and_then(|doc| doc.wb.active().map(|s| s.value(doc.selection.active))).unwrap_or_default();
    let theme_colors = app.session.active().map(|doc| doc.wb.theme.colors).unwrap_or_default();
    let wb_theme = app.session.active().map(|doc| doc.wb.theme.clone()).unwrap_or_default();
    ui.allocate_ui_with_layout(vec2(ui.available_width(), PAGE_H), egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_min_height(PAGE_H);
        match d.tab.as_str() {
            "Alignment" => alignment(ui, lang, &mut st),
            "Font" => font(ui, lang, &mut st, &theme_colors, &wb_theme),
            "Border" => border(ui, lang, &mut st, &wb_theme),
            "Fill" => fill(ui, lang, &mut st, &theme_colors, &wb_theme),
            "Protection" => protection(ui, lang, &mut st),
            _ => number(app, ui, lang, &mut st, &sample),
        }
    });
    if let Ok(v) = serde_json::to_value(&st) {
        d.values.insert("style".into(), v);
    }
    let mut open = true;
    ok_cancel(ui, confirm, &mut open);
    if *confirm && let Some(style) = d.values.get("style").cloned() {
        app.run_or_alert("home.formatCells", json!({"style": style}));
    }
    if !open {
        app.dialog = None;
        *confirm = true; // closes
    }
}

/// A rounded card in the field colour, for previews.
fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let t = Tokens::get(ui.ctx());
    egui::Frame::new()
        .fill(t.input_bg)
        .stroke(egui::Stroke::new(1.0, t.ribbon_border))
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// A muted field label in a two-column grid.
fn field_label(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    ui.label(RichText::new(text).font(theme::ui_font(12.5)).color(t.text_dim))
}

fn number(app: &SheetApp, ui: &mut egui::Ui, lang: crate::i18n::Language, st: &mut plot_engine::model::Style, sample: &plot_engine::core::Value) {
    let t = Tokens::get(ui.ctx());
    let mut code = st.num_fmt.as_str().to_string();
    ui.columns(2, |cols| {
        section(&mut cols[0], "Category:");
        egui::ScrollArea::vertical().id_salt("format_cells.categories").max_height(PAGE_H - 30.0).show(&mut cols[0], |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for name in
                ["General", "Number", "Currency", "Accounting", "Short Date", "Long Date", "Time", "Percentage", "Fraction", "Scientific", "Text"]
            {
                let c = plot_engine::cmd::format::format_code_for(name).to_string();
                let on = code == c;
                let label = lang.tr(name);
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), egui::Sense::click());
                if on {
                    ui.painter().rect_filled(rect, 7.0, t.accent);
                } else if resp.hovered() {
                    ui.painter().rect_filled(rect, 7.0, t.hover);
                }
                let (ink, font) = if on { (t.on_accent, theme::ui_bold(13.0)) } else { (t.text, theme::ui_font(13.0)) };
                ui.painter().text(rect.left_center() + vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, label, font, ink);
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, label));
                if resp.clicked() {
                    code = c;
                }
            }
        });
        let ui = &mut cols[1];
        section(ui, "Sample");
        // An empty cell shows how a sample number would look.
        let shown = if sample.is_empty() { plot_engine::core::Value::Number(1234.5678) } else { sample.clone() };
        let preview = app.session.active().map(|doc| plot_engine::display::format(&shown, &code, &doc.wb).text).unwrap_or_default();
        card(ui, |ui| {
            ui.label(RichText::new(if preview.is_empty() { " ".to_string() } else { preview }).font(theme::ui_font(20.0)).color(t.text));
        });
        section(ui, "Type (custom format code):");
        let field = egui::TextEdit::singleline(&mut code)
            .font(egui::FontId::new(13.0, egui::FontFamily::Name(theme::MONO.into())))
            .desired_width(f32::INFINITY);
        let r = ui.add(field);
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, lang.tr("Type (custom format code):")));
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for c in [
                "0",
                "0.00",
                "#,##0",
                "#,##0.00",
                "#,##0;[Red]-#,##0",
                "0%",
                "0.00%",
                "0.00E+00",
                "# ?/?",
                "m/d/yyyy",
                "d-mmm-yy",
                "mmmm d, yyyy",
                "h:mm AM/PM",
                "h:mm:ss",
                "[h]:mm:ss",
                "@",
            ] {
                let chip = egui::Button::new(RichText::new(c).font(egui::FontId::new(11.5, egui::FontFamily::Name(theme::MONO.into()))))
                    .corner_radius(8.0)
                    .selected(code == c);
                if ui.add(chip).clicked() {
                    code = c.to_string();
                }
            }
        });
    });
    st.num_fmt = plot_engine::model::NumFmt::new(&code);
}

fn alignment(ui: &mut egui::Ui, lang: crate::i18n::Language, st: &mut plot_engine::model::Style) {
    use plot_engine::model::{HAlign, ReadingOrder, VAlign};
    section(ui, "Horizontal");
    let horizontal = [
        (HAlign::General, "General"),
        (HAlign::Left, "Left"),
        (HAlign::Center, "Center"),
        (HAlign::Right, "Right"),
        (HAlign::Fill, "Fill"),
        (HAlign::Justify, "Justify"),
        (HAlign::CenterAcross, "Center Across Selection"),
        (HAlign::Distributed, "Distributed"),
    ];
    let shown = horizontal.iter().find(|(h, _)| *h == st.align.h).map_or("", |(_, n)| lang.tr(n));
    craft_ui::ComboBox::from_id_salt("format_cells.horizontal")
        .selected_text(shown)
        .width(260.0)
        .show_ui(ui, |ui| {
            for (h, n) in horizontal {
                ui.selectable_value(&mut st.align.h, h, lang.tr(n));
            }
        })
        .response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, lang.tr("Horizontal")));
    section(ui, "Vertical");
    let vertical = [VAlign::Top, VAlign::Center, VAlign::Bottom, VAlign::Justify, VAlign::Distributed];
    if let Some(i) = segmented(ui, &["Top", "Center", "Bottom", "Justify", "Distributed"], vertical.iter().position(|v| *v == st.align.v)) {
        st.align.v = vertical[i];
    }
    section(ui, "Reading direction");
    let orders = [ReadingOrder::Context, ReadingOrder::LeftToRight, ReadingOrder::RightToLeft];
    let current = st.align.reading_order.unwrap_or_default();
    if let Some(i) = segmented(ui, &["Context", "Left to right", "Right to left"], orders.iter().position(|o| *o == current)) {
        st.align.reading_order = Some(orders[i]);
    }
    section(ui, "Text control");
    let mut indent = st.align.indent as f32;
    ui.add(egui::Slider::new(&mut indent, 0.0..=15.0).text(lang.tr("Indent")));
    st.align.indent = indent as u8;
    let mut rot = if st.align.rotation == 255 { 0.0 } else { st.align.rotation as f32 };
    ui.add(egui::Slider::new(&mut rot, -90.0..=90.0).text(lang.tr("Orientation (degrees)")));
    st.align.rotation = rot as i16;
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.checkbox(&mut st.align.wrap, lang.tr("Wrap text"));
        ui.add_space(16.0);
        ui.checkbox(&mut st.align.shrink, lang.tr("Shrink to fit"));
    });
}

/// A colour from a palette pick: "none" is automatic.
fn picked(c: &str) -> plot_engine::model::Color {
    if c == "none" { plot_engine::model::Color::Auto } else { plot_engine::model::Color::from_hex(c).unwrap_or_default() }
}

fn font(
    ui: &mut egui::Ui,
    lang: crate::i18n::Language,
    st: &mut plot_engine::model::Style,
    colors: &[u32; 12],
    wb_theme: &plot_engine::model::Theme,
) {
    use plot_engine::model::{Underline, VertAlign};
    let t = Tokens::get(ui.ctx());
    ui.columns(2, |cols| {
        let ui = &mut cols[0];
        section(ui, "Font");
        craft_ui::ComboBox::from_id_salt("format_cells.font")
            .selected_text(st.font.name.clone())
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for f in crate::fonts::families() {
                    ui.selectable_value(&mut st.font.name, f.clone(), f.clone());
                }
            })
            .response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, lang.tr("Font")));
        section(ui, "Size");
        ui.add(egui::Slider::new(&mut st.font.size, 6.0..=72.0).text(lang.tr("Size")));
        section(ui, "Style");
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut st.font.bold, lang.tr("Bold"));
            ui.checkbox(&mut st.font.italic, lang.tr("Italic"));
            ui.checkbox(&mut st.font.strike, lang.tr("Strikethrough"));
        });
        section(ui, "Underline");
        let underlines = [
            (Underline::None, "None"),
            (Underline::Single, "Single"),
            (Underline::Double, "Double"),
            (Underline::SingleAccounting, "Single Accounting"),
            (Underline::DoubleAccounting, "Double Accounting"),
        ];
        let shown = underlines.iter().find(|(u, _)| *u == st.font.underline).map_or("", |(_, n)| lang.tr(n));
        craft_ui::ComboBox::from_id_salt("format_cells.underline")
            .selected_text(shown)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for (u, n) in underlines {
                    ui.selectable_value(&mut st.font.underline, u, lang.tr(n));
                }
            })
            .response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, lang.tr("Underline")));
        section(ui, "Position");
        let positions = [VertAlign::Baseline, VertAlign::Superscript, VertAlign::Subscript];
        if let Some(i) = segmented(ui, &["Normal", "Superscript", "Subscript"], positions.iter().position(|p| *p == st.font.vert)) {
            st.font.vert = positions[i];
        }
        let ui = &mut cols[1];
        section(ui, "Color:");
        if let Some(c) = crate::widgets::color_palette(ui, colors, lang.tr("Automatic")) {
            st.font.color = picked(&c);
        }
        section(ui, "Preview");
        let ink = st.font.color.resolve(wb_theme).map_or(t.text, theme::color32);
        let mut text = RichText::new("AaBbCc 123").size(st.font.size.clamp(8.0, 30.0) * 1.2).color(ink);
        if st.font.bold {
            text = text.strong();
        }
        if st.font.italic {
            text = text.italics();
        }
        if st.font.strike {
            text = text.strikethrough();
        }
        if st.font.underline != Underline::None {
            text = text.underline();
        }
        card(ui, |ui| {
            ui.set_min_height(64.0);
            ui.label(text);
        });
    });
}

fn border(ui: &mut egui::Ui, lang: crate::i18n::Language, st: &mut plot_engine::model::Style, wb_theme: &plot_engine::model::Theme) {
    use plot_engine::model::{BorderLine, BorderStyle};
    let line = BorderLine { style: BorderStyle::Thin, color: plot_engine::model::Color::Auto };
    section(ui, "Presets");
    ui.horizontal(|ui| {
        if ui.add(egui::Button::new(lang.tr("None")).corner_radius(8.0)).clicked() {
            st.borders = Default::default();
        }
        if ui.add(egui::Button::new(lang.tr("Outline")).corner_radius(8.0)).clicked() {
            st.borders.top = line;
            st.borders.bottom = line;
            st.borders.left = line;
            st.borders.right = line;
        }
    });
    section(ui, "Edges");
    let font = egui::TextStyle::Body.resolve(ui.style());
    let edges =
        [("Top", "Top"), ("Bottom", "Bottom"), ("Left", "Left"), ("Right", "Right"), ("Diagonal ↘", "Diagonal ↘"), ("Diagonal ↗", "Diagonal ↗")];
    let label_w = edges
        .iter()
        .map(|(n, _)| ui.painter().layout_no_wrap(lang.tr(n).to_string(), font.clone(), egui::Color32::PLACEHOLDER).size().x)
        .fold(60.0, f32::max)
        + 8.0;
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            for (n, slot) in [
                ("Top", &mut st.borders.top),
                ("Bottom", &mut st.borders.bottom),
                ("Left", &mut st.borders.left),
                ("Right", &mut st.borders.right),
                ("Diagonal ↘", &mut st.borders.diag_down),
                ("Diagonal ↗", &mut st.borders.diag_up),
            ] {
                let n = lang.tr(n);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    ui.allocate_ui_with_layout(vec2(label_w, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.set_min_width(label_w);
                        field_label(ui, n);
                    });
                    for (s, label) in [
                        (BorderStyle::None, "none"),
                        (BorderStyle::Thin, "thin"),
                        (BorderStyle::Medium, "medium"),
                        (BorderStyle::Thick, "thick"),
                        (BorderStyle::Dashed, "dashed"),
                        (BorderStyle::Dotted, "dotted"),
                        (BorderStyle::Double, "double"),
                    ] {
                        let label = lang.tr(label);
                        let selected = slot.style == s;
                        let response =
                            ui.add(egui::Button::new(RichText::new(label).font(theme::ui_font(12.0))).corner_radius(7.0).selected(selected));
                        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, format!("{n} {label}")));
                        if response.clicked() {
                            slot.style = s;
                        }
                    }
                });
            }
        });
        ui.add_space(12.0);
        ui.vertical(|ui| {
            crate::border_preview::sample(ui, &st.borders, wb_theme);
        });
    });
}

fn fill(
    ui: &mut egui::Ui,
    lang: crate::i18n::Language,
    st: &mut plot_engine::model::Style,
    colors: &[u32; 12],
    wb_theme: &plot_engine::model::Theme,
) {
    let t = Tokens::get(ui.ctx());
    ui.columns(2, |cols| {
        section(&mut cols[0], "Background Color:");
        if let Some(c) = crate::widgets::color_palette(&mut cols[0], colors, lang.tr("No Color")) {
            st.fill = if c == "none" { Default::default() } else { plot_engine::model::Fill::solid(picked(&c)) };
        }
        let ui = &mut cols[1];
        section(ui, "Preview");
        let swatch = if st.fill.pattern == plot_engine::model::PatternType::None { None } else { st.fill.fg.resolve(wb_theme).map(theme::color32) };
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 96.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 10.0, swatch.unwrap_or(t.grid_bg));
        ui.painter().rect_stroke(rect, 10.0, egui::Stroke::new(1.0, t.ribbon_border), egui::StrokeKind::Inside);
        if swatch.is_none() {
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, lang.tr("No Color"), theme::ui_font(12.5), t.text_dim);
        }
    });
}

fn protection(ui: &mut egui::Ui, lang: crate::i18n::Language, st: &mut plot_engine::model::Style) {
    let t = Tokens::get(ui.ctx());
    section(ui, "Protection");
    ui.checkbox(&mut st.protection.locked, lang.tr("Locked"));
    ui.checkbox(&mut st.protection.hidden, lang.tr("Hidden"));
    ui.add_space(10.0);
    card(ui, |ui| {
        ui.add(
            egui::Label::new(
                RichText::new(lang.tr("Locking cells or hiding formulas has no effect until you protect the worksheet (Review › Protect Sheet)."))
                    .font(theme::ui_font(12.5))
                    .color(t.text_dim),
            )
            .wrap(),
        );
    });
}
