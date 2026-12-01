//! 水质页与参数详情
use egui::Color32;
use crate::app::{App, View};
use crate::calc::{self, Tool};
use crate::model::*;
use crate::params::{self, Group, ParamDef, Status};
use crate::theme::*;
use crate::widgets::*;
use egui::{Align2, Pos2, Rect, Sense, Stroke, Ui, Vec2};

impl App {
    pub fn view_water(&mut self, ui: &mut Ui) {
        self.top_bar(ui);
        ui.add_space(4.0);

        let tank = self.store.tank().clone();
        let date = self.current_date();
        let last = tank.logs.last().map(|l| l.date.clone());

        // 标题行
        let w = crate::theme::cw(ui);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 40.0), Sense::hover());
        let p = ui.painter().clone();
        p.text(Pos2::new(rect.left(), rect.top() + 16.0), Align2::LEFT_CENTER, "水质记录", txt(16.0), TEXT());
        let day_n = tank
            .logs
            .iter()
            .find(|e| e.date == date)
            .map(|e| e.vals.len())
            .unwrap_or(0);
        let sub = if self.view_date.is_some() {
            if day_n > 0 {
                format!("{} · 已记录 {} 项", fmt_date_cn(&date), day_n)
            } else {
                format!("{} · 尚未记录", fmt_date_cn(&date))
            }
        } else {
            match &last {
                Some(d) => format!("最近更新 · {}", fmt_date_cn(d)),
                None => "还没有记录".to_string(),
            }
        };
        p.text(
            Pos2::new(rect.left(), rect.top() + 33.0),
            Align2::LEFT_CENTER,
            sub,
            txt(9.5),
            MUTED(),
        );

        // 分组
        ui.add_space(6.0);
        egui::ScrollArea::horizontal().drag_to_scroll(false).id_source("wg").show(ui, |ui| {
            ui.horizontal(|ui| {
                if pill(ui, "全部", self.wg.is_none(), CYAN()) {
                    self.wg = None;
                }
                for g in [Group::Base, Group::Macro, Group::Nutrient, Group::Trace] {
                    if pill(ui, g.label(), self.wg == Some(g), g.color()) {
                        self.wg = Some(g);
                    }
                }
            });
        });
        ui.add_space(8.0);

        let mut open: Option<&'static str> = None;
        let mut last_group: Option<Group> = None;
        for d in params::PARAMS {
            if let Some(g) = self.wg {
                if d.group != g {
                    continue;
                }
            }
            if self.wg.is_none() && last_group != Some(d.group) {
                section(ui, d.group.label(), Some(""));
                last_group = Some(d.group);
            }
            let v = tank.value_on(d.key, &date);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(crate::theme::cw(ui), 74.0), Sense::click());
            draw_param_row(ui, rect, resp.hovered(), d, v);
            if resp.clicked() {
                open = Some(d.key);
            }
            ui.add_space(4.0);
        }
        if let Some(k) = open {
            self.go(ui.ctx(), View::Param(k));
        }
    }

    pub fn view_param(&mut self, ui: &mut Ui, key: &'static str) {
        let d = params::by_key(key).unwrap();
        if back_bar(ui, d.name) {
            self.go(ui.ctx(), View::Tabs);
            self.tab = crate::app::Tab::Water;
            return;
        }
        let tank = self.store.tank().clone();
        let date = self.current_date();
        let cur = tank.value_on(key, &date);

        let ekey = format!("{}@{}", key, date);
        if self.edit_key != ekey {
            self.edit_key = ekey.clone();
            self.edit_val = cur.unwrap_or_else(|| ((d.lo + d.hi) / 2.0).clamp(d.hard_lo, d.hard_hi));
            self.edit_text = d.fmt(self.edit_val);
        }

        let status = cur.map(|v| d.status(v)).unwrap_or(Status::None);
        let anim = anim(ui, ("p", key), cur.unwrap_or(d.hard_lo), 0.5);

        ui.add_space(8.0);
        // 大数值
        let w = crate::theme::cw(ui);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 96.0), Sense::hover());
        let p = ui.painter().clone();
        p.text(Pos2::new(rect.left(), rect.top() + 16.0), Align2::LEFT_CENTER, d.group.label(), txt(10.0), d.group.color());
        match cur {
            Some(v) => {
                p.text(Pos2::new(rect.left(), rect.top() + 52.0), Align2::LEFT_CENTER, d.fmt(v), num_b(40.0), TEXT());
                let wv = p.layout_no_wrap(d.fmt(v), num_b(40.0), TEXT()).size().x;
                p.text(Pos2::new(rect.left() + wv + 8.0, rect.top() + 60.0), Align2::LEFT_CENTER, d.unit, txt(12.0), MUTED());
            }
            None => {
                p.text(Pos2::new(rect.left(), rect.top() + 52.0), Align2::LEFT_CENTER, "--", num_b(40.0), MUTED());
            }
        }
        // 状态胶囊
        let st = status;
        let g = p.layout_no_wrap(st.label().to_string(), txt(11.0), st.color());
        let cw = g.size().x + 20.0;
        let cr = Rect::from_min_size(Pos2::new(rect.right() - cw, rect.top() + 36.0), Vec2::new(cw, 24.0));
        p.rect_filled(cr, egui::Rounding::same(12.0), set_alpha(st.color(), 0.12));
        p.rect_stroke(cr, egui::Rounding::same(12.0), Stroke::new(1.0, set_alpha(st.color(), 0.4)));
        p.galley(cr.min + Vec2::new(10.0, 5.0), g, st.color());

        p.text(
            Pos2::new(rect.right(), rect.top() + 16.0),
            Align2::RIGHT_CENTER,
            format!("理想 {}", d.ideal()),
            txt(10.0),
            MUTED(),
        );

        // 条
        let spec = BarSpec {
            value: cur.unwrap_or(d.hard_lo),
            lo: d.lo,
            hi: d.hi,
            hard_lo: d.hard_lo,
            hard_hi: d.hard_hi,
            color: st.color(),
        };
        draw_bar(ui, &spec, anim, 26.0);
        let w = crate::theme::cw(ui);
        let (rr, _) = ui.allocate_exact_size(Vec2::new(w, 16.0), Sense::hover());
        let p = ui.painter();
        p.text(Pos2::new(rr.left() + 4.0, rr.center().y), Align2::LEFT_CENTER, d.fmt(d.hard_lo), txt(8.5), MUTED());
        p.text(Pos2::new(rr.right() - 4.0, rr.center().y), Align2::RIGHT_CENTER, d.fmt(d.hard_hi), txt(8.5), MUTED());

        // 历史
        let series = tank.series(key);
        if series.len() >= 2 {
            section(ui, "历史趋势", Some(&format!("{} 次记录", series.len())));
            let (rect, _) = shell(ui, 96.0, Sense::hover(), CARD(), LINE(), 14.0);
            let mut child = ui.child_ui(rect.shrink(10.0), egui::Layout::top_down(egui::Align::LEFT));
            sparkline(&mut child, &series, st.color(), 76.0, true);
        }

        // 说明
        section(ui, "说明", None);
        info_card(ui, d.hint, DIM());
        section(ui, "偏高怎么降", Some(&format!("> {}", d.fmt(d.hi))));
        let v_now = cur.unwrap_or(f32::NAN);
        let too_high = status == Status::High || (status == Status::Danger && v_now > d.hi);
        let too_low = status == Status::Low || (status == Status::Danger && v_now < d.lo);
        info_card(ui, d.high_fix, if too_high { AMBER() } else { DIM() });
        section(ui, "偏低怎么补", Some(&format!("< {}", d.fmt(d.lo))));
        info_card(ui, d.low_fix, if too_low { BLUE() } else { DIM() });

        // 记录
        let rec_title = if self.view_date.is_some() { format!("记录 {} 的数值", fmt_date_cn(&date)) } else { "记录今天的数值".to_string() };
        section(ui, &rec_title, None);
        let mut val = self.edit_val;
        let (changed, tapped) = slider_row(
            ui, "数值", &mut val, d.hard_lo, d.hard_hi, d.step(), st.color(),
            |x| format!("{:.*}", d.dec, x),
        );
        self.edit_val = val;
        let _ = changed;
        if tapped {
            let init = cur.map(|v| d.fmt(v)).unwrap_or_default();
            self.ask(crate::app::Target::Param(key), &format!("{}（{}）", d.name, d.unit), &init, true);
        }
        ui.add_space(10.0);
        let save_label = if self.view_date.is_some() { format!("保存到 {}", fmt_date_cn(&date)) } else { "保存到今天的记录".to_string() };
        let save = button(ui, &save_label, CYAN(), 44.0);
        if save {
            self.record_at(key, date.clone(), self.edit_val);
        }
        ui.add_space(8.0);
        if d.dose != crate::params::Dose::None {
            if ghost(ui, "打开补剂计算器", DIM(), 38.0) {
                self.calc.tool = Tool::Dose;
                self.calc.dose_kind = d.dose;
                self.calc.cur = d.fmt(cur.unwrap_or(d.lo));
                self.calc.tgt = d.fmt(d.hi);
                self.calc.vol = format!("{:.0}", tank.volume);
                self.go(ui.ctx(), View::Calc);
            }
        }
    }

    pub fn current_date(&self) -> String {
        self.view_date.clone().unwrap_or_else(today)
    }

    /// 写到指定日期
    pub fn record_at(&mut self, key: &str, date: String, v: f32) {
        let t = self.store.tank_mut();
        if let Some(en) = t.logs.iter_mut().find(|e| e.date == date) {
            if let Some(e) = en.vals.iter_mut().find(|(k, _)| k == key) {
                e.1 = v;
            } else {
                en.vals.push((key.to_string(), v));
            }
        } else {
            t.logs.push(LogEntry {
                date: date.clone(),
                vals: vec![(key.to_string(), v)],
                note: String::new(),
            });
            t.logs.sort_by(|a, b| a.date.cmp(&b.date));
        }
    }

    pub fn record(&mut self, key: &str, v: f32) {
        let today_s = today();
        let t = self.store.tank_mut();
        if let Some(last) = t.logs.last_mut() {
            if last.date == today_s {
                if let Some(e) = last.vals.iter_mut().find(|(k, _)| k == key) {
                    e.1 = v;
                } else {
                    last.vals.push((key.to_string(), v));
                }
                return;
            }
        }
        t.logs.push(LogEntry {
            date: today_s,
            vals: vec![(key.to_string(), v)],
            note: String::new(),
        });
    }
}

fn draw_param_row(ui: &mut Ui, r: Rect, hover: bool, d: &ParamDef, v: Option<f32>) {
    let p = ui.painter();
    let st = v.map(|x| d.status(x)).unwrap_or(Status::None);
    p.rect_filled(r, egui::Rounding::same(14.0), if hover { CARD2() } else { CARD() });
    p.rect_stroke(r, egui::Rounding::same(14.0), Stroke::new(1.0, if hover { LINE2() } else { LINE() }));

    p.text(Pos2::new(r.left() + 14.0, r.top() + 18.0), Align2::LEFT_CENTER, d.name, txt(12.5), TEXT());
    p.text(
        Pos2::new(r.left() + 14.0, r.top() + 34.0),
        Align2::LEFT_CENTER,
        format!("理想 {}", d.ideal()),
        txt(9.0),
        MUTED(),
    );

    match v {
        Some(x) => {
            p.text(Pos2::new(r.right() - 14.0, r.top() + 20.0), Align2::RIGHT_CENTER, d.fmt(x), num_b(20.0), TEXT());
            let w = p.layout_no_wrap(d.fmt(x), num_b(20.0), TEXT()).size().x;
            p.text(Pos2::new(r.right() - 18.0 - w, r.top() + 24.0), Align2::RIGHT_CENTER, d.unit, txt(8.5), MUTED());
        }
        None => {
            p.text(Pos2::new(r.right() - 14.0, r.top() + 20.0), Align2::RIGHT_CENTER, "--", num_b(20.0), MUTED());
        }
    }
    let g = p.layout_no_wrap(st.label().to_string(), txt(9.0), st.color());
    p.galley(Pos2::new(r.right() - 14.0 - g.size().x, r.top() + 38.0), g, st.color());

    let spec = BarSpec {
        value: v.unwrap_or(d.hard_lo),
        lo: d.lo,
        hi: d.hi,
        hard_lo: d.hard_lo,
        hard_hi: d.hard_hi,
        color: st.color(),
    };
    let animv = ui.ctx().animate_value_with_time(egui::Id::new(("row", d.key)), spec.value, 0.4);
    let bar_rect = Rect::from_min_size(Pos2::new(r.left() + 6.0, r.top() + 50.0), Vec2::new(r.width() - 84.0, 16.0));
    let mut child = ui.child_ui(bar_rect, egui::Layout::top_down(egui::Align::LEFT));
    draw_bar(&mut child, &spec, animv, 14.0);
}

fn info_card(ui: &mut Ui, text: &str, color: Color32) {
    let w = crate::theme::cw(ui);
    let p = ui.painter();
    let g = wrap(p, text, txt(10.5), color, w - 24.0);
    let h = g.size().y + 20.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, egui::Rounding::same(12.0), CARD());
    p.rect_stroke(rect, egui::Rounding::same(12.0), Stroke::new(1.0, LINE()));
    p.rect_filled(
        Rect::from_min_size(rect.min + Vec2::new(0.0, 8.0), Vec2::new(2.0, rect.height() - 16.0)),
        egui::Rounding::same(1.0),
        set_alpha(color, 0.6),
    );
    p.galley(Pos2::new(rect.left() + 12.0, rect.top() + 10.0), g, color);
    ui.add_space(6.0);
}
