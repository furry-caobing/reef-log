//! 外观设置：预设 / 自定义 / 天亮天黑
use crate::app::{App, View};
use crate::theme::{self, PRESETS};
use crate::widgets::*;
use crate::theme::*;
use egui::{Align2, Color32, Pos2, Rect, Sense, Stroke, Vec2};

impl App {
    pub fn view_theme(&mut self, ui: &mut egui::Ui) {
        if back_bar(ui, "外观") {
            self.go(ui.ctx(), View::Tabs);
            self.tab = crate::app::Tab::More;
            return;
        }
        ui.add_space(6.0);

        // 预览
        let w = crate::theme::cw(ui);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 84.0), Sense::hover());
        let p = ui.painter().clone();
        let dark = self.store.theme.is_dark(hour_now());
        let pv = self.store.theme.palette(hour_now());
        p.rect_filled(rect, egui::Rounding::same(16.0), pv.bg0);
        p.rect_filled(Rect::from_min_size(rect.min + Vec2::new(14.0, 14.0), Vec2::new(rect.width() - 28.0, 24.0)), egui::Rounding::same(10.0), pv.card);
        p.rect_filled(Rect::from_min_size(rect.min + Vec2::new(14.0, 44.0), Vec2::new((rect.width() - 42.0) / 2.0, 26.0)), egui::Rounding::same(10.0), pv.card);
        p.rect_filled(Rect::from_min_size(rect.min + Vec2::new(14.0 + (rect.width() - 42.0) / 2.0 + 14.0, 44.0), Vec2::new((rect.width() - 42.0) / 2.0, 26.0)), egui::Rounding::same(10.0), pv.card);
        p.circle_filled(Pos2::new(rect.left() + 26.0, rect.top() + 26.0), 5.0, pv.cyan);
        p.text(Pos2::new(rect.right() - 16.0, rect.top() + 26.0), Align2::RIGHT_CENTER, if dark { "天黑" } else { "天亮" }, txt(9.5), pv.muted);

        section(ui, "预设配色", Some("每个预设都有天亮/天黑两套"));
        let mut pick: Option<usize> = None;
        for (i, (name, ad, _, al, _)) in PRESETS.iter().enumerate() {
            let sel = self.store.theme.preset == i;
            let (rect, resp) = shell(ui, 54.0, Sense::click(), if sel { set_alpha(CYAN(), 0.08) } else { CARD() }, if sel { set_alpha(CYAN(), 0.4) } else { LINE() }, 12.0);
            let p = ui.painter().clone();
            p.circle_filled(Pos2::new(rect.left() + 20.0, rect.center().y), 7.0, Color32::from_rgb(ad.0, ad.1, ad.2));
            p.circle_filled(Pos2::new(rect.left() + 38.0, rect.center().y), 7.0, Color32::from_rgb(al.0, al.1, al.2));
            p.text(Pos2::new(rect.left() + 58.0, rect.center().y), Align2::LEFT_CENTER, *name, txt(12.0), TEXT());
            if sel {
                p.text(Pos2::new(rect.right() - 16.0, rect.center().y), Align2::RIGHT_CENTER, "选中", txt(9.5), CYAN());
            }
            if resp.clicked() {
                pick = Some(i);
            }
            ui.add_space(6.0);
        }
        // 自定义
        {
            let sel = self.store.theme.preset >= PRESETS.len();
            let (rect, resp) = shell(ui, 54.0, Sense::click(), if sel { set_alpha(VIOLET(), 0.08) } else { CARD() }, if sel { set_alpha(VIOLET(), 0.4) } else { LINE() }, 12.0);
            let p = ui.painter().clone();
            let (r, g, b) = theme::hsv(self.store.theme.hue, 0.72, 0.9);
            p.circle_filled(Pos2::new(rect.left() + 20.0, rect.center().y), 7.0, Color32::from_rgb(r, g, b));
            p.text(Pos2::new(rect.left() + 38.0, rect.center().y), Align2::LEFT_CENTER, "自定义色相", txt(12.0), TEXT());
            p.text(Pos2::new(rect.right() - 16.0, rect.center().y), Align2::RIGHT_CENTER, format!("{:.0}°", self.store.theme.hue), num(10.0), MUTED());
            if resp.clicked() {
                pick = Some(PRESETS.len());
            }
            ui.add_space(6.0);
        }
        if let Some(i) = pick {
            self.store.theme.preset = i;
        }
        if self.store.theme.preset >= PRESETS.len() {
            let mut hue = self.store.theme.hue;
            let (h1, _t1) = slider_row(ui, "色相", &mut hue, 0.0, 360.0, 1.0, VIOLET(), |x| format!("{:.0}°", x));
            if h1 {
                self.store.theme.hue = hue;
            }
        }

        section(ui, "显示模式", None);
        let seg = ["自动", "天亮", "天黑"];
        if let Some(i) = segmented(ui, &seg, self.store.theme.mode as usize, CYAN()) {
            self.store.theme.mode = i as u8;
        }
        ui.add_space(6.0);

        if self.store.theme.mode == 0 {
            if let Some(i) = segmented(ui, &["按时间", "按系统"], self.store.theme.auto_by as usize, CYAN()) {
                self.store.theme.auto_by = i as u8;
            }
            if self.store.theme.auto_by == 0 {
                note(ui, "当前固件拿不到系统的深浅色设置，这一项先按「天黑」处理。用「按时间」更可靠。");
            } else {
                ui.add_space(4.0);
                let mut d = self.store.theme.day;
                let (h2, _t2) = slider_row(ui, "天亮时刻", &mut d, 4.0, 12.0, 0.25, AMBER(), hm);
                if h2 {
                    self.store.theme.day = d;
                }
                let mut n = self.store.theme.night;
                let (h3, _t3) = slider_row(ui, "天黑时刻", &mut n, 15.0, 23.0, 0.25, VIOLET(), hm);
                if h3 {
                    self.store.theme.night = n;
                }
                let cur = if dark { "天黑" } else { "天亮" };
                note(ui, &format!("现在这个钟点会被判为「{}」模式。改完立刻生效，不用重启。", cur));
            }
        }

        ui.add_space(12.0);
        note(ui, "配色会随天亮/天黑自动切换：白天用浅色底，夜里用深色底，两套都保证同一个主色。");
    }
}

fn hm(h: f32) -> String {
    let hh = h.floor() as i32;
    let mm = ((h - h.floor()) * 60.0).round() as i32;
    format!("{:02}:{:02}", hh, mm.min(59))
}

pub fn hour_now() -> f32 {
    let n = chrono::Local::now();
    use chrono::Timelike;
    n.hour() as f32 + n.minute() as f32 / 60.0
}

fn note(ui: &mut egui::Ui, s: &str) {
    ui.add_space(4.0);
    let w = crate::theme::cw(ui);
    let p = ui.painter();
    let g = wrap(p, s, txt(10.0), MUTED(), w - 20.0);
    let h = g.size().y + 18.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, egui::Rounding::same(10.0), SUNKEN());
    p.galley(Pos2::new(rect.left() + 10.0, rect.top() + 9.0), g, MUTED());
}
