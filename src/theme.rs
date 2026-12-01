//! 主题：运行时调色板（预设 + 自定义 + 天亮/天黑）
#![allow(non_snake_case)]

use egui::{Color32, FontFamily, FontId, Frame, Margin, Pos2, Rect, Response, Rounding, Sense, Stroke, Ui, Vec2};
use std::sync::RwLock;

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg0: Color32,
    pub bg1: Color32,
    pub card: Color32,
    pub card2: Color32,
    pub card3: Color32,
    pub line: Color32,
    pub line2: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub muted: Color32,
    pub track: Color32,
    pub sunken: Color32,
    pub seg: Color32,
    pub cyan: Color32,
    pub cyan_soft: Color32,
    pub violet: Color32,
    pub green: Color32,
    pub amber: Color32,
    pub red: Color32,
    pub blue: Color32,
    pub dark: bool,
}

fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub fn neutral(dark: bool) -> Palette {
    if dark {
        Palette {
            bg0: rgb(5, 8, 14),
            bg1: rgb(9, 14, 22),
            card: rgb(15, 22, 31),
            card2: rgb(20, 28, 39),
            card3: rgb(26, 36, 48),
            line: rgb(31, 43, 58),
            line2: rgb(46, 62, 82),
            text: rgb(232, 240, 248),
            dim: rgb(143, 158, 176),
            muted: rgb(92, 108, 127),
            track: rgb(24, 33, 45),
            sunken: rgb(11, 17, 24),
            seg: rgb(19, 27, 37),
            cyan: rgb(45, 226, 240),
            cyan_soft: rgb(24, 130, 143),
            violet: rgb(146, 130, 250),
            green: rgb(48, 213, 155),
            amber: rgb(246, 170, 45),
            red: rgb(246, 80, 92),
            blue: rgb(90, 169, 255),
            dark: true,
        }
    } else {
        Palette {
            bg0: rgb(243, 246, 250),
            bg1: rgb(233, 239, 246),
            card: rgb(255, 255, 255),
            card2: rgb(247, 250, 253),
            card3: rgb(238, 243, 248),
            line: rgb(220, 228, 236),
            line2: rgb(198, 210, 222),
            text: rgb(23, 33, 44),
            dim: rgb(84, 100, 118),
            muted: rgb(130, 145, 161),
            track: rgb(226, 233, 240),
            sunken: rgb(240, 244, 249),
            seg: rgb(232, 238, 245),
            cyan: rgb(14, 143, 168),
            cyan_soft: rgb(120, 190, 205),
            violet: rgb(116, 88, 214),
            green: rgb(18, 148, 104),
            amber: rgb(196, 122, 14),
            red: rgb(206, 55, 68),
            blue: rgb(31, 111, 208),
            dark: false,
        }
    }
}

/// 预设名 + 天黑/天亮主色
pub const PRESETS: [(&str, (u8, u8, u8), (u8, u8, u8), (u8, u8, u8), (u8, u8, u8)); 5] = [
    ("深海青", (45, 226, 240), (146, 130, 250), (14, 143, 168), (116, 88, 214)),
    ("午夜紫", (167, 139, 250), (244, 114, 182), (116, 88, 214), (186, 60, 130)),
    ("珊瑚橙", (246, 170, 45), (255, 126, 96), (196, 122, 14), (200, 78, 50)),
    ("幽林绿", (52, 211, 153), (56, 189, 248), (18, 148, 104), (14, 130, 190)),
    ("冰川蓝", (90, 169, 255), (125, 211, 252), (31, 111, 208), (14, 140, 190)),
];

pub fn preset_palette(idx: usize, dark: bool) -> Palette {
    let idx = idx.min(PRESETS.len() - 1);
    let (_, a_d, b_d, a_l, b_l) = PRESETS[idx];
    let mut p = neutral(dark);
    if dark {
        p.cyan = rgb(a_d.0, a_d.1, a_d.2);
        p.cyan_soft = rgb(a_d.0 / 2 + 8, a_d.1 / 2 + 8, a_d.2 / 2 + 8);
        p.violet = rgb(b_d.0, b_d.1, b_d.2);
    } else {
        p.cyan = rgb(a_l.0, a_l.1, a_l.2);
        p.cyan_soft = rgb((a_l.0 + 200) / 2, (a_l.1 + 200) / 2, (a_l.2 + 200) / 2);
        p.violet = rgb(b_l.0, b_l.1, b_l.2);
    }
    p
}

/// 用户自定义主色（hue 0..360）
pub fn custom_palette(hue: f32, dark: bool) -> Palette {
    let mut p = neutral(dark);
    let (r, g, b) = hsv(hue, 0.72, if dark { 0.95 } else { 0.62 });
    p.cyan = rgb(r, g, b);
    p.cyan_soft = rgb(r / 2 + 10, g / 2 + 10, b / 2 + 10);
    let (r2, g2, b2) = hsv((hue + 42.0) % 360.0, 0.62, if dark { 0.97 } else { 0.58 });
    p.violet = rgb(r2, g2, b2);
    p
}

pub fn hsv(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0) / 60.0;
    let c = v * s;
    let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
    let (r1, g1, b1) = match h as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    (
        ((r1 + m) * 255.0) as u8,
        ((g1 + m) * 255.0) as u8,
        ((b1 + m) * 255.0) as u8,
    )
}

static PAL: RwLock<Option<Palette>> = RwLock::new(None);

pub fn set(p: Palette) {
    if let Ok(mut w) = PAL.write() {
        *w = Some(p);
    }
}

pub fn pal() -> Palette {
    if let Ok(r) = PAL.read() {
        if let Some(p) = *r {
            return p;
        }
    }
    neutral(true)
}

macro_rules! cf {
    ($f:ident, $field:ident) => {
        pub fn $f() -> Color32 {
            pal().$field
        }
    };
}
cf!(BG0, bg0);
cf!(BG1, bg1);
cf!(CARD, card);
cf!(CARD2, card2);
cf!(CARD3, card3);
cf!(LINE, line);
cf!(LINE2, line2);
cf!(TEXT, text);
cf!(DIM, dim);
cf!(MUTED, muted);
cf!(TRACK, track);
cf!(SUNKEN, sunken);
cf!(SEG, seg);
cf!(CYAN, cyan);
cf!(CYAN_SOFT, cyan_soft);
cf!(VIOLET, violet);
cf!(GREEN, green);
cf!(AMBER, amber);
cf!(RED, red);
cf!(BLUE, blue);

pub const FONT_CJK: &[u8] = include_bytes!("../assets/SourceHanSansSC-Regular.otf");
pub const FONT_NUM: &[u8] = include_bytes!("../assets/JetBrainsMono-Regular.ttf");
pub const FONT_NUM_B: &[u8] = include_bytes!("../assets/JetBrainsMono-Bold.ttf");

pub fn num(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("num".into()))
}
pub fn num_b(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("numb".into()))
}
pub fn txt(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("cjk".to_owned(), egui::FontData::from_static(FONT_CJK));
    fonts.font_data.insert("cons".to_owned(), egui::FontData::from_static(FONT_NUM));
    fonts.font_data.insert("consb".to_owned(), egui::FontData::from_static(FONT_NUM_B));
    fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "cjk".to_owned());
    fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "cons".to_owned());
    fonts.families.entry(FontFamily::Monospace).or_default().push("cjk".to_owned());
    // 数字字体缺中文字形，补上 CJK 作为回退，避免中文/单位显示成问号
    fonts.families.entry(FontFamily::Name("num".into())).or_default().push("cons".to_owned());
    fonts.families.entry(FontFamily::Name("num".into())).or_default().push("cjk".to_owned());
    fonts.families.entry(FontFamily::Name("numb".into())).or_default().push("consb".to_owned());
    fonts.families.entry(FontFamily::Name("numb".into())).or_default().push("cjk".to_owned());
    ctx.set_fonts(fonts);
}

pub fn apply_style(ctx: &egui::Context) {
    let p = pal();
    let mut style = (*ctx.style()).clone();
    let v = &mut style.visuals;
    v.dark_mode = p.dark;
    v.panel_fill = p.bg0;
    v.window_fill = p.card;
    v.extreme_bg_color = p.sunken;
    v.faint_bg_color = p.card;
    v.override_text_color = Some(p.text);
    v.window_stroke = Stroke::new(1.0, p.line);
    v.selection.bg_fill = set_alpha(p.cyan, 0.28);
    v.selection.stroke = Stroke::new(1.0, p.cyan);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
    v.widgets.inactive.bg_fill = p.card2;
    v.widgets.inactive.weak_bg_fill = p.card2;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.line);
    v.widgets.inactive.rounding = Rounding::same(12.0);
    v.widgets.hovered.bg_fill = p.card3;
    v.widgets.hovered.weak_bg_fill = p.card3;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.cyan_soft);
    v.widgets.hovered.rounding = Rounding::same(12.0);
    v.widgets.active.bg_fill = p.card3;
    v.widgets.active.rounding = Rounding::same(12.0);
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 8.0);
    style.spacing.interact_size.y = 38.0;
    style.spacing.scroll.bar_width = 3.0;
    ctx.set_style(style);
}

// ---------- 基础绘制 ----------

pub fn fill(p: &egui::Painter, r: Rect, radius: f32, color: Color32) {
    p.rect_filled(r, Rounding::same(radius), color);
}

pub fn stroke_r(p: &egui::Painter, r: Rect, radius: f32, color: Color32, w: f32) {
    p.rect_stroke(r, Rounding::same(radius), Stroke::new(w, color));
}

pub fn paint_backdrop(ui: &Ui) {
    let p = pal();
    let r = ui.max_rect();
    let pt = ui.painter();
    let mut m = egui::Mesh::default();
    m.colored_vertex(r.left_top(), p.bg1);
    m.colored_vertex(r.right_top(), p.bg1);
    m.colored_vertex(r.right_bottom(), p.bg0);
    m.colored_vertex(r.left_bottom(), p.bg0);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    pt.add(egui::Shape::mesh(m));

    let h = 300.0;
    let a = if p.dark { 0.11 } else { 0.10 };
    let mut g = egui::Mesh::default();
    g.colored_vertex(r.left_top(), set_alpha(p.cyan, a));
    g.colored_vertex(r.right_top(), set_alpha(p.cyan, a));
    g.colored_vertex(Pos2::new(r.right(), r.top() + h), set_alpha(p.cyan, 0.0));
    g.colored_vertex(Pos2::new(r.left(), r.top() + h), set_alpha(p.cyan, 0.0));
    g.add_triangle(0, 1, 2);
    g.add_triangle(0, 2, 3);
    pt.add(egui::Shape::mesh(g));
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
        (a.a() as f32 + (b.a() as f32 - a.a() as f32) * t) as u8,
    )
}

/// 混成不透明色（避免不同后端的 alpha 差异）
pub fn set_alpha(c: Color32, a: f32) -> Color32 {
    let base = if pal().dark { BG0() } else { CARD() };
    lerp_color(base, c, a.clamp(0.0, 1.0))
}

pub fn card() -> Frame {
    Frame::none()
        .fill(CARD())
        .rounding(Rounding::same(16.0))
        .stroke(Stroke::new(1.0, LINE()))
        .inner_margin(Margin::symmetric(16.0, 14.0))
}

pub fn card_plain() -> Frame {
    Frame::none()
        .fill(CARD())
        .rounding(Rounding::same(16.0))
        .stroke(Stroke::new(1.0, LINE()))
}

pub fn chip(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), txt(10.5), color);
    let pad = Vec2::new(8.0, 3.5);
    let size = galley.size() + pad * 2.0;
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(rect.height() / 2.0), set_alpha(color, 0.12));
    p.rect_stroke(rect, Rounding::same(rect.height() / 2.0), Stroke::new(1.0, set_alpha(color, 0.35)));
    p.galley(rect.min + pad, galley, color);
    resp
}

pub fn micro(ui: &mut Ui, text: &str, color: Color32) {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: txt(10.0),
            color,
            extra_letter_spacing: 1.4,
            ..Default::default()
        },
    );
    job.wrap.max_width = ui.available_width();
    ui.label(job);
}

pub fn kv(ui: &mut Ui, k: &str, v: &str) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(k).size(11.5).color(MUTED()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(v).size(12.0).color(TEXT()));
        });
    });
}

pub struct BarSpec {
    pub value: f32,
    pub lo: f32,
    pub hi: f32,
    pub hard_lo: f32,
    pub hard_hi: f32,
    pub color: Color32,
}

pub fn draw_bar(ui: &mut Ui, spec: &BarSpec, animated: f32, height: f32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, height), Sense::hover());
    let p = ui.painter();
    let pad = 5.0;
    let track = Rect::from_min_max(
        Pos2::new(rect.left() + pad, rect.center().y - height * 0.5 + height * 0.22),
        Pos2::new(rect.right() - pad, rect.center().y + height * 0.5 - height * 0.22),
    );
    let rr = track.height() / 2.0;
    p.rect_filled(track, Rounding::same(rr), TRACK());

    let span = (spec.hard_hi - spec.hard_lo).max(0.0001);
    let fx = |v: f32| -> f32 {
        let t = ((v - spec.hard_lo) / span).clamp(0.0, 1.0);
        track.left() + track.width() * t
    };
    let g0 = fx(spec.lo);
    let g1 = fx(spec.hi);
    p.rect_filled(
        Rect::from_min_max(Pos2::new(g0, track.top()), Pos2::new(g1, track.bottom())),
        Rounding::same(rr),
        set_alpha(GREEN(), 0.16),
    );

    let vx = fx(animated);
    if vx > track.left() {
        let fill = Rect::from_min_max(Pos2::new(track.left(), track.top()), Pos2::new(vx, track.bottom()));
        p.rect_filled(fill, Rounding::same(rr), set_alpha(spec.color, 0.85));
        p.circle_filled(Pos2::new(vx, track.center().y), rr + 1.6, spec.color);
        p.circle_filled(Pos2::new(vx, track.center().y), rr + 5.0, set_alpha(spec.color, 0.22));
    }
    for v in [spec.lo, spec.hi] {
        let x = fx(v);
        p.line_segment(
            [Pos2::new(x, rect.bottom() - 3.0), Pos2::new(x, rect.bottom())],
            Stroke::new(1.0, set_alpha(DIM(), 0.45)),
        );
    }
}

pub fn sparkline(ui: &mut Ui, pts: &[f32], color: Color32, h: f32, fill_area: bool) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let p = ui.painter();
    if pts.len() < 2 {
        p.rect_filled(rect, Rounding::same(10.0), set_alpha(LINE(), 0.35));
        return;
    }
    let lo = pts.iter().cloned().fold(f32::INFINITY, f32::min);
    let hi = pts.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let span = (hi - lo).max(0.0001);
    let pad = 6.0;
    let pt = |i: usize| -> Pos2 {
        let x = rect.left() + pad + (rect.width() - pad * 2.0) * (i as f32 / (pts.len() - 1) as f32);
        let y = rect.bottom() - pad - (rect.height() - pad * 2.0) * ((pts[i] - lo) / span);
        Pos2::new(x, y)
    };
    let path: Vec<Pos2> = (0..pts.len()).map(pt).collect();
    if fill_area {
        let mut poly = path.clone();
        poly.push(Pos2::new(rect.right() - pad, rect.bottom() - pad));
        poly.push(Pos2::new(rect.left() + pad, rect.bottom() - pad));
        p.add(egui::Shape::convex_polygon(poly, set_alpha(color, 0.12), Stroke::NONE));
    }
    p.add(egui::Shape::line(path.clone(), Stroke::new(2.0, color)));
    let last = *path.last().unwrap();
    p.circle_filled(last, 3.0, color);
    p.circle_filled(last, 7.0, set_alpha(color, 0.25));
}

pub fn ring(ui: &mut Ui, frac: f32, color: Color32, size: f32, label: &str, sub: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    let r = size * 0.42;
    let start = std::f32::consts::FRAC_PI_2 * 3.0;
    p.add(egui::Shape::circle_stroke(c, r, Stroke::new(6.0, TRACK())));
    let n = 48;
    let mut prev = None;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        if t > frac.clamp(0.0, 1.0) {
            break;
        }
        let a = start + t * std::f32::consts::TAU;
        let pt = Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r);
        if let Some(q) = prev {
            p.line_segment([q, pt], Stroke::new(6.0, color));
        }
        prev = Some(pt);
    }
    p.text(c + Vec2::new(0.0, -6.0), egui::Align2::CENTER_CENTER, label, num_b(size * 0.26), TEXT());
    p.text(c + Vec2::new(0.0, 14.0), egui::Align2::CENTER_CENTER, sub, txt(9.5), MUTED());
}

#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    Home,
    Drop,
    Fish,
    Sliders,
    More,
    Plus,
    Back,
    Check,
    Warn,
    Note,
    Clock,
    Journal,
    Gear,
}

pub fn icon(p: &egui::Painter, rect: Rect, kind: Icon, color: Color32, active: bool) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let st = Stroke::new(if active { 1.9 } else { 1.6 }, color);
    match kind {
        Icon::Home => {
            let w = s * 0.34;
            let h = s * 0.26;
            p.add(egui::Shape::line(
                vec![
                    Pos2::new(c.x - w, c.y - 2.0),
                    Pos2::new(c.x, c.y - h - 3.0),
                    Pos2::new(c.x + w, c.y - 2.0),
                ],
                st,
            ));
            p.rect_stroke(
                Rect::from_center_size(Pos2::new(c.x, c.y + 4.0), Vec2::new(w * 1.5, h * 1.5)),
                Rounding::same(2.0),
                st,
            );
        }
        Icon::Drop => {
            let r = s * 0.2;
            p.add(egui::Shape::circle_filled(Pos2::new(c.x, c.y + s * 0.09), r, color));
            p.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(c.x, c.y - s * 0.28),
                    Pos2::new(c.x - r * 0.95, c.y + s * 0.05),
                    Pos2::new(c.x + r * 0.95, c.y + s * 0.05),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Fish => {
            let body = Rect::from_center_size(Pos2::new(c.x - s * 0.05, c.y), Vec2::new(s * 0.46, s * 0.30));
            p.add(egui::Shape::ellipse_filled(body.center(), body.size() * 0.5, color));
            p.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(c.x + s * 0.16, c.y),
                    Pos2::new(c.x + s * 0.34, c.y - s * 0.14),
                    Pos2::new(c.x + s * 0.34, c.y + s * 0.14),
                ],
                color,
                Stroke::NONE,
            ));
            p.circle_filled(Pos2::new(c.x - s * 0.19, c.y - s * 0.03), s * 0.032, BG0());
        }
        Icon::Sliders => {
            for i in 0..3 {
                let y = c.y - s * 0.18 + i as f32 * s * 0.18;
                p.line_segment(
                    [Pos2::new(c.x - s * 0.26, y), Pos2::new(c.x + s * 0.26, y)],
                    Stroke::new(1.4, set_alpha(color, 0.55)),
                );
                let x = c.x + [-0.12, 0.10, -0.02][i] * s;
                p.circle_filled(Pos2::new(x, y), s * 0.058, color);
            }
        }
        Icon::More => {
            for i in 0..3 {
                let x = c.x - s * 0.18 + i as f32 * s * 0.18;
                p.circle_filled(Pos2::new(x, c.y), s * 0.055, color);
            }
        }
        Icon::Plus => {
            p.line_segment([Pos2::new(c.x - s * 0.2, c.y), Pos2::new(c.x + s * 0.2, c.y)], st);
            p.line_segment([Pos2::new(c.x, c.y - s * 0.2), Pos2::new(c.x, c.y + s * 0.2)], st);
        }
        Icon::Back => {
            p.add(egui::Shape::line(
                vec![
                    Pos2::new(c.x + s * 0.13, c.y - s * 0.18),
                    Pos2::new(c.x - s * 0.11, c.y),
                    Pos2::new(c.x + s * 0.13, c.y + s * 0.18),
                ],
                st,
            ));
        }
        Icon::Check => {
            p.add(egui::Shape::line(
                vec![
                    Pos2::new(c.x - s * 0.2, c.y + s * 0.02),
                    Pos2::new(c.x - s * 0.05, c.y + s * 0.17),
                    Pos2::new(c.x + s * 0.21, c.y - s * 0.16),
                ],
                Stroke::new(2.0, color),
            ));
        }
        Icon::Warn => {
            p.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(c.x, c.y - s * 0.24),
                    Pos2::new(c.x - s * 0.24, c.y + s * 0.18),
                    Pos2::new(c.x + s * 0.24, c.y + s * 0.18),
                ],
                Color32::TRANSPARENT,
                st,
            ));
            p.line_segment(
                [Pos2::new(c.x, c.y - s * 0.05), Pos2::new(c.x, c.y + s * 0.06)],
                Stroke::new(1.8, color),
            );
            p.circle_filled(Pos2::new(c.x, c.y + s * 0.12), 1.2, color);
        }
        Icon::Note => {
            p.rect_stroke(Rect::from_center_size(c, Vec2::splat(s * 0.46)), Rounding::same(2.0), st);
            for i in 0..3 {
                let y = c.y - s * 0.1 + i as f32 * s * 0.1;
                p.line_segment(
                    [Pos2::new(c.x - s * 0.14, y), Pos2::new(c.x + s * 0.14, y)],
                    Stroke::new(1.2, set_alpha(color, 0.7)),
                );
            }
        }
        Icon::Clock => {
            p.add(egui::Shape::circle_stroke(c, s * 0.24, st));
            p.line_segment([c, Pos2::new(c.x, c.y - s * 0.13)], st);
            p.line_segment([c, Pos2::new(c.x + s * 0.1, c.y + s * 0.02)], st);
        }
        Icon::Journal => {
            p.rect_stroke(Rect::from_center_size(c, Vec2::new(s * 0.40, s * 0.46)), Rounding::same(2.0), st);
            p.line_segment([Pos2::new(c.x - s * 0.06, c.y - s * 0.23), Pos2::new(c.x - s * 0.06, c.y + s * 0.23)], st);
        }
        Icon::Gear => {
            p.add(egui::Shape::circle_stroke(c, s * 0.16, st));
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0;
                let p1 = Pos2::new(c.x + a.cos() * s * 0.22, c.y + a.sin() * s * 0.22);
                let p2 = Pos2::new(c.x + a.cos() * s * 0.30, c.y + a.sin() * s * 0.30);
                p.line_segment([p1, p2], st);
            }
        }
    }
}

static CW: RwLock<f32> = RwLock::new(360.0);
pub fn set_cw(w: f32) {
    if let Ok(mut x) = CW.write() {
        *x = w.max(200.0);
    }
}
pub fn cw(ui: &Ui) -> f32 {
    let g = *CW.read().unwrap_or_else(|e| e.into_inner());
    ui.available_width().min(g)
}
/// 给单个页面铺底（转场时两页叠在一起，必须各自不透明）
pub fn paint_page_bg(ui: &Ui, rect: Rect) {
    let p = pal();
    let pt = ui.painter();
    let mut m = egui::Mesh::default();
    m.colored_vertex(rect.left_top(), p.bg1);
    m.colored_vertex(rect.right_top(), p.bg1);
    m.colored_vertex(rect.right_bottom(), p.bg0);
    m.colored_vertex(rect.left_bottom(), p.bg0);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    pt.add(egui::Shape::mesh(m));

    let h = 300.0;
    let mut g = egui::Mesh::default();
    g.colored_vertex(rect.left_top(), set_alpha(p.cyan, if p.dark { 0.11 } else { 0.10 }));
    g.colored_vertex(rect.right_top(), set_alpha(p.cyan, if p.dark { 0.11 } else { 0.10 }));
    g.colored_vertex(Pos2::new(rect.right(), rect.top() + h), set_alpha(p.cyan, 0.0));
    g.colored_vertex(Pos2::new(rect.left(), rect.top() + h), set_alpha(p.cyan, 0.0));
    g.add_triangle(0, 1, 2);
    g.add_triangle(0, 2, 3);
    pt.add(egui::Shape::mesh(g));
}