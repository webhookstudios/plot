//! File tab Backstage view (#174): a full-window page that replaces the ribbon, formula bar, grid
//! and sheet tabs until Esc or the back arrow returns to the sheet.
//!
//! A navigation column on the left picks a page (Home, New, Open, Info, Save As, Print, Export,
//! Options, Account); Save and Close act at once. Every action runs an existing command through
//! [`SheetApp::run`] or an existing dialog through [`SheetApp::open_dialog`]; the state here is
//! UI-only and never saved. Recent workbooks are listed by path, with when each was last changed:
//! that is asked of the file system on a thread of its own, never while drawing, and only the
//! files' metadata is read. No workbook is opened until the user picks one.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use egui::{Align2, Color32, Key, Modifiers, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::{Value as Json, json};

use crate::SheetApp;
use crate::i18n::{self, Language};
use crate::icons::{self, Icon};
use crate::theme::{self, Tokens};

mod options;
mod print;

use options::{options, platform};
use print::print;

/// Width of the side bar.
const NAV_W: f32 = 236.0;
/// Space between the side bar's edge and its rows.
const NAV_PAD: f32 = 12.0;
/// Width of the content column (pages are left-aligned like a document, not stretched).
const CONTENT_W: f32 = 1120.0;
/// Gap between cards in a row.
const CARD_GAP: f32 = 20.0;

/// A Backstage page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    New,
    Open,
    Info,
    SaveAs,
    Print,
    Export,
    Options,
    Account,
}

impl Page {
    pub const ALL: [Page; 9] = [Page::Home, Page::New, Page::Open, Page::Info, Page::SaveAs, Page::Print, Page::Export, Page::Options, Page::Account];

    /// The id `ui.backstage` and `ui.dialog {"name": "backstage", "page": …}` take.
    pub fn id(self) -> &'static str {
        match self {
            Page::Home => "home",
            Page::New => "new",
            Page::Open => "open",
            Page::Info => "info",
            Page::SaveAs => "saveAs",
            Page::Print => "print",
            Page::Export => "export",
            Page::Options => "options",
            Page::Account => "account",
        }
    }

    pub fn parse(id: &str) -> Option<Page> {
        let id = id.trim();
        Page::ALL.into_iter().find(|p| p.id().eq_ignore_ascii_case(id))
    }

    /// English label (navigation entry and page heading); translated when drawn.
    pub fn label(self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::New => "New",
            Page::Open => "Open",
            Page::Info => "Info",
            Page::SaveAs => "Save As",
            Page::Print => "Print",
            Page::Export => "Export",
            Page::Options => "Options",
            Page::Account => "Account",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Page::Home => Icon::Home,
            Page::New => Icon::NewFile,
            Page::Open => Icon::OpenFolder,
            Page::Info => Icon::Info,
            Page::SaveAs => Icon::Save,
            Page::Print => Icon::Print,
            Page::Export => Icon::Share,
            Page::Options => Icon::Settings,
            Page::Account => Icon::Info,
        }
    }
}

/// Document properties shown on the Info page: (`file.properties` key, label).
const PROPERTIES: [(&str, &str); 6] = [
    ("title", "Title"),
    ("subject", "Subject"),
    ("author", "Author"),
    ("company", "Company"),
    ("keywords", "Keywords"),
    ("description", "Description"),
];

/// The open Backstage view.
#[derive(Clone, Debug)]
pub struct Backstage {
    pub page: Page,
    /// Info: property drafts while a field is being edited (committed when it loses focus).
    props: [String; 6],
    /// Focus at the end of the previous frame, before egui clears it on Esc.
    text_edit_focused: bool,
    /// Print: the whole workbook rather than the active sheet.
    pub print_all: bool,
    /// Print: fit each sheet on one page.
    pub fit_to_page: bool,
    /// Print: the previewed page (0-based).
    preview_page: usize,
    /// Print: the preview for (document, revision, whole workbook, fit to page).
    preview: Option<((u64, u64, bool, bool), Json)>,
    /// Save As: the chosen file type (an extension from [`SAVE_TYPES`]).
    pub save_format: &'static str,
    /// Home and Open: when the recent workbooks were last changed.
    recent: RecentFiles,
}

/// Save As file types: (extension, label). The first is the workbook itself; the others are
/// exports that leave the workbook's own file and unsaved state alone.
pub const SAVE_TYPES: [(&str, &str); 4] =
    [("xlsx", "Workbook (*.xlsx)"), ("csv", "CSV UTF-8 (Comma delimited) (*.csv)"), ("html", "Web Page (*.html)"), ("pdf", "PDF (*.pdf)")];

impl Backstage {
    pub fn new(page: Page) -> Backstage {
        Backstage {
            page,
            props: Default::default(),
            text_edit_focused: false,
            print_all: false,
            fit_to_page: false,
            preview_page: 0,
            preview: None,
            save_format: "xlsx",
            recent: RecentFiles::default(),
        }
    }
}

/// What a click asked for, applied after drawing.
#[derive(Default)]
struct Outcome {
    close: bool,
    page: Option<Page>,
}

/// Draws the Backstage view in place of the ribbon, formula bar, grid and sheet tabs.
pub fn show(app: &mut SheetApp, ui: &mut Ui) {
    let Some(mut bs) = app.backstage.take() else { return };
    let ctx = ui.ctx().clone();
    // Esc inside a text field leaves the field; it closes the view only from outside one.
    let typing = bs.text_edit_focused;
    let t = Tokens::get(&ctx);
    let lang = app.ui.language;
    let mut out = Outcome::default();
    // The side bar sits a step off the page, as in the other Sedge apps (Fireside, Fleece).
    let nav_bg = t.window;
    let page_bg = t.ribbon;
    egui::Panel::left("backstage_nav")
        .exact_size(NAV_W)
        .resizable(false)
        .frame(egui::Frame::NONE.fill(nav_bg).inner_margin(egui::Margin { left: 0, right: 0, top: 10, bottom: 10 }))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let edge = ui.max_rect();
            ui.painter().line_segment([edge.right_top() - vec2(0.0, 10.0), edge.right_bottom() + vec2(0.0, 10.0)], Stroke::new(1.0, t.separator));
            if nav_item(ui, Icon::Back, lang.tr("Back"), false, &t).clicked() {
                out.close = true;
            }
            brand(ui, &t);
            if new_button(ui, lang.tr("New workbook"), &t).clicked() {
                app.run_or_alert("file.new", json!({}));
                out.close = true;
            }
            ui.add_space(14.0);
            for page in [Page::Home, Page::New, Page::Open] {
                if nav_item(ui, page.icon(), lang.tr(page.label()), bs.page == page, &t).clicked() {
                    out.page = Some(page);
                }
            }
            nav_section(ui, lang.tr("This workbook"), &t);
            if nav_item(ui, Page::Info.icon(), lang.tr("Info"), bs.page == Page::Info, &t).clicked() {
                out.page = Some(Page::Info);
            }
            if nav_item(ui, Icon::Save, lang.tr("Save"), false, &t).clicked() {
                save(app, &mut out);
            }
            for page in [Page::SaveAs, Page::Print, Page::Export] {
                if nav_item(ui, page.icon(), lang.tr(page.label()), bs.page == page, &t).clicked() {
                    out.page = Some(page);
                }
            }
            if nav_item(ui, Icon::Close, lang.tr("Close"), false, &t).clicked() {
                // A cell still being edited is part of the workbook; Close keeps the unsaved prompt.
                if app.commit_edit(0, 0, false, false) {
                    app.run_or_alert("file.close", json!({}));
                    out.close = true;
                }
            }
            // Bottom up: Account sits just above Options.
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                for page in [Page::Options, Page::Account] {
                    if nav_item(ui, page.icon(), lang.tr(page.label()), bs.page == page, &t).clicked() {
                        out.page = Some(page);
                    }
                }
            });
        });
    egui::CentralPanel::default().frame(egui::Frame::NONE.fill(page_bg)).show(ui, |ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::NONE.inner_margin(egui::Margin { left: 48, right: 40, top: 34, bottom: 40 }).show(ui, |ui| {
                ui.set_max_width(ui.available_width().min(CONTENT_W));
                // Home opens with the start screen's own heading instead of the page name.
                if bs.page != Page::Home {
                    ui.label(RichText::new(lang.tr(page_title(bs.page))).font(theme::display(30.0)).color(t.text));
                    ui.add_space(18.0);
                }
                match bs.page {
                    Page::Home => home(app, ui, &mut bs, &mut out),
                    Page::New => new_page(app, ui, &mut out),
                    Page::Open => open_page(app, ui, &mut bs, &mut out),
                    Page::Info => info(app, ui, &mut bs),
                    Page::SaveAs => save_as(app, ui, &mut bs, &mut out),
                    Page::Print => print(app, ui, &mut bs, &mut out),
                    Page::Export => export(app, ui, &mut out),
                    Page::Options => options(app, ui),
                    Page::Account => account(app, ui),
                }
            });
        });
    });
    bs.text_edit_focused = ctx.text_edit_focused();
    if !typing
        && app.dialog.is_none()
        && app.message.is_none()
        && !egui::Popup::is_any_open(&ctx)
        && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
    {
        out.close = true;
    }
    if let Some(page) = out.page {
        bs.page = page;
    }
    // A command run from a page may itself have opened (or replaced) the view; keep that.
    if out.close {
        app.backstage = None;
    } else if app.backstage.is_none() {
        app.backstage = Some(bs);
    }
}

/// Save: saves a workbook that has a file and returns to the sheet; a new workbook goes to the
/// Save As page first, like Excel's.
fn save(app: &mut SheetApp, out: &mut Outcome) {
    if !app.commit_edit(0, 0, false, false) {
        return;
    }
    if app.session.active().is_some_and(|d| d.path.is_some()) {
        app.run_or_alert("file.save", json!({}));
        out.close = true;
    } else {
        out.page = Some(Page::SaveAs);
    }
}

// ---------------------------------------------------------------- navigation

/// Allocates and paints one side-bar row: a rounded pill, tinted with the accent for the current
/// page. Returns the row's click response.
fn nav_item(ui: &mut Ui, icon: Icon, label: &str, selected: bool, t: &Tokens) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(NAV_W, 38.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, label));
    let p = ui.painter();
    let row = rect.shrink2(vec2(NAV_PAD, 2.0));
    if selected {
        p.rect_filled(row, 10.0, accent_tint(t));
    } else if resp.hovered() {
        p.rect_filled(row, 10.0, t.hover);
    }
    if resp.has_focus() {
        p.rect_stroke(row, 10.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
    icons::paint(
        p,
        Rect::from_center_size(pos2(row.left() + 20.0, row.center().y), vec2(17.0, 17.0)),
        icon,
        if selected { t.accent } else { t.text },
    );
    let font = if selected { theme::ui_bold(13.5) } else { theme::ui_font(13.5) };
    p.text(pos2(row.left() + 42.0, row.center().y), Align2::LEFT_CENTER, label, font, t.text);
    resp
}

/// The accent at a low strength over the side bar: the current page's pill and quiet highlights.
fn accent_tint(t: &Tokens) -> Color32 {
    let a = t.accent;
    let k = if t.dark { 0.24 } else { 0.14 };
    let base = t.window;
    let mix = |c: u8, b: u8| (f32::from(b) + (f32::from(c) - f32::from(b)) * k).round() as u8;
    Color32::from_rgb(mix(a.r(), base.r()), mix(a.g(), base.g()), mix(a.b(), base.b()))
}

/// The app's mark and name at the top of the side bar.
fn brand(ui: &mut Ui, t: &Tokens) {
    let (r, _) = ui.allocate_exact_size(vec2(NAV_W, 56.0), Sense::hover());
    let logo = Rect::from_center_size(pos2(r.left() + NAV_PAD + 18.0, r.center().y), vec2(30.0, 30.0));
    if let Some(tex) = app_mark(ui.ctx()) {
        ui.painter().image(tex.id(), logo, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
    ui.painter().text(pos2(logo.right() + 10.0, r.center().y + 1.0), Align2::LEFT_CENTER, "Plot", theme::display(22.0), t.text);
}

/// Plot's app icon as a texture, decoded once.
fn app_mark(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let id = egui::Id::unique("plot.backstage.mark");
    if let Some(tex) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(tex);
    }
    let png = include_bytes!("../../../assets/app-icon/hicolor/128x128/apps/io.github.webhookstudios.Plot.png");
    let rgba = image::load_from_memory(png).ok()?.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let tex = ctx.load_texture("plot.backstage.mark", egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()), egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    Some(tex)
}

/// The side bar's New workbook button: the accent, full width.
fn new_button(ui: &mut Ui, label: &str, t: &Tokens) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(NAV_W, 42.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let b = rect.shrink2(vec2(NAV_PAD, 1.0));
    let fill = if resp.is_pointer_button_down_on() {
        t.accent_dark
    } else if resp.hovered() {
        t.accent.gamma_multiply(0.92)
    } else {
        t.accent
    };
    let p = ui.painter();
    p.rect_filled(b, 10.0, fill);
    if resp.has_focus() {
        p.rect_stroke(b.expand(2.0), 12.0, Stroke::new(1.5, t.accent), StrokeKind::Outside);
    }
    icons::paint(p, Rect::from_center_size(pos2(b.left() + 20.0, b.center().y), vec2(15.0, 15.0)), Icon::Plus, t.on_accent);
    p.text(pos2(b.left() + 38.0, b.center().y), Align2::LEFT_CENTER, label, theme::ui_bold(13.5), t.on_accent);
    resp
}

/// A small dim caption over a group of side-bar rows.
fn nav_section(ui: &mut Ui, text: &str, t: &Tokens) {
    let (rect, _) = ui.allocate_exact_size(vec2(NAV_W, 34.0), Sense::hover());
    ui.painter().text(pos2(rect.left() + NAV_PAD + 10.0, rect.bottom() - 8.0), Align2::LEFT_BOTTOM, text, theme::ui_bold(11.5), t.text_dim);
}

/// A page's heading: the side bar's short names read as titles here (English; translated when drawn).
fn page_title(page: Page) -> &'static str {
    match page {
        Page::New => "Start something new",
        Page::Open => "Open a workbook",
        p => p.label(),
    }
}

// ---------------------------------------------------------------- shared pieces

fn section(ui: &mut Ui, lang: Language, title: &str) {
    let t = Tokens::get(ui.ctx());
    ui.add_space(6.0);
    ui.label(RichText::new(lang.tr(title)).font(theme::display(19.0)).color(t.text));
    ui.add_space(12.0);
}

fn dim(ui: &mut Ui, text: &str) {
    let t = Tokens::get(ui.ctx());
    ui.label(RichText::new(text).font(theme::ui_font(12.5)).color(t.text_dim));
}

/// How many cards fit across `width` and how wide each is (at least `min_w`, at most `max_w`).
fn card_fit(width: f32, min_w: f32, max_w: f32) -> (usize, f32) {
    // A little slack: egui rounds each card to whole pixels, and a row that is exactly full wraps.
    let width = width - 4.0;
    let cols = (((width + CARD_GAP) / (min_w + CARD_GAP)).floor() as usize).max(1);
    (cols, ((width - CARD_GAP * (cols as f32 - 1.0)) / cols as f32).min(max_w).max(1.0))
}

/// A new-workbook card: a small sheet drawn in code, rounded, over its name and `caption`.
fn tile(ui: &mut Ui, label: &str, caption: &str, sample: Option<usize>, width: f32) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let thumb_h = (width * 0.62).round();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, thumb_h + 50.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let lit = resp.hovered() || resp.has_focus();
    let p = ui.painter();
    let thumb = Rect::from_min_size(rect.min, vec2(rect.width(), thumb_h));
    let shadow = egui::epaint::Shadow {
        offset: [0, if lit { 6 } else { 2 }],
        blur: if lit { 18 } else { 8 },
        spread: 0,
        color: if lit { t.shadow } else { t.shadow.gamma_multiply(0.6) },
    };
    p.add(shadow.as_shape(thumb, 10.0));
    p.rect_filled(thumb, 10.0, t.grid_bg);
    let inner = thumb.shrink2(vec2(14.0, 12.0));
    let (rows, cols) = (7, 4);
    let (rh, cw) = (inner.height() / rows as f32, inner.width() / cols as f32);
    if let Some(i) = sample {
        // A header band and a few "values" so each sample reads differently from a blank book.
        p.rect_filled(Rect::from_min_size(inner.min, vec2(inner.width(), rh)), 2.0, t.accent_soft);
        for r in 1..rows {
            let len = ((r * (i + 2) * 7 + i * 3) % 10) as f32 / 10.0;
            let bar = Rect::from_min_size(
                pos2(inner.left() + cw + 3.0, inner.top() + r as f32 * rh + 3.0),
                vec2((cw * 3.0 - 6.0) * (0.25 + 0.75 * len), rh - 6.0),
            );
            p.rect_filled(bar, 2.0, t.accent.gamma_multiply(0.75));
        }
    }
    for r in 0..=rows {
        let y = inner.top() + r as f32 * rh;
        p.line_segment([pos2(inner.left(), y), pos2(inner.right(), y)], Stroke::new(1.0, t.gridline));
    }
    for c in 0..=cols {
        let x = inner.left() + c as f32 * cw;
        p.line_segment([pos2(x, inner.top()), pos2(x, inner.bottom())], Stroke::new(1.0, t.gridline));
    }
    let ring = if lit { Stroke::new(2.0, t.accent) } else { Stroke::new(1.0, t.ribbon_border) };
    p.rect_stroke(thumb, 10.0, ring, StrokeKind::Outside);
    let galley = p.layout(label.to_string(), theme::ui_bold(13.0), t.text, rect.width());
    let name_h = galley.size().y.min(18.0);
    p.galley(pos2(rect.left() + 2.0, thumb.bottom() + 10.0), galley, t.text);
    if !caption.is_empty() {
        p.text(pos2(rect.left() + 2.0, thumb.bottom() + 14.0 + name_h), Align2::LEFT_TOP, caption, theme::ui_font(11.5), t.text_dim);
    }
    resp
}

/// Blank workbook and the built-in samples.
/// The personal templates folder: `templates` in the settings folder (desktop only).
fn templates_folder(app: &SheetApp) -> Option<std::path::PathBuf> {
    app.settings_dir.as_ref().map(|d| d.join("templates"))
}

/// Workbooks in the personal templates folder, by name.
fn personal_templates(app: &SheetApp) -> Vec<(String, std::path::PathBuf)> {
    const KINDS: [&str; 6] = ["xlsx", "xltx", "xlsm", "xltm", "ods", "csv"];
    let Some(dir) = templates_folder(app) else { return Vec::new() };
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut found: Vec<(String, std::path::PathBuf)> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()).is_some_and(|e| KINDS.contains(&e.to_ascii_lowercase().as_str())))
        .filter_map(|p| Some((p.file_stem()?.to_str()?.to_string(), p.clone())))
        .collect();
    found.sort_by_key(|(n, _)| n.to_lowercase());
    found
}

/// Add a template…: copies a workbook the user picks into the templates folder, numbering the
/// copy when one of that name is already there.
fn add_template(app: &mut SheetApp) {
    let lang = app.ui.language;
    let (Some(dir), Some(pick)) = (templates_folder(app), app.services.pick_open.as_ref()) else {
        app.toast = Some((lang.tr("Personal templates are available in the desktop app.").to_string(), crate::now_ms()));
        return;
    };
    let Some(src) = pick() else { return };
    let src = std::path::PathBuf::from(src);
    let stem = src.file_stem().and_then(|n| n.to_str()).unwrap_or("Template").to_string();
    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("xlsx").to_string();
    let message = std::fs::create_dir_all(&dir).and_then(|()| {
        let mut target = dir.join(format!("{stem}.{ext}"));
        let mut n = 2;
        while target.exists() {
            target = dir.join(format!("{stem} ({n}).{ext}"));
            n += 1;
        }
        std::fs::copy(&src, &target).map(|_| target)
    });
    let text = match message {
        Ok(t) => lang.tr_fill("Added {name} to your templates.", &[("name", t.file_stem().and_then(|n| n.to_str()).unwrap_or(&stem))]),
        Err(e) => lang.tr_fill("Couldn't add the template: {error}", &[("error", &e.to_string())]),
    };
    app.toast = Some((text, crate::now_ms()));
}

/// Your templates: the personal templates as tiles, then Add a template….
fn your_templates(app: &mut SheetApp, ui: &mut Ui, out: &mut Outcome) {
    let lang = app.ui.language;
    if templates_folder(app).is_none() {
        return;
    }
    ui.add_space(22.0);
    section(ui, lang, "Your templates");
    let mine = personal_templates(app);
    let (_, w) = card_fit(ui.available_width(), 160.0, 220.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(CARD_GAP, 18.0);
        for (name, path) in &mine {
            if tile(ui, name, lang.tr("Your template"), None, w).clicked() {
                app.run_or_alert("file.newFromTemplate", json!({"path": path.to_string_lossy()}));
                out.close = true;
            }
        }
    });
    if mine.is_empty() {
        dim(ui, lang.tr("Workbooks you add here open as new copies, ready to fill in."));
        ui.add_space(6.0);
    }
    ui.add_space(4.0);
    if pill(ui, Icon::Plus, lang.tr("Add a template…")).clicked() {
        add_template(app);
    }
}

fn new_tiles(app: &mut SheetApp, ui: &mut Ui, out: &mut Outcome, one_row: bool) {
    let lang = app.ui.language;
    let (cols, w) = card_fit(ui.available_width(), 160.0, 220.0);
    let samples = if one_row { cols.saturating_sub(1) } else { usize::MAX };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(CARD_GAP, 18.0);
        if tile(ui, lang.tr("Blank workbook"), lang.tr("Start from nothing"), None, w).clicked() {
            app.run_or_alert("file.new", json!({}));
            out.close = true;
        }
        for (i, (name, title)) in plot_engine::sample::SAMPLES.iter().enumerate().take(samples) {
            if tile(ui, title, lang.tr("Sample"), Some(i), w).clicked() {
                app.run_or_alert("file.new", json!({"sample": name}));
                out.close = true;
            }
        }
    });
}

/// File name and folder of a recent path, split as text.
fn split_path(path: &str) -> (String, String) {
    let p = std::path::Path::new(path);
    let name = p.file_name().and_then(std::ffi::OsStr::to_str).unwrap_or(path).to_string();
    let folder = p.parent().and_then(std::path::Path::to_str).unwrap_or("").to_string();
    (name, folder)
}

/// Width of the column that tells when a recent workbook was last changed.
const MODIFIED_W: f32 = 150.0;

/// Recent workbooks, newest first, each with when it was last changed. Opening one is the user's
/// explicit choice.
fn recent_list(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage, out: &mut Outcome, limit: usize) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    if app.ui.recent.is_empty() {
        empty_card(ui, lang.tr("No recent workbooks yet."), lang.tr("Workbooks you open show up here. Use Open to browse for one."));
        return;
    }
    egui::Frame::NONE.fill(t.window).corner_radius(14.0).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
        ui.set_width(ui.available_width().min(CONTENT_W) - 12.0);
        recent_rows(app, ui, bs, out, limit);
    });
}

/// The rows of [`recent_list`], inside its card.
fn recent_rows(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage, out: &mut Outcome, limit: usize) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    ui.spacing_mut().item_spacing.y = 2.0;
    let width = ui.available_width();
    // What the file system has said so far; the rest arrives in later frames (see `RecentFiles`).
    let known = bs.recent.known(ui.ctx(), &app.ui.recent);
    // The web build has no files to ask about, and a narrow window leaves the names their room.
    let modified_w = if cfg!(target_arch = "wasm32") || width < 420.0 { 0.0 } else { MODIFIED_W };
    if modified_w > 0.0 {
        let (head, _) = ui.allocate_exact_size(vec2(width, 20.0), Sense::hover());
        ui.painter().text(
            pos2(head.right() - modified_w, head.center().y),
            Align2::LEFT_CENTER,
            lang.tr("Modified"),
            theme::ui_font(11.5),
            t.text_dim,
        );
    }
    let now = crate::now_ms() / 1000.0;
    for path in app.ui.recent.iter().take(limit).cloned().collect::<Vec<_>>() {
        let (name, folder) = split_path(&path);
        let (rect, resp) = ui.allocate_exact_size(vec2(width, 52.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
        let p = ui.painter();
        if resp.hovered() || resp.has_focus() {
            p.rect_filled(rect, 10.0, t.hover);
        }
        let mark = Rect::from_center_size(pos2(rect.left() + 28.0, rect.center().y), vec2(34.0, 34.0));
        p.rect_filled(mark, 8.0, accent_tint(&t));
        icons::paint(p, mark.shrink(8.0), Icon::Book, t.accent);
        // A long name or folder stops short of the column instead of running under it.
        let room = if modified_w > 0.0 { rect.right() - modified_w - 14.0 } else { rect.right() };
        let text = p.with_clip_rect(Rect::from_min_max(rect.min, pos2(room, rect.bottom())).intersect(p.clip_rect()));
        text.text(pos2(rect.left() + 56.0, rect.center().y - 8.0), Align2::LEFT_CENTER, &name, theme::ui_bold(13.5), t.text);
        text.text(pos2(rect.left() + 56.0, rect.center().y + 10.0), Align2::LEFT_CENTER, &folder, theme::ui_font(11.5), t.text_dim);
        if modified_w > 0.0 {
            let (words, color) = match known.get(&path) {
                Some(Modified::At(seconds)) => (age(lang, now - seconds), t.text_dim),
                Some(Modified::Unknown) => (lang.tr("Not available").to_string(), t.text_disabled),
                None => (String::new(), t.text_dim),
            };
            p.text(pos2(rect.right() - modified_w, rect.center().y), Align2::LEFT_CENTER, words, theme::ui_font(12.0), color);
        }
        let resp = resp.on_hover_text(&path);
        if resp.clicked() {
            app.open_path(&path);
            if app.session.active().and_then(|d| d.path.as_deref()) == Some(path.as_str()) {
                out.close = true;
            }
        }
    }
}

/// What the file system said about a recent workbook.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Modified {
    /// When it was last changed, in seconds since 1970.
    At(f64),
    /// It can't be reached: moved, deleted, or on a drive that is away.
    Unknown,
}

/// One thread at a time asks about recent workbooks, so a drive that never answers holds up one
/// thread, not one for every time the view is opened.
static ASKING: AtomicBool = AtomicBool::new(false);

/// When the listed workbooks were last changed, as far as the file system has answered.
///
/// Asking can take long (a network drive that is asleep, a share that is away), so it is never
/// done while drawing: a thread asks, and the list shows each answer as it comes back. Only the
/// files' metadata is read. A view opened anew asks anew.
#[derive(Clone, Debug, Default)]
pub struct RecentFiles {
    /// The list the answers are for.
    asked: Vec<String>,
    found: Arc<Mutex<HashMap<String, Modified>>>,
}

impl RecentFiles {
    /// What is known this frame about the files in `recent`; starts asking when the list is new.
    fn known(&mut self, ctx: &egui::Context, recent: &[String]) -> HashMap<String, Modified> {
        if self.asked != recent && !ASKING.swap(true, Ordering::SeqCst) {
            self.asked = recent.to_vec();
            if !ask(ctx.clone(), recent.to_vec(), self.found.clone()) {
                ASKING.store(false, Ordering::SeqCst);
            }
        }
        self.found.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

/// Starts the thread that asks. Returns whether it started.
#[cfg(not(target_arch = "wasm32"))]
fn ask(ctx: egui::Context, paths: Vec<String>, found: Arc<Mutex<HashMap<String, Modified>>>) -> bool {
    /// Lets the next list ask, however the thread ends.
    struct Done;
    impl Drop for Done {
        fn drop(&mut self) {
            ASKING.store(false, Ordering::SeqCst);
        }
    }
    let asking = std::thread::Builder::new().name("plot-recent-files".into()).spawn(move || {
        let _done = Done;
        for path in paths {
            let changed = std::fs::metadata(&path).and_then(|m| m.modified()).ok().and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok());
            let answer = changed.map_or(Modified::Unknown, |since| Modified::At(since.as_secs_f64()));
            found.lock().unwrap_or_else(PoisonError::into_inner).insert(path, answer);
            ctx.request_repaint();
        }
    });
    asking.is_ok()
}

/// The web build has no file system to ask.
#[cfg(target_arch = "wasm32")]
fn ask(_ctx: egui::Context, _paths: Vec<String>, _found: Arc<Mutex<HashMap<String, Modified>>>) -> bool {
    false
}

/// How long ago, in words. The clock's time zone isn't known here, so the list tells ages rather
/// than dates, which could be a day out. From two days on the counts are never one, so each
/// language needs one form of "days", "weeks", "months" and "years".
fn age(lang: Language, seconds: f64) -> String {
    const DAY: f64 = 86_400.0;
    let s = if seconds.is_finite() { seconds.max(0.0) } else { 0.0 };
    let counted = |pattern: &str, n: f64| lang.tr(pattern).replace("{n}", &(n.floor() as u64).to_string());
    if s < 60.0 {
        lang.tr("Just now").to_string()
    } else if s < 3600.0 {
        counted("{n} min ago", s / 60.0)
    } else if s < DAY {
        counted("{n} h ago", s / 3600.0)
    } else if s < 2.0 * DAY {
        lang.tr("Yesterday").to_string()
    } else if s < 14.0 * DAY {
        counted("{n} days ago", s / DAY)
    } else if s < 61.0 * DAY {
        counted("{n} weeks ago", s / (7.0 * DAY))
    } else if s < 731.0 * DAY {
        counted("{n} months ago", s / (30.44 * DAY))
    } else {
        counted("{n} years ago", s / (365.25 * DAY))
    }
}

/// A large clickable row (icon, title, one-line description).
fn action_row(ui: &mut Ui, icon: Icon, title: &str, detail: &str) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let width = ui.available_width().min(CONTENT_W);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 56.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title));
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, 4.0, t.hover);
    }
    icons::paint(p, Rect::from_center_size(pos2(rect.left() + 24.0, rect.center().y), vec2(24.0, 24.0)), icon, t.text);
    p.text(pos2(rect.left() + 52.0, rect.center().y - 9.0), Align2::LEFT_CENTER, title, theme::ui_bold(13.5), t.text);
    p.text(pos2(rect.left() + 52.0, rect.center().y + 10.0), Align2::LEFT_CENTER, detail, theme::ui_font(12.0), t.text_dim);
    resp
}

/// A bordered square command button (Browse…, Print, Protect Workbook).
fn square_button(ui: &mut Ui, icon: Icon, label: &str) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(96.0, 88.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let p = ui.painter();
    p.rect_filled(rect, 6.0, if resp.hovered() { t.hover } else { t.ribbon });
    p.rect_stroke(rect, 6.0, Stroke::new(1.0, if resp.hovered() { t.accent } else { t.ribbon_border }), StrokeKind::Inside);
    icons::paint(p, Rect::from_center_size(pos2(rect.center().x, rect.top() + 32.0), vec2(30.0, 30.0)), icon, t.text);
    let galley = p.layout(label.to_string(), theme::ui_font(12.0), t.text, rect.width() - 8.0);
    p.galley(pos2(rect.center().x - galley.size().x / 2.0, rect.top() + 56.0), galley, t.text);
    resp
}

// ---------------------------------------------------------------- pages

fn home(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage, out: &mut Outcome) {
    let lang = app.ui.language;
    start_hero(app, ui, out);
    ui.add_space(34.0);
    section_with_link(ui, lang, "Start with a sheet", "All templates", out, Page::New);
    new_tiles(app, ui, out, true);
    ui.add_space(30.0);
    section(ui, lang, "Recent");
    recent_list(app, ui, bs, out, 8);
    if app.ui.recent.len() > 8 {
        ui.add_space(6.0);
        if ui.link(lang.tr("More workbooks")).clicked() {
            out.page = Some(Page::Open);
        }
    }
    your_templates(app, ui, out);
}

/// A section heading with a link to `page` on the right.
fn section_with_link(ui: &mut Ui, lang: Language, title: &str, link: &str, out: &mut Outcome, page: Page) {
    let t = Tokens::get(ui.ctx());
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(lang.tr(title)).font(theme::display(19.0)).color(t.text));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let text = RichText::new(format!("{}  →", lang.tr(link))).font(theme::ui_font(12.5)).color(t.accent);
            if ui.add(egui::Label::new(text).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                out.page = Some(page);
            }
        });
    });
    ui.add_space(12.0);
}

/// The greeting at the top of Home, by the hour of the day (English; translated when drawn).
fn greeting() -> &'static str {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use chrono::Timelike;
        match chrono::Local::now().hour() {
            5..=11 => "Good morning",
            12..=17 => "Good afternoon",
            _ => "Good evening",
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        "Welcome back"
    }
}

/// A secondary pill button on the page: an accent icon and a label on a quiet fill.
fn pill(ui: &mut Ui, icon: Icon, label: &str) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let font = theme::ui_bold(13.0);
    let text_w = ui.painter().layout_no_wrap(label.to_string(), font.clone(), t.text).size().x;
    let (rect, resp) = ui.allocate_exact_size(vec2(text_w + 54.0, 36.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let p = ui.painter();
    let fill = if resp.is_pointer_button_down_on() {
        t.pressed
    } else if resp.hovered() {
        t.hover
    } else {
        t.window
    };
    p.rect_filled(rect, 18.0, fill);
    if resp.has_focus() {
        p.rect_stroke(rect, 18.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
    icons::paint(p, Rect::from_center_size(pos2(rect.left() + 22.0, rect.center().y), vec2(15.0, 15.0)), icon, t.accent);
    p.text(pos2(rect.left() + 38.0, rect.center().y), Align2::LEFT_CENTER, label, font, t.text);
    resp
}

/// A quiet rounded card for an empty list: a mark, a title and a line of help.
fn empty_card(ui: &mut Ui, title: &str, detail: &str) {
    let t = Tokens::get(ui.ctx());
    let width = ui.available_width().min(CONTENT_W);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 84.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 14.0, t.window);
    let mark = Rect::from_center_size(pos2(rect.left() + 42.0, rect.center().y), vec2(42.0, 42.0));
    p.rect_filled(mark, 21.0, accent_tint(&t));
    icons::paint(p, mark.shrink(11.0), Icon::Book, t.accent);
    p.text(pos2(rect.left() + 78.0, rect.center().y - 9.0), Align2::LEFT_CENTER, title, theme::ui_bold(14.0), t.text);
    p.text(pos2(rect.left() + 78.0, rect.center().y + 11.0), Align2::LEFT_CENTER, detail, theme::ui_font(12.5), t.text_dim);
}

/// The start screen's heading: a greeting in the display face, a line of what Plot is for, and
/// quick actions as pills (the side bar holds New workbook).
fn start_hero(app: &mut SheetApp, ui: &mut Ui, out: &mut Outcome) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    ui.label(RichText::new(lang.tr(greeting())).font(theme::display(36.0)).color(t.text));
    ui.add_space(4.0);
    ui.label(RichText::new(lang.tr("Spreadsheets, charts and tables.")).font(theme::ui_font(14.5)).color(t.text_dim));
    ui.add_space(18.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
        if pill(ui, Icon::OpenFolder, lang.tr("Open…")).clicked() {
            out.page = Some(Page::Open);
        }
        if pill(ui, Icon::Plus, lang.tr("Add a template…")).clicked() {
            add_template(app);
        }
        if pill(ui, Icon::Settings, lang.tr("Preferences")).clicked() {
            out.page = Some(Page::Options);
        }
    });
}

fn new_page(app: &mut SheetApp, ui: &mut Ui, out: &mut Outcome) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    ui.label(RichText::new(lang.tr("Pick a sample to begin, or start from a blank sheet.")).font(theme::ui_font(14.5)).color(t.text_dim));
    ui.add_space(22.0);
    new_tiles(app, ui, out, false);
    your_templates(app, ui, out);
}

fn open_page(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage, out: &mut Outcome) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    ui.label(RichText::new(lang.tr("Pick up where you left off, or find a file on this computer.")).font(theme::ui_font(14.5)).color(t.text_dim));
    ui.add_space(18.0);
    if pill(ui, Icon::OpenFolder, lang.tr("Browse…")).clicked() {
        let before = app.session.active().map(|d| d.uid);
        app.open_dialog("open", json!({}));
        // Desktop pickers return at once; the web picker delivers later (see `SheetApp::logic`).
        if app.session.active().map(|d| d.uid) != before {
            out.close = true;
        }
    }
    ui.add_space(30.0);
    section(ui, lang, "Recent");
    recent_list(app, ui, bs, out, usize::MAX);
}

/// Review › Protect Workbook and File › Info › Protect Workbook: the protect dialog (with an
/// optional password) when the structure is open; when it's locked, the password prompt if one
/// was set, else unprotect right away.
pub fn protect_workbook(app: &mut SheetApp) {
    let (on, password) = app.session.active().map(|d| (d.wb.protected_structure, d.wb.structure_password.is_some())).unwrap_or((false, false));
    if !on {
        app.open_dialog("protectWorkbook", json!({}));
    } else if password {
        app.open_dialog("unprotectWorkbook", json!({}));
    } else {
        app.run_or_alert("review.protectWorkbook", json!({"on": false}));
    }
}

/// Shows the workbook title, path, sheet count and structure protection, plus editable document properties. Committing a changed field after it loses focus runs `file.properties`.
fn info(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    let Some(d) = app.session.active() else {
        dim(ui, lang.tr("No workbook is open."));
        return;
    };
    let title = d.display_title();
    let path = d.path.clone();
    let sheets = d.wb.sheets.len();
    let protected = d.wb.protected_structure;
    let current: Vec<String> = {
        let pr = &d.wb.props;
        vec![pr.title.clone(), pr.subject.clone(), pr.author.clone(), pr.company.clone(), pr.keywords.clone(), pr.description.clone()]
    };
    ui.horizontal(|ui| {
        icons::paint(ui.painter(), Rect::from_min_size(ui.cursor().min, vec2(28.0, 28.0)), Icon::Book, t.text);
        ui.add_space(38.0);
        ui.vertical(|ui| {
            ui.label(RichText::new(&title).font(theme::ui_bold(16.0)).color(t.text));
            match &path {
                Some(p) => dim(ui, p),
                None => dim(ui, lang.tr("Not saved yet")),
            }
        });
    });
    ui.add_space(18.0);
    ui.horizontal(|ui| {
        if square_button(ui, Icon::Lock, lang.tr("Protect Workbook")).clicked() {
            protect_workbook(app);
        }
        ui.add_space(12.0);
        ui.vertical(|ui| {
            ui.add_space(14.0);
            ui.label(RichText::new(lang.tr("Protect Workbook")).font(theme::ui_bold(13.5)).color(t.text));
            let text = if protected {
                "Sheet structure is locked: sheets can't be added, moved, renamed or deleted."
            } else {
                "Lock the sheet structure so sheets can't be added, moved, renamed or deleted."
            };
            dim(ui, lang.tr(text));
        });
    });
    ui.add_space(22.0);
    section(ui, lang, "Properties");
    egui::Grid::new("backstage_props").num_columns(2).spacing(vec2(18.0, 8.0)).show(ui, |ui| {
        ui.label(RichText::new(lang.tr("Location")).color(t.text_dim));
        ui.label(path.as_deref().unwrap_or(lang.tr("Not saved yet")));
        ui.end_row();
        ui.label(RichText::new(lang.tr("Sheets")).color(t.text_dim));
        ui.label(sheets.to_string());
        ui.end_row();
        for (i, (key, label)) in PROPERTIES.iter().enumerate() {
            let (Some(draft), Some(saved)) = (bs.props.get_mut(i), current.get(i)) else { continue };
            let label = ui.label(RichText::new(lang.tr(label)).color(t.text_dim));
            let id = ui.make_persistent_id(("backstage_prop", *key));
            // Show the workbook's value unless the field is being edited (undo, another window).
            if !ui.ctx().memory(|m| m.has_focus(id)) {
                draft.clone_from(saved);
            }
            let resp = ui.add(egui::TextEdit::singleline(draft).id(id).desired_width(360.0)).labelled_by(label.id);
            if resp.lost_focus() && draft != saved {
                let mut params = serde_json::Map::new();
                params.insert((*key).to_string(), json!(draft.clone()));
                app.run_or_alert("file.properties", Json::Object(params));
            }
            ui.end_row();
        }
    });
}

/// Draws the Save As type picker and action: xlsx opens the `saveAs` dialog, other types export, and the page closes when the save/export succeeds (or a web download handles it).
fn save_as(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage, out: &mut Outcome) {
    let lang = app.ui.language;
    dim(ui, lang.tr("Save the workbook under another name or in another folder."));
    ui.add_space(14.0);
    let fmt = bs.save_format;
    let current = SAVE_TYPES.iter().find(|(ext, _)| *ext == fmt).map_or("Workbook (*.xlsx)", |(_, label)| *label);
    ui.horizontal(|ui| {
        let label = ui.label(lang.tr("Save as type"));
        craft_ui::ComboBox::from_id_salt("backstage_save_type")
            .width(280.0)
            .selected_text(lang.tr(current))
            .show_ui(ui, |ui| {
                for (ext, label) in SAVE_TYPES {
                    if ui.selectable_label(fmt == ext, lang.tr(label)).clicked() {
                        bs.save_format = ext;
                    }
                }
            })
            .response
            .labelled_by(label.id);
    });
    ui.add_space(14.0);
    // Desktop: the system Save dialog. Web: the file downloads.
    let web = app.services.pick_save.is_none() && app.services.download.is_some();
    let label = if web { format!("{} (.{fmt})", lang.tr("Download")) } else { lang.tr("Browse…").to_string() };
    if square_button(ui, Icon::OpenFolder, &label).clicked() && app.commit_edit(0, 0, false, false) {
        if fmt == "xlsx" {
            let before = app.session.active().map(|d| (d.path.clone(), d.is_dirty()));
            app.open_dialog("saveAs", json!({}));
            let after = app.session.active().map(|d| (d.path.clone(), d.is_dirty()));
            if after != before || app.services.pick_save.is_none() {
                out.close = true;
            }
        } else if export_as(app, fmt) {
            out.close = true;
        }
    }
    ui.add_space(18.0);
    dim(ui, lang.tr("A CSV file, web page or PDF is a copy: the workbook keeps its own file."));
}

fn export(app: &mut SheetApp, ui: &mut Ui, out: &mut Outcome) {
    let lang = app.ui.language;
    if action_row(ui, Icon::Paper, lang.tr("Create PDF"), lang.tr("Save the sheet as a PDF document that keeps its page layout.")).clicked()
        && export_as(app, "pdf")
    {
        out.close = true;
    }
    ui.add_space(14.0);
    section(ui, lang, "Change File Type");
    for (fmt, icon, title, detail) in [
        ("csv", Icon::TextColumns, "CSV (Comma delimited)", "Save the active sheet as comma-separated text."),
        ("html", Icon::Link, "Web Page (.html)", "Save the workbook as a web page."),
    ] {
        if action_row(ui, icon, lang.tr(title), lang.tr(detail)).clicked() && export_as(app, fmt) {
            out.close = true;
        }
    }
}

/// Exports the active workbook as `pdf`, `csv` or `html`: through the save picker on the desktop,
/// as a browser download on the web. Returns whether a file was written or handed over.
pub fn export_as(app: &mut SheetApp, fmt: &str) -> bool {
    if !app.commit_edit(0, 0, false, false) {
        return false;
    }
    let id = match fmt {
        "pdf" => "file.exportPdf",
        "csv" => "file.exportCsv",
        "html" => "file.exportHtml",
        _ => return false,
    };
    let title = app.session.active().map(|d| d.display_title()).unwrap_or_else(|| "Book1".into());
    let stem = std::path::Path::new(&title).file_stem().and_then(std::ffi::OsStr::to_str).unwrap_or("Book1").to_string();
    if let Some(pick) = &app.services.pick_save {
        let Some(path) = pick(&format!("{stem}.{fmt}")) else { return false };
        // The picker may suggest a workbook extension; the export writes the chosen format.
        let path = std::path::Path::new(&path).with_extension(fmt).to_string_lossy().into_owned();
        return match app.run(id, json!({"path": path})) {
            Ok(_) => true,
            Err(e) => {
                app.message = Some(("Plot".into(), crate::clean_error(&e)));
                false
            }
        };
    }
    if app.services.download.is_none() {
        app.message = Some(("Plot".into(), "Exporting needs a file picker, which this window doesn't have.".into()));
        return false;
    }
    if fmt == "pdf" {
        // Without a path the PDF comes back as bytes, which `SheetApp::run` hands to the browser.
        return match app.run(id, json!({})) {
            Ok(_) => true,
            Err(e) => {
                app.message = Some(("Plot".into(), crate::clean_error(&e)));
                false
            }
        };
    }
    app.store_view_state();
    match app.session.run("file.saveBytes", json!({"format": fmt})) {
        Ok(r) => {
            let bytes = r.get("base64").and_then(Json::as_str).and_then(plot_engine::io::base64_decode);
            let name = r.get("name").and_then(Json::as_str).map_or_else(|| format!("{stem}.{fmt}"), str::to_string);
            match (bytes, &app.services.download) {
                (Some(b), Some(dl)) => {
                    dl(&name, &b);
                    true
                }
                _ => false,
            }
        }
        Err(e) => {
            app.message = Some(("Plot".into(), crate::clean_error(&e)));
            false
        }
    }
}

/// Excel's File › Account: product information and the About window.
fn account(app: &mut SheetApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    section(ui, lang, "Product Information");
    ui.label(RichText::new("Plot").font(theme::ui_bold(16.0)).color(t.text));
    ui.add_space(8.0);
    egui::Grid::new("backstage_account").num_columns(2).spacing(vec2(18.0, 8.0)).show(ui, |ui| {
        for (label, value) in
            [("Version", env!("CARGO_PKG_VERSION").to_string()), ("Platform", platform()), ("Licence", env!("CARGO_PKG_LICENSE").to_string())]
        {
            ui.label(RichText::new(lang.tr(label)).color(t.text_dim));
            ui.label(value);
            ui.end_row();
        }
    });
    ui.add_space(18.0);
    ui.horizontal(|ui| {
        if square_button(ui, Icon::Info, lang.tr("About Plot")).clicked() {
            app.open_dialog("about", json!({}));
        }
        ui.add_space(12.0);
        ui.vertical(|ui| {
            ui.add_space(14.0);
            ui.label(RichText::new(lang.tr("About Plot")).font(theme::ui_bold(13.5)).color(t.text));
            dim(ui, lang.tr("Version, contributors and the AI models that helped"));
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ages_are_told_in_words() {
        const DAY: f64 = 86_400.0;
        for (seconds, words) in [
            (0.0, "Just now"),
            (59.9, "Just now"),
            (60.0, "1 min ago"),
            (150.0, "2 min ago"),
            (3600.0, "1 h ago"),
            (23.9 * 3600.0, "23 h ago"),
            (DAY, "Yesterday"),
            (1.99 * DAY, "Yesterday"),
            // From here on a count is never one.
            (2.0 * DAY, "2 days ago"),
            (13.9 * DAY, "13 days ago"),
            (14.0 * DAY, "2 weeks ago"),
            (60.9 * DAY, "8 weeks ago"),
            (61.0 * DAY, "2 months ago"),
            (730.9 * DAY, "24 months ago"),
            (731.0 * DAY, "2 years ago"),
            (4000.0 * DAY, "10 years ago"),
            // A clock that is behind the file's, or a number that isn't one.
            (-5.0, "Just now"),
            (f64::NAN, "Just now"),
            (f64::NEG_INFINITY, "Just now"),
            (f64::INFINITY, "Just now"),
        ] {
            assert_eq!(age(Language::En, seconds), words, "{seconds}");
        }
        assert!(age(Language::En, f64::MAX).ends_with(" years ago"));
        // Other languages put the count where their own words want it.
        for lang in Language::ALL {
            assert!(age(lang, 3.0 * DAY).contains('3'), "{lang:?}: {}", age(lang, 3.0 * DAY));
            for seconds in [10.0, 600.0, 7200.0, 1.5 * DAY, 5.0 * DAY, 30.0 * DAY, 200.0 * DAY, 2000.0 * DAY] {
                let words = age(lang, seconds);
                assert!(!words.is_empty() && !words.contains('{'), "{lang:?} {seconds}: {words}");
            }
        }
    }

    #[test]
    fn the_recent_list_learns_when_its_files_were_last_changed() {
        let dir = std::env::temp_dir().join(format!("plot-recent-files-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let there = dir.join("There.xlsx").to_string_lossy().into_owned();
        let gone = dir.join("Gone.xlsx").to_string_lossy().into_owned();
        std::fs::write(&there, b"a file, if not a workbook").unwrap();
        let ctx = egui::Context::default();
        let recent = vec![there.clone(), gone.clone()];
        let mut files = RecentFiles::default();
        // Nothing is read while drawing: the answers arrive from a thread, in later frames.
        let mut known = HashMap::new();
        for _ in 0..2_000 {
            known = files.known(&ctx, &recent);
            if known.len() == recent.len() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(matches!(known.get(&there), Some(Modified::At(seconds)) if *seconds > 1.0e9), "{known:?}");
        assert_eq!(known.get(&gone), Some(&Modified::Unknown));
        // The same list is not asked about twice; an empty one is never asked about.
        assert_eq!(files.known(&ctx, &recent), known);
        assert!(RecentFiles::default().known(&ctx, &[]).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn page_ids_round_trip_and_unknown_ids_are_refused() {
        for page in Page::ALL {
            assert_eq!(Page::parse(page.id()), Some(page));
        }
        assert_eq!(Page::parse(" SAVEAS "), Some(Page::SaveAs));
        assert_eq!(Page::parse("feedback"), None);
        assert_eq!(Page::parse(""), None);
    }

    #[test]
    fn recent_paths_split_without_touching_the_disk() {
        assert_eq!(split_path("/home/me/Budget.xlsx"), ("Budget.xlsx".into(), "/home/me".into()));
        assert_eq!(split_path("Budget.xlsx"), ("Budget.xlsx".into(), "".into()));
    }
}
