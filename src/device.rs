//! 设备页：光照与造浪
use egui::Color32;
use crate::app::{App, View};
use crate::model::*;
use crate::theme::*;
use crate::widgets::*;
use egui::{Align2, Pos2, Rect, Sense, Stroke, Ui, Vec2};

fn hm(h: f32) -> String {
    let hh = (h.floor() as i32).rem_euclid(24);
    let mm = ((h - h.floor()) * 60.0).round() as i32;
    format!("{:02}:{:02}", hh, if mm >= 60 { 59 } else { mm })
}

fn intensity(h: f32, on: f32, off: f32, ramp: f32) -> f32 {
    let t = if off > on { h } else { if h < 12.0 { h + 24.0 } else { h } };
    if t < on || t > off {
        return 0.0;
    }
    let up = (t - on).min(ramp);
    let down = (off - t).min(ramp);
    let k = if ramp <= 0.01 { 1.0 } else { (up / ramp).min(down / ramp).clamp(0.0, 1.0) };
    k
}

impl App {
    pub fn view_device(&mut self, ui: &mut Ui) {
        self.top_bar(ui);
        ui.add_space(4.0);
        let w = crate::theme::cw(ui);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 36.0), Sense::hover());
        ui.painter().text(
            Pos2::new(rect.left(), rect.center().y),
            Align2::LEFT_CENTER,
            "设备与光照",
            txt(16.0),
            TEXT(),
        );

        let mut light = self.store.tank().light.clone();
        let phase_now = self.store.tank().phase();

        // ---------------- 光照 ----------------
        let dn = self.store.tank().devices.len();
        let (r0, resp0) = shell(ui, 58.0, Sense::click(), CARD(), LINE(), 14.0);
        {
            let p = ui.painter().clone();
            p.text(Pos2::new(r0.left() + 16.0, r0.top() + 22.0), Align2::LEFT_CENTER, "我的设备", txt(12.5), TEXT());
            p.text(Pos2::new(r0.left() + 16.0, r0.top() + 41.0), Align2::LEFT_CENTER, format!("已记录 {} 台 · 点进去加灯 / 造浪 / 蛋分", dn), txt(9.5), MUTED());
            p.text(Pos2::new(r0.right() - 16.0, r0.center().y), Align2::RIGHT_CENTER, "›", txt(15.0), MUTED());
        }
        if resp0.clicked() {
            self.go(ui.ctx(), View::Devices);
        }
        ui.add_space(10.0);

        section(ui, "光照", Some(&light.fixture.clone()));
        let w = crate::theme::cw(ui);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 92.0), Sense::hover());
        let p = ui.painter().clone();
        p.rect_filled(rect, egui::Rounding::same(16.0), CARD());
        p.rect_stroke(rect, egui::Rounding::same(16.0), Stroke::new(1.0, LINE()));
        let pct = watts(light.ch);
        p.text(Pos2::new(rect.left() + 18.0, rect.top() + 26.0), Align2::LEFT_CENTER, format!("{:.0}%", pct), num_b(30.0), CYAN());
        p.text(Pos2::new(rect.left() + 22.0, rect.top() + 46.0), Align2::LEFT_CENTER, "整灯功率", txt(9.0), MUTED());
        p.text(
            Pos2::new(rect.left() + 110.0, rect.top() + 30.0),
            Align2::LEFT_CENTER,
            format!("{} → {}", hm(light.on_h), hm(light.off_h)),
            num(14.0),
            TEXT(),
        );
        p.text(Pos2::new(rect.left() + 110.0, rect.top() + 48.0), Align2::LEFT_CENTER, "每日时段", txt(9.0), MUTED());
        p.text(
            Pos2::new(rect.right() - 18.0, rect.top() + 30.0),
            Align2::RIGHT_CENTER,
            format!("{:.0}h", light.off_h - light.on_h),
            num(14.0),
            TEXT(),
        );
        p.text(Pos2::new(rect.right() - 18.0, rect.top() + 48.0), Align2::RIGHT_CENTER, "光照时长", txt(9.0), MUTED());
        p.text(
            Pos2::new(rect.left() + 18.0, rect.bottom() - 18.0),
            Align2::LEFT_CENTER,
            phase_now.desc(),
            txt(9.5),
            MUTED(),
        );

        ui.add_space(8.0);
        // 阶段预设
        egui::ScrollArea::horizontal().drag_to_scroll(false).id_source("ph").show(ui, |ui| {
            ui.horizontal(|ui| {
                for (ph, n) in [
                    (Phase::A, "A 养水"),
                    (Phase::B, "B 藻相"),
                    (Phase::C, "C 软体"),
                    (Phase::D, "D LPS"),
                    (Phase::E, "E 稳定"),
                ] {
                    if pill(ui, n, light.ch == ph.channels(), VIOLET()) {
                        light.ch = ph.channels();
                        light.on_h = 11.0;
                        light.off_h = 23.0;
                    }
                }
            });
        });
        ui.add_space(6.0);

        for i in 0..6 {
            let mut v = light.ch[i] as f32;
            let col = match i {
                0 => Color32::from_rgb(230, 236, 244),
                1 => Color32::from_rgb(90, 190, 255),
                2 => Color32::from_rgb(70, 110, 255),
                3 => VIOLET(),
                4 => AMBER(),
                _ => GREEN(),
            };
            let (ch_changed, ch_tap) = slider_row(ui, CH_NAMES[i], &mut v, 0.0, 100.0, 1.0, col, |x| format!("{:.0}", x));
            if ch_tap {
                self.ask(crate::app::Target::Chan(i), CH_NAMES[i], &format!("{:.0}", v), true);
            }
            if ch_changed {
                light.ch[i] = v as u8;
            }
        }

        ui.add_space(8.0);
        let mut on = light.on_h;
        let (ch1, tp1) = slider_row(ui, "开灯", &mut on, 8.0, 18.0, 0.25, CYAN(), |x| hm(x));
        if ch1 {
            light.on_h = on;
            if light.off_h <= light.on_h + 3.0 {
                light.off_h = light.on_h + 3.0;
            }
        }
        let mut off = light.off_h;
        let (ch1, tp1) = slider_row(ui, "关灯", &mut off, 15.0, 26.0, 0.25, CYAN(), |x| hm(x));
        if ch1 {
            light.off_h = off.max(light.on_h + 3.0);
        }
        let mut ramp = light.ramp as f32;
        let (ch1, tp1) = slider_row(ui, "渐亮/渐暗", &mut ramp, 0.0, 180.0, 1.0, CYAN(), |x| format!("{:.0} 分", x));
        if ch1 {
            light.ramp = ramp as u32;
        }

        // 24h 曲线
        ui.add_space(8.0);
        let w = crate::theme::cw(ui);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 72.0), Sense::hover());
        let p = ui.painter().clone();
        p.rect_filled(rect, egui::Rounding::same(12.0), SUNKEN());
        let n = 48;
        let bw = (rect.width() - 16.0) / n as f32;
        let peak = (pct / 100.0).max(0.05);
        for i in 0..n {
            let h = i as f32 * 0.5;
            let k = intensity(h, light.on_h, light.off_h, light.ramp as f32 / 60.0);
            let hh = (rect.bottom() - 8.0 - (rect.height() - 20.0) * k * peak).max(rect.top() + 6.0);
            let x0 = rect.left() + 8.0 + bw * i as f32;
            let c = lerp_color(set_alpha(CYAN(), 0.25), CYAN(), k);
            p.rect_filled(
                Rect::from_min_max(Pos2::new(x0, hh), Pos2::new(x0 + bw - 1.0, rect.bottom() - 8.0)),
                egui::Rounding::same(1.5),
                c,
            );
        }
        for (h, lab) in [(0, "0"), (6, "6"), (12, "12"), (18, "18"), (24, "24")] {
            let x = rect.left() + 8.0 + (rect.width() - 16.0) * h as f32 / 24.0;
            p.text(Pos2::new(x, rect.bottom() - 4.0), Align2::CENTER_CENTER, lab, txt(7.5), MUTED());
        }

        // ---------------- 造浪 ----------------
        ui.add_space(4.0);
        let mut wave = self.store.tank().wave.clone();
        section(ui, "造浪", Some(&wave.model.clone()));

        let w = crate::theme::cw(ui);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 96.0), Sense::hover());
        let p = ui.painter().clone();
        p.rect_filled(rect, egui::Rounding::same(16.0), CARD());
        p.rect_stroke(rect, egui::Rounding::same(16.0), Stroke::new(1.0, LINE()));
        p.text(Pos2::new(rect.left() + 18.0, rect.top() + 28.0), Align2::LEFT_CENTER, format!("{}%", wave.speed), num_b(28.0), CYAN());
        p.text(Pos2::new(rect.left() + 22.0, rect.top() + 48.0), Align2::LEFT_CENTER, "功率", txt(9.0), MUTED());
        p.text(
            Pos2::new(rect.left() + 110.0, rect.top() + 30.0),
            Align2::LEFT_CENTER,
            wave.mode.label(),
            txt(13.0),
            TEXT(),
        );
        p.text(Pos2::new(rect.left() + 110.0, rect.top() + 48.0), Align2::LEFT_CENTER, "当前模式", txt(9.0), MUTED());
        p.text(
            Pos2::new(rect.right() - 18.0, rect.top() + 30.0),
            Align2::RIGHT_CENTER,
            format!("{}s", wave.period),
            num(14.0),
            TEXT(),
        );
        p.text(Pos2::new(rect.right() - 18.0, rect.top() + 48.0), Align2::RIGHT_CENTER, "周期", txt(9.0), MUTED());
        p.text(
            Pos2::new(rect.left() + 18.0, rect.bottom() - 18.0),
            Align2::LEFT_CENTER,
            wave.mode.hint(),
            txt(9.0),
            MUTED(),
        );

        ui.add_space(8.0);
        egui::ScrollArea::horizontal().drag_to_scroll(false).id_source("wm").show(ui, |ui| {
            ui.horizontal(|ui| {
                for m in WaveMode::all() {
                    if pill(ui, m.label(), wave.mode == m, CYAN()) {
                        wave.mode = m;
                    }
                }
            });
        });
        ui.add_space(6.0);
        let mut sp = wave.speed as f32;
        let (ch1, tp1) = slider_row(ui, "功率", &mut sp, 10.0, 100.0, 1.0, CYAN(), |x| format!("{:.0}%", x));
        if ch1 {
            wave.speed = sp as u8;
        }
        let mut per = wave.period as f32;
        let (ch1, tp1) = slider_row(ui, "脉冲周期", &mut per, 2.0, 20.0, 1.0, CYAN(), |x| format!("{:.0} 秒", x));
        if ch1 {
            wave.period = per as u32;
        }

        ui.add_space(8.0);
        let (rect, _) = shell(ui, 44.0, Sense::hover(), CARD(), LINE(), 12.0);
        let mut child = ui.child_ui(rect.shrink(12.0), egui::Layout::top_down(egui::Align::LEFT));
        child.add(
            egui::TextEdit::singleline(&mut wave.note)
                .font(egui::FontId::proportional(11.0))
                .desired_width(f32::INFINITY)
                .hint_text("摆放位置备注")
                .frame(false),
        );

        ui.add_space(8.0);
        let tip = "ALW-20 标称 10000 L/h 是零背压值，实际约六七成；100% 在 90L 属正常范围。泵体放水面下 10–15cm，沿长边、上扬 10–15°，让水绕缸转起来，而不是只把水面吹皱。";
        let p = ui.painter();
        let g = wrap(p, tip, txt(10.0), MUTED(), crate::theme::cw(ui) - 20.0);
        let ph = g.size().y + 20.0;
        let (r2, _) = ui.allocate_exact_size(Vec2::new(crate::theme::cw(ui), ph), Sense::hover());
        let p = ui.painter();
        p.rect_filled(r2, egui::Rounding::same(10.0), SUNKEN());
        p.galley(Pos2::new(r2.left() + 10.0, r2.top() + 10.0), g, MUTED());

        self.store.tank_mut().light = light;
        self.store.tank_mut().wave = wave;
    }
}
