//! 通用绘制组件
use egui::Color32;
use crate::theme::*;
use egui::text::LayoutJob;
use egui::{Align2, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};

pub fn wrap(p: &egui::Painter, text: &str, font: egui::FontId, color: Color32, width: f32) -> std::sync::Arc<egui::Galley> {
    let job = LayoutJob::simple(text.to_string(), font, color, width);
    p.layout_job(job)
}

/// 卡片外框：返回内部矩形
pub fn shell(ui: &mut Ui, h: f32, sense: Sense, fill_c: Color32, border: Color32, radius: f32) -> (Rect, Response) {
    let w = crate::theme::cw(ui);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), sense);
    let p = ui.painter();
    p.rect_filled(rect, egui::Rounding::same(radius), fill_c);
    p.rect_stroke(rect, egui::Rounding::same(radius), Stroke::new(1.0, border));
    (rect, resp)
}

pub fn section(ui: &mut Ui, title: &str, right: Option<&str>) {
    ui.add_space(14.0);
    let w = crate::theme::cw(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 20.0), Sense::hover());
    let p = ui.painter();
    p.text(
        Pos2::new(rect.left(), rect.center().y),
        Align2::LEFT_CENTER,
        title,
        txt(13.0),
        TEXT(),
    );
    // 左侧青色竖条
    p.rect_filled(
        Rect::from_min_size(Pos2::new(rect.left() - 8.0, rect.center().y - 6.0), Vec2::new(2.5, 12.0)),
        egui::Rounding::same(1.5),
        CYAN(),
    );
    if let Some(r) = right {
        p.text(
            Pos2::new(rect.right(), rect.center().y),
            Align2::RIGHT_CENTER,
            r,
            txt(10.5),
            MUTED(),
        );
    }
    ui.add_space(4.0);
}

/// 自定义滑杆
pub fn slider(
    ui: &mut Ui,
    label: &str,
    v: &mut f32,
    min: f32,
    max: f32,
    color: Color32,
    fmt: impl Fn(f32) -> String,
) -> bool {
    let w = crate::theme::cw(ui);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 40.0), Sense::click_and_drag());
    let p = ui.painter();
    let hover = ui.ctx().animate_bool(resp.id, resp.hovered() || resp.dragged());

    p.text(Pos2::new(rect.left(), rect.top() + 8.0), Align2::LEFT_CENTER, label, txt(11.5), DIM());
    p.text(
        Pos2::new(rect.right(), rect.top() + 8.0),
        Align2::RIGHT_CENTER,
        fmt(*v),
        num(13.0),
        if hover > 0.5 { color } else { TEXT() },
    );

    let track = Rect::from_min_max(
        Pos2::new(rect.left(), rect.bottom() - 12.0),
        Pos2::new(rect.right(), rect.bottom() - 6.0),
    );
    p.rect_filled(track, egui::Rounding::same(3.0), TRACK());
    let t = ((*v - min) / (max - min)).clamp(0.0, 1.0);
    let hx = track.left() + track.width() * t;
    if t > 0.001 {
        p.rect_filled(
            Rect::from_min_max(track.min, Pos2::new(hx, track.max.y)),
            egui::Rounding::same(3.0),
            set_alpha(color, 0.9),
        );
    }
    p.circle_filled(Pos2::new(hx, track.center().y), 7.0, color);
    p.circle_filled(Pos2::new(hx, track.center().y), 3.0, BG0());
    if hover > 0.01 {
        p.circle_filled(Pos2::new(hx, track.center().y), 11.0, set_alpha(color, 0.18 * hover));
    }

    if resp.dragged() {
        if let Some(pos) = ui.ctx().pointer_interact_pos() {
            let nt = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0);
            *v = min + (max - min) * nt;
            return true;
        }
    }
    false
}

/// 分段选择器
pub fn segmented(ui: &mut Ui, labels: &[&str], sel: usize, color: Color32) -> Option<usize> {
    let w = crate::theme::cw(ui);
    let h = 34.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, egui::Rounding::same(10.0), SEG());
    let n = labels.len().max(1);
    let cw = (rect.width() - 6.0) / n as f32;
    let mut hit = None;
    for i in 0..n {
        let cr = Rect::from_min_size(
            Pos2::new(rect.left() + 3.0 + cw * i as f32, rect.top() + 3.0),
            Vec2::new(cw, h - 6.0),
        );
        let r = ui.interact(cr, ui.id().with(("seg", i, labels[i])), Sense::click());
        if r.clicked() {
            hit = Some(i);
        }
        if i == sel {
            p.rect_filled(cr, egui::Rounding::same(8.0), set_alpha(color, 0.16));
            p.rect_stroke(cr, egui::Rounding::same(8.0), Stroke::new(1.0, set_alpha(color, 0.45)));
        }
        p.text(
            cr.center(),
            Align2::CENTER_CENTER,
            labels[i],
            txt(11.0),
            if i == sel { color } else { MUTED() },
        );
    }
    hit
}

/// 小标签按钮
pub fn pill(ui: &mut Ui, text: &str, on: bool, color: Color32) -> bool {
    let galley = ui.painter().layout_no_wrap(text.to_string(), txt(11.0), color);
    let pad = Vec2::new(8.0, 4.5);
    let size = galley.size() + pad * 2.0;
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let c = if on { color } else { MUTED() };
    p.rect_filled(rect, egui::Rounding::same(rect.height() / 2.0), if on { set_alpha(color, 0.16) } else { CARD3() });
    if on {
        p.rect_stroke(rect, egui::Rounding::same(rect.height() / 2.0), Stroke::new(1.0, set_alpha(color, 0.5)));
    }
    p.galley(rect.min + pad, galley, c);
    resp.clicked()
}

/// 主按钮
pub fn button(ui: &mut Ui, text: &str, color: Color32, h: f32) -> bool {
    let w = crate::theme::cw(ui);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let p = ui.painter();
    let hover = ui.ctx().animate_bool(resp.id, resp.hovered());
    let fill_c = if resp.hovered() { set_alpha(color, 0.26) } else { set_alpha(color, 0.15) };
    p.rect_filled(rect, egui::Rounding::same(12.0), fill_c);
    p.rect_stroke(rect, egui::Rounding::same(12.0), Stroke::new(1.0, set_alpha(color, 0.45 + 0.3 * hover)));
    p.text(rect.center(), Align2::CENTER_CENTER, text, txt(12.5), color);
    resp.clicked()
}

/// 幽灵按钮（描边）
pub fn ghost(ui: &mut Ui, text: &str, color: Color32, h: f32) -> bool {
    let w = crate::theme::cw(ui);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let p = ui.painter();
    p.rect_stroke(rect, egui::Rounding::same(10.0), Stroke::new(1.0, LINE2()));
    p.text(rect.center(), Align2::CENTER_CENTER, text, txt(11.5), color);
    resp.clicked()
}

/// 取整到指定小数位的步进
pub fn step_for(dec: usize) -> f32 {
    match dec {
        0 => 1.0,
        1 => 0.1,
        2 => 0.01,
        3 => 0.001,
        _ => 0.0001,
    }
}

pub fn fmt_num(v: f32, dec: usize) -> String {
    format!("{:.*}", dec, v)
}

/// 通用顶部返回栏
pub fn back_bar(ui: &mut Ui, title: &str) -> bool {
    let w = crate::theme::cw(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 40.0), Sense::hover());
    let btn = Rect::from_min_size(rect.min, Vec2::new(40.0, 40.0));
    let r = ui.interact(btn, ui.id().with("back"), Sense::click());
    let p = ui.painter();
    icon(p, btn, Icon::Back, if r.hovered() { CYAN() } else { DIM() }, false);
    p.text(
        Pos2::new(rect.left() + 42.0, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        txt(14.0),
        TEXT(),
    );
    r.clicked()
}

/// 进度动画
pub fn anim(ui: &Ui, id: impl std::hash::Hash, target: f32, t: f32) -> f32 {
    ui.ctx().animate_value_with_time(egui::Id::new(id), target, t)
}

/// 顶部渐变分割线
pub fn hairline(ui: &mut Ui) {
    let w = crate::theme::cw(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 10.0), Sense::hover());
    let p = ui.painter();
    p.line_segment(
        [Pos2::new(rect.left(), rect.center().y), Pos2::new(rect.right(), rect.center().y)],
        Stroke::new(1.0, LINE()),
    );
}

/// 输入行：安卓上点一下弹原生输入框（返回 true 表示要弹框），桌面内联编辑
pub fn input_row(ui: &mut Ui, label: &str, val: &mut String, hint: &str, numeric: bool) -> bool {
    let w = crate::theme::cw(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 56.0), Sense::hover());
    let p = ui.painter().clone();
    p.rect_filled(rect, egui::Rounding::same(12.0), CARD());
    p.rect_stroke(rect, egui::Rounding::same(12.0), Stroke::new(1.0, LINE()));
    p.text(Pos2::new(rect.left() + 12.0, rect.top() + 13.0), Align2::LEFT_CENTER, label, txt(9.5), MUTED());

    #[cfg(target_os = "android")]
    {
        let resp = ui.interact(rect, ui.id().with(("inp", label)), Sense::click());
        let shown = if val.is_empty() { hint } else { val.as_str() };
        p.text(
            Pos2::new(rect.left() + 12.0, rect.top() + 36.0),
            Align2::LEFT_CENTER,
            if numeric { shown } else { val.as_str() },
            if numeric { num(15.0) } else { txt(12.5) },
            if val.is_empty() { MUTED() } else { TEXT() },
        );
        p.text(Pos2::new(rect.right() - 14.0, rect.center().y), Align2::RIGHT_CENTER, "输入", txt(9.5), MUTED());
        ui.add_space(6.0);
        resp.clicked()
    }
    #[cfg(not(target_os = "android"))]
    {
        let mut child = ui.child_ui(
            Rect::from_min_max(
                Pos2::new(rect.left() + 12.0, rect.top() + 22.0),
                Pos2::new(rect.right() - 8.0, rect.bottom() - 5.0),
            ),
            egui::Layout::top_down(egui::Align::LEFT),
        );
        child.add(
            egui::TextEdit::singleline(val)
                .font(egui::FontId::proportional(12.5))
                .desired_width(f32::INFINITY)
                .hint_text(hint)
                .frame(false),
        );
        ui.add_space(6.0);
        false
    }
}
/// 无拖动数值行：条只做展示，靠 − / + 调整。这样任何位置都能上下滑页面。
pub fn level_row(
    ui: &mut Ui,
    label: &str,
    v: &mut f32,
    min: f32,
    max: f32,
    color: Color32,
    fmt: impl Fn(f32) -> String,
) -> bool {
    let w = crate::theme::cw(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 48.0), Sense::hover());
    let p = ui.painter().clone();
    p.text(Pos2::new(rect.left() + 2.0, rect.top() + 13.0), Align2::LEFT_CENTER, label, txt(11.5), DIM());
    p.text(Pos2::new(rect.right() - 76.0, rect.top() + 13.0), Align2::RIGHT_CENTER, fmt(*v), num(13.0), TEXT());

    let track = Rect::from_min_size(
        Pos2::new(rect.left() + 2.0, rect.top() + 28.0),
        Vec2::new(rect.width() - 76.0, 6.0),
    );
    p.rect_filled(track, egui::Rounding::same(3.0), TRACK());
    let t = ((*v - min) / (max - min)).clamp(0.0, 1.0);
    if t > 0.001 {
        p.rect_filled(
            Rect::from_min_max(track.min, Pos2::new(track.left() + track.width() * t, track.max.y)),
            egui::Rounding::same(3.0),
            color,
        );
    }

    let minus = Rect::from_min_size(Pos2::new(rect.right() - 70.0, rect.top() + 6.0), Vec2::new(32.0, 32.0));
    let plus = Rect::from_min_size(Pos2::new(rect.right() - 34.0, rect.top() + 6.0), Vec2::new(32.0, 32.0));
    let rm = ui.interact(minus, ui.id().with((label, "lm")), Sense::click());
    let rp = ui.interact(plus, ui.id().with((label, "lp")), Sense::click());
    p.text(minus.center(), Align2::CENTER_CENTER, "−", txt(16.0), if rm.hovered() { CYAN() } else { MUTED() });
    p.text(plus.center(), Align2::CENTER_CENTER, "+", txt(16.0), if rp.hovered() { CYAN() } else { MUTED() });
    ui.add_space(4.0);

    let step = ((max - min) / 20.0).max(0.01);
    let mut changed = false;
    if rm.clicked() {
        *v = (*v - step).max(min);
        changed = true;
    }
    if rp.clicked() {
        *v = (*v + step).min(max);
        changed = true;
    }
    changed
}
/// 滑块 + 数字：滑轨可拖（细调），右侧数值点一下弹输入框
pub fn slider_row(
    ui: &mut Ui,
    label: &str,
    v: &mut f32,
    min: f32,
    max: f32,
    step: f32,
    color: Color32,
    fmt: impl Fn(f32) -> String,
) -> (bool, bool) {
    let w = crate::theme::cw(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 56.0), Sense::hover());
    let p = ui.painter().clone();
    p.text(Pos2::new(rect.left() + 2.0, rect.top() + 14.0), Align2::LEFT_CENTER, label, txt(11.5), DIM());

    let val_rect = Rect::from_min_size(Pos2::new(rect.right() - 86.0, rect.top() + 2.0), Vec2::new(84.0, 26.0));
    let vr = ui.interact(val_rect, ui.id().with((label, "sv")), Sense::click());
    p.text(
        val_rect.center(),
        Align2::CENTER_CENTER,
        fmt(*v),
        num(13.5),
        if vr.hovered() { CYAN() } else { TEXT() },
    );

    let track = Rect::from_min_size(Pos2::new(rect.left() + 2.0, rect.top() + 34.0), Vec2::new(rect.width() - 92.0, 16.0));
    let ty = track.center().y;
    p.rect_filled(
        Rect::from_min_max(Pos2::new(track.left(), ty - 3.0), Pos2::new(track.right(), ty + 3.0)),
        egui::Rounding::same(3.0),
        TRACK(),
    );
    let t = ((*v - min) / (max - min)).clamp(0.0, 1.0);
    let hx = track.left() + track.width() * t;
    p.rect_filled(
        Rect::from_min_max(Pos2::new(track.left(), ty - 3.0), Pos2::new(hx, ty + 3.0)),
        egui::Rounding::same(3.0),
        color,
    );
    p.circle_filled(Pos2::new(hx, ty), 7.0, color);
    p.circle_filled(Pos2::new(hx, ty), 3.0, BG0());

    let tr = ui.interact(track, ui.id().with((label, "st")), Sense::click_and_drag());
    let mut changed = false;
    if tr.dragged() || tr.clicked() {
        if let Some(pos) = ui.ctx().pointer_interact_pos() {
            let nt = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0);
            let raw = min + (max - min) * nt;
            let nv = ((raw / step).round() * step).clamp(min, max);
            if (nv - *v).abs() > step * 0.1 {
                *v = nv;
                changed = true;
            }
        }
    }
    ui.add_space(2.0);
    (changed, vr.clicked())
}