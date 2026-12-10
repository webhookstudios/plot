//! The button icons Plot shares with Quill: SVG documents on a 20×20 view box in
//! `crates/ui-egui/icons/` (copied from Quill, see ATTRIBUTION.md), drawn with tiny-skia.
//!
//! An icon's strokes and fills in `currentColor` take the button's ink; parts marked
//! `class="accent"` take the theme's accent; parts marked `class="fixed"` keep their colour.
//! Each drawing is rasterised once per size and colour pair and kept as a texture.
//!
//! The reader covers what these files use: `path` (M, L, H, V, C, S, Q, A and Z, absolute and
//! relative), `rect` (with `rx`), `circle` and `line`, with fill, stroke, stroke width, line
//! caps and joins, opacities and the even-odd fill rule.

use std::collections::HashMap;
use std::sync::Arc;

use egui::{Color32, ColorImage, Painter, Rect, TextureHandle, TextureOptions, pos2};
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

use crate::icons::Icon;

/// One row per file in `crates/ui-egui/icons/`: its name and its document.
static FILES: &[(&str, &str)] = &[
    ("alignCenter", include_str!("../icons/alignCenter.svg")),
    ("alignLeft", include_str!("../icons/alignLeft.svg")),
    ("alignRight", include_str!("../icons/alignRight.svg")),
    ("assistant", include_str!("../icons/assistant.svg")),
    ("bold", include_str!("../icons/bold.svg")),
    ("borders", include_str!("../icons/borders.svg")),
    ("chart", include_str!("../icons/chart.svg")),
    ("check", include_str!("../icons/check.svg")),
    ("close", include_str!("../icons/close.svg")),
    ("comment", include_str!("../icons/comment.svg")),
    ("copy", include_str!("../icons/copy.svg")),
    ("cut", include_str!("../icons/cut.svg")),
    ("dateTime", include_str!("../icons/dateTime.svg")),
    ("equation", include_str!("../icons/equation.svg")),
    ("find", include_str!("../icons/find.svg")),
    ("folder", include_str!("../icons/folder.svg")),
    ("fontcolor", include_str!("../icons/fontcolor.svg")),
    ("footer", include_str!("../icons/footer.svg")),
    ("gridlines", include_str!("../icons/gridlines.svg")),
    ("header", include_str!("../icons/header.svg")),
    ("help", include_str!("../icons/help.svg")),
    ("indent", include_str!("../icons/indent.svg")),
    ("info", include_str!("../icons/info.svg")),
    ("italic", include_str!("../icons/italic.svg")),
    ("link", include_str!("../icons/link.svg")),
    ("macros", include_str!("../icons/macros.svg")),
    ("margins", include_str!("../icons/margins.svg")),
    ("merge", include_str!("../icons/merge.svg")),
    ("minus", include_str!("../icons/minus.svg")),
    ("more", include_str!("../icons/more.svg")),
    ("open", include_str!("../icons/open.svg")),
    ("orientation", include_str!("../icons/orientation.svg")),
    ("outdent", include_str!("../icons/outdent.svg")),
    ("pageBreak", include_str!("../icons/pageBreak.svg")),
    ("pageNumber", include_str!("../icons/pageNumber.svg")),
    ("painter", include_str!("../icons/painter.svg")),
    ("paste", include_str!("../icons/paste.svg")),
    ("pen", include_str!("../icons/pen.svg")),
    ("picture", include_str!("../icons/picture.svg")),
    ("plus", include_str!("../icons/plus.svg")),
    ("print", include_str!("../icons/print.svg")),
    ("protect", include_str!("../icons/protect.svg")),
    ("redo", include_str!("../icons/redo.svg")),
    ("save", include_str!("../icons/save.svg")),
    ("search", include_str!("../icons/search.svg")),
    ("shading", include_str!("../icons/shading.svg")),
    ("shapes", include_str!("../icons/shapes.svg")),
    ("share", include_str!("../icons/share.svg")),
    ("spelling", include_str!("../icons/spelling.svg")),
    ("strike", include_str!("../icons/strike.svg")),
    ("symbol", include_str!("../icons/symbol.svg")),
    ("table", include_str!("../icons/table.svg")),
    ("textBox", include_str!("../icons/textBox.svg")),
    ("textDirection", include_str!("../icons/textDirection.svg")),
    ("underline", include_str!("../icons/underline.svg")),
    ("undo", include_str!("../icons/undo.svg")),
    ("wordArt", include_str!("../icons/wordArt.svg")),
    ("zoom", include_str!("../icons/zoom.svg")),
];

/// The shared drawing for `icon`, where Plot's button means the same as one of Quill's. Icons
/// with no counterpart in Quill keep Plot's own drawing, as do the small arrows on drop-downs
/// and scroll buttons.
pub fn name_for(icon: Icon) -> Option<&'static str> {
    Some(match icon {
        Icon::Assistant => "assistant",
        Icon::Paste => "paste",
        Icon::Cut => "cut",
        Icon::Copy => "copy",
        Icon::Brush => "painter",
        Icon::Bold => "bold",
        Icon::Italic => "italic",
        Icon::Underline => "underline",
        Icon::Strike => "strike",
        Icon::Borders => "borders",
        Icon::Fill => "shading",
        Icon::FontColor => "fontcolor",
        Icon::AlignLeft => "alignLeft",
        Icon::AlignCenter => "alignCenter",
        Icon::AlignRight => "alignRight",
        Icon::IndentDec => "outdent",
        Icon::IndentInc => "indent",
        Icon::Orientation => "textDirection",
        Icon::Merge => "merge",
        Icon::Find => "find",
        Icon::Undo => "undo",
        Icon::Redo => "redo",
        Icon::Save => "save",
        Icon::More => "more",
        Icon::Close => "close",
        Icon::Check => "check",
        Icon::Plus => "plus",
        Icon::Minus => "minus",
        Icon::PageBreak => "pageBreak",
        Icon::Table => "table",
        Icon::Chart => "chart",
        Icon::Picture => "picture",
        Icon::Shapes => "shapes",
        Icon::Link => "link",
        Icon::Comment => "comment",
        Icon::TextBox => "textBox",
        Icon::WordArt => "wordArt",
        Icon::Symbol => "symbol",
        Icon::Equation => "equation",
        Icon::Spell => "spelling",
        Icon::Zoom => "zoom",
        Icon::Margins => "margins",
        Icon::Orient => "orientation",
        Icon::Gridlines => "gridlines",
        Icon::Pen => "pen",
        Icon::Share => "share",
        Icon::Search => "search",
        Icon::Header => "header",
        Icon::Footer => "footer",
        Icon::PageNumber => "pageNumber",
        Icon::Calendar => "dateTime",
        Icon::Info => "info",
        Icon::Print => "print",
        Icon::Macro => "macros",
        Icon::Help => "help",
        Icon::Folder => "folder",
        Icon::OpenFolder => "open",
        Icon::Lock => "protect",
        _ => return None,
    })
}

type Key = (&'static str, [u8; 4], [u8; 4], u32);

#[derive(Clone, Default)]
struct Cache(Arc<std::sync::Mutex<HashMap<Key, TextureHandle>>>);

/// The textures the shared icons are drawn from so far, so a caller can tell them from pictures.
pub fn textures(ctx: &egui::Context) -> Vec<egui::TextureId> {
    let cache = ctx.data_mut(|d| d.get_temp_mut_or_default::<Cache>(egui::Id::unique("plot.svg_icons")).clone());
    let map = cache.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    map.values().map(TextureHandle::id).collect()
}

/// Draws the shared icon `name` into the square centred in `rect`, its ink `ink` and its accent
/// parts `accent`. False when there is no such icon or it can't be drawn.
pub fn paint(p: &Painter, rect: Rect, name: &'static str, ink: Color32, accent: Color32) -> bool {
    let side = rect.width().min(rect.height());
    if side <= 0.0 {
        return false;
    }
    let ctx = p.ctx();
    let px = (side * ctx.pixels_per_point()).round().max(1.0) as u32;
    let key = (name, ink.to_array(), accent.to_array(), px);
    let cache = ctx.data_mut(|d| d.get_temp_mut_or_default::<Cache>(egui::Id::unique("plot.svg_icons")).clone());
    let mut map = cache.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let texture = match map.get(&key) {
        Some(t) => t.clone(),
        None => {
            let Some(doc) = FILES.iter().find(|(n, _)| *n == name).map(|(_, d)| *d) else { return false };
            let Some(image) = rasterise(doc, px, ink, accent) else { return false };
            let t = ctx.load_texture(format!("plot.icon.{name}.{px}"), image, TextureOptions::LINEAR);
            map.insert(key, t.clone());
            t
        }
    };
    let square = Rect::from_center_size(rect.center(), egui::vec2(side, side));
    p.image(texture.id(), square, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    true
}

/// The document drawn at `px` × `px` pixels.
fn rasterise(doc: &str, px: u32, ink: Color32, accent: Color32) -> Option<ColorImage> {
    let mut pixmap = Pixmap::new(px, px)?;
    let scale = px as f32 / 20.0;
    let transform = Transform::from_scale(scale, scale);
    for (tag, attrs) in elements(doc) {
        let Some(path) = shape(tag, &attrs) else { continue };
        let class = attr(&attrs, "class").unwrap_or("");
        let colour = |value: &str, opacity: Option<&str>| -> Option<tiny_skia::Color> {
            let base = match value {
                "none" => return None,
                "currentColor" => ink,
                _ if class.split_whitespace().any(|c| c == "accent") => accent,
                hex => parse_hex(hex)?,
            };
            let alpha = opacity.and_then(|o| o.parse::<f32>().ok()).unwrap_or(1.0).clamp(0.0, 1.0);
            let [r, g, b, a] = base.to_srgba_unmultiplied();
            Some(tiny_skia::Color::from_rgba8(r, g, b, (f32::from(a) * alpha).round() as u8))
        };
        let fill = attr(&attrs, "fill").unwrap_or("currentColor");
        if let Some(c) = colour(fill, attr(&attrs, "fill-opacity")) {
            let mut paint = Paint::default();
            paint.set_color(c);
            paint.anti_alias = true;
            let rule = if attr(&attrs, "fill-rule") == Some("evenodd") { FillRule::EvenOdd } else { FillRule::Winding };
            pixmap.fill_path(&path, &paint, rule, transform, None);
        }
        if let Some(c) = attr(&attrs, "stroke").and_then(|s| colour(s, attr(&attrs, "stroke-opacity"))) {
            let mut paint = Paint::default();
            paint.set_color(c);
            paint.anti_alias = true;
            let stroke = Stroke {
                width: attr(&attrs, "stroke-width").and_then(|w| w.parse().ok()).unwrap_or(1.0),
                line_cap: match attr(&attrs, "stroke-linecap") {
                    Some("round") => LineCap::Round,
                    Some("square") => LineCap::Square,
                    _ => LineCap::Butt,
                },
                line_join: match attr(&attrs, "stroke-linejoin") {
                    Some("round") => LineJoin::Round,
                    Some("bevel") => LineJoin::Bevel,
                    _ => LineJoin::Miter,
                },
                ..Stroke::default()
            };
            pixmap.stroke_path(&path, &paint, &stroke, transform, None);
        }
    }
    Some(ColorImage::from_rgba_premultiplied([px as usize, px as usize], pixmap.data()))
}

fn parse_hex(s: &str) -> Option<Color32> {
    let h = s.strip_prefix('#')?;
    let v = u32::from_str_radix(h, 16).ok()?;
    match h.len() {
        6 => Some(Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)),
        3 => {
            let d = |n: u32| ((n & 0xf) * 17) as u8;
            Some(Color32::from_rgb(d(v >> 8), d(v >> 4), d(v)))
        }
        _ => None,
    }
}

/// The drawing elements of `doc`: tag name and attributes, in order.
fn elements(doc: &str) -> Vec<(&str, Vec<(&str, &str)>)> {
    let mut out = Vec::new();
    let mut rest = doc;
    while let Some(start) = rest.find('<') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('>') else { break };
        let body = rest[..end].trim_end_matches('/');
        rest = &rest[end + 1..];
        let tag_end = body.find(char::is_whitespace).unwrap_or(body.len());
        let tag = &body[..tag_end];
        if !matches!(tag, "path" | "rect" | "circle" | "line") {
            continue;
        }
        let mut attrs = Vec::new();
        let mut a = &body[tag_end..];
        while let Some(eq) = a.find("=\"") {
            let name = a[..eq].trim();
            let after = &a[eq + 2..];
            let Some(close) = after.find('"') else { break };
            attrs.push((name, &after[..close]));
            a = &after[close + 1..];
        }
        out.push((tag, attrs));
    }
    out
}

fn attr<'a>(attrs: &[(&str, &'a str)], name: &str) -> Option<&'a str> {
    attrs.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

fn num(attrs: &[(&str, &str)], name: &str) -> f32 {
    attr(attrs, name).and_then(|v| v.parse().ok()).unwrap_or(0.0)
}

fn shape(tag: &str, attrs: &[(&str, &str)]) -> Option<tiny_skia::Path> {
    match tag {
        "path" => path(attr(attrs, "d")?),
        "circle" => PathBuilder::from_circle(num(attrs, "cx"), num(attrs, "cy"), num(attrs, "r")),
        "line" => {
            let mut b = PathBuilder::new();
            b.move_to(num(attrs, "x1"), num(attrs, "y1"));
            b.line_to(num(attrs, "x2"), num(attrs, "y2"));
            b.finish()
        }
        _ => {
            let (x, y, w, h) = (num(attrs, "x"), num(attrs, "y"), num(attrs, "width"), num(attrs, "height"));
            let r = num(attrs, "rx").min(w / 2.0).min(h / 2.0);
            if r <= 0.0 {
                return Some(PathBuilder::from_rect(tiny_skia::Rect::from_xywh(x, y, w, h)?));
            }
            // A quarter circle as one cubic: control points at k·r from each corner's ends.
            let k = r * 0.552_284_8;
            let mut b = PathBuilder::new();
            b.move_to(x + r, y);
            b.line_to(x + w - r, y);
            b.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
            b.line_to(x + w, y + h - r);
            b.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
            b.line_to(x + r, y + h);
            b.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
            b.line_to(x, y + r);
            b.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
            b.close();
            b.finish()
        }
    }
}

/// Splits path data into command letters and numbers.
fn tokens(d: &str) -> Vec<Result<char, f32>> {
    let mut out = Vec::new();
    let b = d.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i] as char;
        if c.is_ascii_alphabetic() && c != 'e' && c != 'E' {
            out.push(Ok(c));
            i += 1;
        } else if c == '-' || c == '+' || c == '.' || c.is_ascii_digit() {
            let start = i;
            let mut seen_dot = c == '.';
            i += 1;
            while i < b.len() {
                let d = b[i] as char;
                if d.is_ascii_digit() {
                    i += 1;
                } else if d == '.' && !seen_dot {
                    seen_dot = true;
                    i += 1;
                } else if (d == 'e' || d == 'E') && i + 1 < b.len() {
                    i += 1;
                    if b[i] == b'-' || b[i] == b'+' {
                        i += 1;
                    }
                } else {
                    break;
                }
            }
            if let Ok(v) = d[start..i].parse() {
                out.push(Err(v));
            }
        } else {
            i += 1;
        }
    }
    out
}

fn path(d: &str) -> Option<tiny_skia::Path> {
    let toks = tokens(d);
    let mut b = PathBuilder::new();
    let (mut x, mut y, mut sx, mut sy) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut last_ctrl: Option<(f32, f32)> = None;
    let mut cmd = 'M';
    let mut i = 0;
    let next = |i: &mut usize| -> Option<f32> {
        match toks.get(*i) {
            Some(Err(v)) => {
                *i += 1;
                Some(*v)
            }
            _ => None,
        }
    };
    while i < toks.len() {
        if let Ok(c) = toks[i] {
            cmd = c;
            i += 1;
            if c == 'Z' || c == 'z' {
                b.close();
                x = sx;
                y = sy;
                last_ctrl = None;
                continue;
            }
        }
        let rel = cmd.is_ascii_lowercase();
        let (ox, oy) = if rel { (x, y) } else { (0.0, 0.0) };
        match cmd.to_ascii_uppercase() {
            'M' => {
                let (nx, ny) = (next(&mut i)? + ox, next(&mut i)? + oy);
                b.move_to(nx, ny);
                (x, y, sx, sy) = (nx, ny, nx, ny);
                cmd = if rel { 'l' } else { 'L' };
                last_ctrl = None;
            }
            'L' => {
                (x, y) = (next(&mut i)? + ox, next(&mut i)? + oy);
                b.line_to(x, y);
                last_ctrl = None;
            }
            'H' => {
                x = next(&mut i)? + ox;
                b.line_to(x, y);
                last_ctrl = None;
            }
            'V' => {
                y = next(&mut i)? + oy;
                b.line_to(x, y);
                last_ctrl = None;
            }
            'C' => {
                let v = [next(&mut i)?, next(&mut i)?, next(&mut i)?, next(&mut i)?, next(&mut i)?, next(&mut i)?];
                b.cubic_to(v[0] + ox, v[1] + oy, v[2] + ox, v[3] + oy, v[4] + ox, v[5] + oy);
                last_ctrl = Some((v[2] + ox, v[3] + oy));
                (x, y) = (v[4] + ox, v[5] + oy);
            }
            'S' => {
                let v = [next(&mut i)?, next(&mut i)?, next(&mut i)?, next(&mut i)?];
                let (c1x, c1y) = last_ctrl.map_or((x, y), |(cx, cy)| (2.0 * x - cx, 2.0 * y - cy));
                b.cubic_to(c1x, c1y, v[0] + ox, v[1] + oy, v[2] + ox, v[3] + oy);
                last_ctrl = Some((v[0] + ox, v[1] + oy));
                (x, y) = (v[2] + ox, v[3] + oy);
            }
            'Q' => {
                let v = [next(&mut i)?, next(&mut i)?, next(&mut i)?, next(&mut i)?];
                b.quad_to(v[0] + ox, v[1] + oy, v[2] + ox, v[3] + oy);
                last_ctrl = None;
                (x, y) = (v[2] + ox, v[3] + oy);
            }
            'A' => {
                let v = [next(&mut i)?, next(&mut i)?, next(&mut i)?, next(&mut i)?, next(&mut i)?, next(&mut i)?, next(&mut i)?];
                let (ex, ey) = (v[5] + ox, v[6] + oy);
                arc(&mut b, (x, y), (v[0], v[1]), v[2], v[3] != 0.0, v[4] != 0.0, (ex, ey));
                (x, y) = (ex, ey);
                last_ctrl = None;
            }
            _ => {
                i += 1;
            }
        }
    }
    b.finish()
}

/// An SVG elliptical arc from `from` to `to`, as cubic curves (the SVG spec's endpoint-to-centre
/// conversion, then at most a quarter turn per curve).
fn arc(b: &mut PathBuilder, from: (f32, f32), radii: (f32, f32), rotation: f32, large: bool, sweep: bool, to: (f32, f32)) {
    let (x1, y1) = from;
    let (x2, y2) = to;
    let (mut rx, mut ry) = (radii.0.abs(), radii.1.abs());
    if rx == 0.0 || ry == 0.0 || (x1 == x2 && y1 == y2) {
        b.line_to(x2, y2);
        return;
    }
    let phi = rotation.to_radians();
    let (sin, cos) = phi.sin_cos();
    let dx = (x1 - x2) / 2.0;
    let dy = (y1 - y2) / 2.0;
    let x1p = cos * dx + sin * dy;
    let y1p = -sin * dx + cos * dy;
    let lambda = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lambda > 1.0 {
        rx *= lambda.sqrt();
        ry *= lambda.sqrt();
    }
    let num = rx * rx * ry * ry - rx * rx * y1p * y1p - ry * ry * x1p * x1p;
    let den = rx * rx * y1p * y1p + ry * ry * x1p * x1p;
    let mut coef = (num / den).max(0.0).sqrt();
    if large == sweep {
        coef = -coef;
    }
    let cxp = coef * rx * y1p / ry;
    let cyp = -coef * ry * x1p / rx;
    let cx = cos * cxp - sin * cyp + (x1 + x2) / 2.0;
    let cy = sin * cxp + cos * cyp + (y1 + y2) / 2.0;
    let angle = |ux: f32, uy: f32, vx: f32, vy: f32| (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
    let theta1 = angle(1.0, 0.0, (x1p - cxp) / rx, (y1p - cyp) / ry);
    let mut delta = angle((x1p - cxp) / rx, (y1p - cyp) / ry, (-x1p - cxp) / rx, (-y1p - cyp) / ry);
    if !sweep && delta > 0.0 {
        delta -= std::f32::consts::TAU;
    } else if sweep && delta < 0.0 {
        delta += std::f32::consts::TAU;
    }
    let segments = (delta.abs() / std::f32::consts::FRAC_PI_2).ceil().max(1.0) as usize;
    let step = delta / segments as f32;
    let k = 4.0 / 3.0 * (step / 4.0).tan();
    let point = |t: f32| {
        let (s, c) = t.sin_cos();
        (cx + rx * c * cos - ry * s * sin, cy + rx * c * sin + ry * s * cos)
    };
    let deriv = |t: f32| {
        let (s, c) = t.sin_cos();
        (-rx * s * cos - ry * c * sin, -rx * s * sin + ry * c * cos)
    };
    let mut t = theta1;
    for _ in 0..segments {
        let (p0x, p0y) = point(t);
        let (d0x, d0y) = deriv(t);
        let t2 = t + step;
        let (p3x, p3y) = point(t2);
        let (d3x, d3y) = deriv(t2);
        b.cubic_to(p0x + k * d0x, p0y + k * d0y, p3x - k * d3x, p3y - k * d3y, p3x, p3y);
        t = t2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shared_icon_draws_something() {
        for (name, doc) in FILES {
            let image = rasterise(doc, 40, Color32::BLACK, Color32::from_rgb(0x24, 0x72, 0x68)).expect(name);
            assert!(image.pixels.iter().any(|p| p.a() > 0), "{name} drew nothing");
        }
    }
}
