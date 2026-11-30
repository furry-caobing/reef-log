//! 日历：选择某一天，全局回看/修改那天的数据
use crate::app::{App, View};
use crate::model::*;
use crate::theme::*;
use crate::widgets::*;
use chrono::{Datelike, Local, NaiveDate};
use egui::{Align2, Pos2, Rect, Sense, Stroke, Vec2};

impl App {
    pub fn view_calendar(&mut self, ui: &mut egui::Ui) {
        let tank = self.store.tank().clone();
        if back_bar(ui, "日历") {
            self.go(ui.ctx(), View::Tabs);
            self.tab = crate::app::Tab::Overview;
            return;
        }
        ui.add_space(6.0);

        let (y, m) = self.cal_month;
        let w = crate::theme::cw(ui);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 46.0), Sense::hover());
        let p = ui.painter().clone();
        let prev = Rect::from_min_size(Pos2::new(rect.left(), rect.top() + 6.0), Vec2::new(40.0, 34.0));
        let next = Rect::from_min_size(Pos2::new(rect.right() - 40.0, rect.top() + 6.0), Vec2::new(40.0, 34.0));
        let rp = ui.interact(prev, egui::Id::new("cal_prev"), Sense::click());
        let rn = ui.interact(next, egui::Id::new("cal_next"), Sense::click());
        p.text(prev.center(), Align2::CENTER_CENTER, "‹", txt(18.0), if rp.hovered() { CYAN() } else { DIM() });
        p.text(next.center(), Align2::CENTER_CENTER, "›", txt(18.0), if rn.hovered() { CYAN() } else { DIM() });
        p.text(
            Pos2::new(rect.center().x, rect.center().y),
            Align2::CENTER_CENTER,
            format!("{} 年 {} 月", y, m),
            txt(14.0),
            TEXT(),
        );
        if rp.clicked() {
            self.cal_month = if m == 1 { (y - 1, 12) } else { (y, m - 1) };
        }
        if rn.clicked() {
            self.cal_month = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
        }

        // 星期表头
        let wd = ["一", "二", "三", "四", "五", "六", "日"];
        let cw = w / 7.0;
        ui.add_space(6.0);
        let (hr, _) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::hover());
        let p = ui.painter().clone();
        for (i, d) in wd.iter().enumerate() {
            p.text(
                Pos2::new(hr.left() + cw * i as f32 + cw / 2.0, hr.center().y),
                Align2::CENTER_CENTER,
                *d,
                txt(10.0),
                MUTED(),
            );
        }

        let first = NaiveDate::from_ymd_opt(y, m, 1).unwrap();
        let offset = first.weekday().num_days_from_monday() as i32;
        let days_in = if m == 12 {
            NaiveDate::from_ymd_opt(y + 1, 1, 1).unwrap()
        } else {
            NaiveDate::from_ymd_opt(y, m + 1, 1).unwrap()
        }
        .signed_duration_since(first)
        .num_days() as i32;
        let rows = ((offset + days_in) as f32 / 7.0).ceil() as i32;

        let today = Local::now().date_naive();
        let mut pick: Option<String> = None;
        let mut clear = false;

        for row in 0..rows {
            let (rr, _) = ui.allocate_exact_size(Vec2::new(w, 44.0), Sense::hover());
            for col in 0..7 {
                let idx = row * 7 + col - offset;
                if idx < 0 || idx >= days_in {
                    continue;
                }
                let day = (idx + 1) as u32;
                let date = NaiveDate::from_ymd_opt(y, m, day).unwrap();
                let ds = date.format("%Y-%m-%d").to_string();
                let cell = Rect::from_min_size(
                    Pos2::new(rr.left() + cw * col as f32 + 2.0, rr.top() + 2.0),
                    Vec2::new(cw - 4.0, 40.0),
                );
                let resp = ui.interact(cell, egui::Id::new(("calday", &ds)), Sense::click());
                let has_log = tank.logs.iter().any(|e| e.date == ds);
                let has_note = tank.notes.iter().any(|n| n.date == ds);
                let is_today = date == today;
                let selected = self.view_date.as_deref() == Some(ds.as_str());
                let p = ui.painter();
                if selected {
                    p.rect_filled(cell, egui::Rounding::same(10.0), set_alpha(CYAN(), 0.18));
                    p.rect_stroke(cell, egui::Rounding::same(10.0), Stroke::new(1.0, set_alpha(CYAN(), 0.5)));
                } else if resp.hovered() {
                    p.rect_filled(cell, egui::Rounding::same(10.0), CARD2());
                }
                let c = if selected {
                    CYAN()
                } else if is_today {
                    TEXT()
                } else {
                    DIM()
                };
                p.text(
                    Pos2::new(cell.center().x, cell.top() + 16.0),
                    Align2::CENTER_CENTER,
                    format!("{}", day),
                    num(12.0),
                    c,
                );
                if is_today {
                    p.circle_stroke(Pos2::new(cell.center().x, cell.top() + 16.0), 11.0, Stroke::new(1.0, set_alpha(CYAN(), 0.4)));
                }
                let mut dx = -6.0;
                if has_log {
                    p.circle_filled(Pos2::new(cell.center().x + dx, cell.bottom() - 9.0), 2.0, CYAN());
                    dx += 8.0;
                }
                if has_note {
                    p.circle_filled(Pos2::new(cell.center().x + dx, cell.bottom() - 9.0), 2.0, VIOLET());
                }
                if resp.clicked() {
                    pick = Some(ds);
                }
            }
        }

        ui.add_space(8.0);
        let mut sel = self.view_date.clone();
        if button(ui, if sel.is_some() { "回到今天（退出回看）" } else { "回到今天" }, CYAN(), 40.0) {
            clear = true;
        }
        if clear {
            self.view_date = None;
        }
        if let Some(d) = pick {
            sel = Some(d);
            self.view_date = sel;
            self.go(ui.ctx(), View::Tabs);
            self.tab = crate::app::Tab::Overview;
            return;
        }

        ui.add_space(10.0);
        note(ui, "点蓝点表示那天有水质记录，紫点表示有笔记。选中某一天后，概览、水质、生物都会切到那一天；在那天记录的数据也会写进那一天。");
    }
}

fn note(ui: &mut egui::Ui, s: &str) {
    let w = crate::theme::cw(ui);
    let g = wrap(ui.painter(), s, txt(10.0), MUTED(), w - 20.0);
    let h = g.size().y + 18.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, egui::Rounding::same(10.0), SUNKEN());
    p.galley(Pos2::new(rect.left() + 10.0, rect.top() + 9.0), g, MUTED());
}