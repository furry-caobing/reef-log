//! 悬浮液态玻璃底栏
use crate::app::{App, Tab, View};
use crate::theme::*;
use egui::{Color32, Id, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

pub fn safe_top() -> f32 {
    if cfg!(target_os = "android") {
        30.0
    } else {
        0.0
    }
}
pub fn safe_bottom() -> f32 {
    if cfg!(target_os = "android") {
        12.0
    } else {
        0.0
    }
}

impl App {
    pub fn nav_glass(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let r = ui.max_rect();
        let p = ui.painter();

        let h = 58.0;
        let pad = 16.0;
        let pill = Rect::from_min_size(
            Pos2::new(r.left() + pad, r.top() + 4.0),
            Vec2::new(r.width() - pad * 2.0, h),
        );
        let resp = ui.interact(pill, Id::new("glassbar"), Sense::click_and_drag());

        let now = ctx.input(|i| i.time);
        if resp.is_pointer_button_down_on() {
            if self.press_t.is_none() {
                self.press_t = Some(now);
            }
            if let Some(t) = self.press_t {
                if (now - t) > 0.28 {
                    self.glass_drag = true;
                }
            }
        } else {
            self.press_t = None;
            self.glass_drag = false;
        }
        let hot = self.glass_drag;
        let scale = ctx.animate_value_with_time(Id::new("glass_scale"), if hot { 1.045 } else { 1.0 }, 0.20);
        let lift = ctx.animate_value_with_time(Id::new("glass_lift"), if hot { -3.0 } else { 0.0 }, 0.20);

        let pr = Rect::from_center_size(pill.center() + Vec2::new(0.0, lift), pill.size() * scale);

        // 投影
        for i in 0..3 {
            let k = 1.0 - i as f32 * 0.25;
            p.rect_filled(
                pr.translate(Vec2::new(0.0, 4.0 + i as f32 * 3.0)).expand(2.0 + i as f32 * 3.0),
                Rounding::same(31.0),
                set_alpha(BG0(), 0.22 * k),
            );
        }
        // 玻璃本体
// 半透明玻璃本体：后面的内容能隐约透出来
        let base = if pal().dark {
            Color32::from_rgba_unmultiplied(10, 15, 22, 200)
        } else {
            Color32::from_rgba_unmultiplied(252, 253, 255, 205)
        };
        p.rect_filled(pr, Rounding::same(31.0), base);
        // 跟手光斑：长按拖动时，玻璃被"搅动"的那块更亮
        if hot {
            if let Some(pos) = ctx.pointer_interact_pos() {
                for i in 0..3 {
                    let rr = 46.0 - i as f32 * 12.0;
                    p.rect_filled(
                        Rect::from_center_size(Pos2::new(pos.x, pr.center().y), Vec2::new(rr * 2.0, pr.height() - 8.0)),
                        Rounding::same(26.0),
                        set_alpha(TEXT(), 0.05 + i as f32 * 0.03),
                    );
                }
            }
        }
        // 外圈微光
        p.rect_stroke(pr.expand(1.0), Rounding::same(32.0), Stroke::new(1.0, set_alpha(CYAN(), 0.22)));
        p.rect_stroke(pr, Rounding::same(31.0), Stroke::new(1.0, set_alpha(TEXT(), 0.18)));
        // 顶部高光 + 底部内阴影
        p.line_segment(
            [Pos2::new(pr.left() + 26.0, pr.top() + 1.0), Pos2::new(pr.right() - 26.0, pr.top() + 1.0)],
            Stroke::new(1.0, set_alpha(TEXT(), 0.10)),
        );
        p.line_segment(
            [Pos2::new(pr.left() + 30.0, pr.bottom() - 1.0), Pos2::new(pr.right() - 30.0, pr.bottom() - 1.0)],
            Stroke::new(1.0, set_alpha(CYAN(), 0.10)),
        );

        let n = 5.0;
        let cw = pr.width() / n;
        let tabs = Tab::all();
        let mut hit: Option<Tab> = None;

        // 长按拖动高亮
        let mut hover_idx: Option<usize> = None;
        if hot {
            if let Some(pos) = ctx.pointer_interact_pos() {
                let i = (((pos.x - pr.left()) / cw) as i32).clamp(0, 4) as usize;
                hover_idx = Some(i);
                if resp.dragged() || resp.is_pointer_button_down_on() {
                    p.rect_filled(
                        Rect::from_min_size(Pos2::new(pr.left() + cw * i as f32 + 6.0, pr.top() + 4.0), Vec2::new(cw - 12.0, pr.height() - 8.0)),
                        Rounding::same(26.0),
                        set_alpha(CYAN(), 0.10),
                    );
                }
            }
        }

        for (i, t) in tabs.iter().enumerate() {
            let cr = Rect::from_min_size(
                Pos2::new(pr.left() + cw * i as f32, pr.top()),
                Vec2::new(cw, pr.height()),
            );
            let active = self.tab == *t && self.view == View::Tabs;
            if active {
                let ind = Rect::from_center_size(cr.center(), Vec2::new(cw - 16.0, pr.height() - 12.0));
                p.rect_filled(ind, Rounding::same(24.0), set_alpha(CYAN(), 0.20));
                p.rect_stroke(ind, Rounding::same(24.0), Stroke::new(1.0, set_alpha(CYAN(), 0.38)));
                p.circle_filled(
                    Pos2::new(cr.center().x, cr.top() + 9.0),
                    2.2,
                    CYAN(),
                );
            }
            let c = if active {
                CYAN()
            } else if resp.hovered() {
                TEXT()
            } else {
                MUTED()
            };
            let ir = Rect::from_center_size(
                Pos2::new(cr.center().x, cr.center().y - 7.0),
                Vec2::splat(21.0 * (0.96 + 0.06 * scale)),
            );
            icon(p, ir, t.icon(), c, active);
            p.text(
                Pos2::new(cr.center().x, cr.center().y + 15.0),
                egui::Align2::CENTER_CENTER,
                t.label(),
                txt(9.5),
                c,
            );
        }

        // 命中
        if resp.clicked() {
            if let Some(pos) = ctx.pointer_interact_pos() {
                let i = (((pos.x - pr.left()) / cw) as i32).clamp(0, 4) as usize;
                hit = Some(tabs[i]);
            }
        }
        if hot {
            if let Some(i) = hover_idx {
                if resp.drag_stopped() || !resp.is_pointer_button_down_on() {
                    hit = Some(tabs[i]);
                }
            }
        }
        // 松手时按位置切换
        if resp.drag_stopped() {
            if let Some(pos) = ctx.pointer_interact_pos() {
                let i = (((pos.x - pr.left()) / cw) as i32).clamp(0, 4) as usize;
                hit = Some(tabs[i]);
            }
        }
        if let Some(t) = hit {
            self.set_tab(ctx, t);
        }
    }
}

impl App {
    pub fn slide_dx(&self, ctx: &egui::Context) -> f32 {
        let t = (ctx.input(|i| i.time) - self.t0) as f32;
        if t >= 0.28 {
            return 0.0;
        }
        ctx.request_repaint();
        let k = 1.0 - (t / 0.28).clamp(0.0, 1.0);
        let dir = if self.back_dir { -1.0 } else { 1.0 };
        dir * 150.0 * k * k
    }
}
impl App {
    /// 底栏作为浮层盖在内容之上，这样半透明才透得出下面的东西
    pub fn nav_overlay(&mut self, ctx: &egui::Context) {
        let screen = ctx.screen_rect();
        let area_h = 74.0 + safe_bottom();
        egui::Area::new(egui::Id::new("nav_area"))
            .fixed_pos(egui::pos2(screen.left(), screen.bottom() - area_h))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_min_size(egui::vec2(screen.width(), area_h));
                self.nav_glass(ui, ctx);
            });
    }
}