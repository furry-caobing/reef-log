//! 日记：每天记录了什么、与前一天/一周前对比
use crate::app::{App, View};
use crate::model::*;
use crate::params::{self, Status};
use crate::theme::*;
use crate::widgets::*;
use egui::{Align2, Pos2, Rect, Sense, Stroke, Ui, Vec2};

pub struct Delta {
    pub name: &'static str,
    pub unit: &'static str,
    pub dec: usize,
    pub a: f32,
    pub b: f32,
    pub good: Option<bool>,
}

fn dist(d: &params::ParamDef, v: f32) -> f32 {
    if v < d.lo {
        (d.lo - v) / (d.hi - d.lo).max(0.0001)
    } else if v > d.hi {
        (v - d.hi) / (d.hi - d.lo).max(0.0001)
    } else {
        0.0
    }
}

pub fn deltas(t: &Tank, from_oldest: bool) -> Vec<Delta> {
    let logs = &t.logs;
    if logs.len() < 2 {
        return vec![];
    }
    let now = &logs[logs.len() - 1];
    let prev = if from_oldest {
        // 找 5 天前最接近的一条
        let base = days_since(&now.date);
        logs.iter()
            .rev()
            .skip(1)
            .find(|e| (base - days_since(&e.date)).abs() >= 5)
            .unwrap_or(&logs[logs.len() - 2])
    } else {
        &logs[logs.len() - 2]
    };
    let mut out = Vec::new();
    for d in params::PARAMS {
        let a = prev.vals.iter().find(|(k, _)| k == d.key).map(|(_, v)| *v);
        let b = now.vals.iter().find(|(k, _)| k == d.key).map(|(_, v)| *v);
        if let (Some(a), Some(b)) = (a, b) {
            if (a - b).abs() < 0.00001 {
                continue;
            }
            let good = {
                let da = dist(d, a);
                let db = dist(d, b);
                if (da - db).abs() < 0.0001 {
                    None
                } else {
                    Some(db < da)
                }
            };
            out.push(Delta { name: d.name, unit: d.unit, dec: d.dec, a, b, good });
        }
    }
    out
}

pub fn advice(t: &Tank) -> Vec<String> {
    let mut tips: Vec<String> = Vec::new();
    let d1 = deltas(t, false);
    let d7 = deltas(t, true);
    let get = |list: &Vec<Delta>, n: &str| -> Option<f32> {
        list.iter().find(|d| d.name == n).map(|d| d.b - d.a)
    };
    if let Some(k) = get(&d1, "KH") {
        if k < -0.5 {
            tips.push(format!("KH 一天掉了 {:.1}，先算每日消耗，不要等掉到 6 再补。", -k));
        } else if k > 1.0 {
            tips.push(format!("KH 一天涨了 {:.1}，补充剂减半，涨幅别超 1/天。", k));
        }
    }
    if let Some(n) = get(&d7, "硝酸盐") {
        if n > 3.0 {
            tips.push(format!("NO₃ 一周升了 {:.1}，减喂 1/3，藻盒收割一半再换水 20%。", n));
        }
    }
    if let Some(p) = get(&d7, "磷酸盐") {
        if p > 0.02 {
            tips.push("PO₄ 在往上走，先控喂食，再考虑少量 GFO。".into());
        }
    }
    if let Some(s) = get(&d1, "盐度") {
        if s.abs() > 0.001 {
            tips.push("盐度在漂：检查补水是否停了，或盐度计该校准了。".into());
        }
    }
    if let Some(m) = get(&d7, "镁") {
        if m < -40.0 {
            tips.push("镁掉得快，先补镁到 1250 以上再动钙。".into());
        }
    }
    let bad: Vec<&Delta> = d1.iter().filter(|d| d.good == Some(false)).collect();
    if bad.len() >= 3 {
        tips.push("有多项在变差，先停掉所有添加剂，回到「只换水 + 只补水」一周再测。".into());
    }
    if tips.is_empty() {
        tips.push("各项都在往好的方向走，保持现在的节奏，两天后再测一次。".into());
    }
    tips.truncate(4);
    tips
}

fn verdict(d: &Delta) -> (&'static str, egui::Color32) {
    match d.good {
        Some(true) => ("好转", GREEN()),
        Some(false) => ("变差", RED()),
        None => ("持平", MUTED()),
    }
}

impl App {
    pub fn view_journal(&mut self, ui: &mut Ui) {
        if back_bar(ui, "日记") {
            self.go(ui.ctx(), View::Tabs);
            self.tab = crate::app::Tab::Overview;
            return;
        }
        ui.add_space(6.0);
        let tank = self.store.tank().clone();

        // 对比摘要
        section(ui, "和上一次比", Some(&format!("共 {} 次记录", tank.logs.len())));
        let d1 = deltas(&tank, false);
        if d1.is_empty() {
            let (rect, _) = shell(ui, 64.0, Sense::hover(), CARD(), LINE(), 14.0);
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                "至少要有两次记录才能对比",
                txt(11.0),
                MUTED(),
            );
        } else {
            let mut good = 0;
            let mut bad = 0;
            for d in &d1 {
                match d.good {
                    Some(true) => good += 1,
                    Some(false) => bad += 1,
                    _ => {}
                }
            }
            let (rect, _) = shell(ui, 70.0, Sense::hover(), CARD(), LINE(), 14.0);
            let p = ui.painter().clone();
            p.text(Pos2::new(rect.left() + 16.0, rect.top() + 24.0), Align2::LEFT_CENTER, format!("{}", good), num_b(24.0), GREEN());
            p.text(Pos2::new(rect.left() + 16.0 + 30.0, rect.top() + 30.0), Align2::LEFT_CENTER, "项好转", txt(10.0), MUTED());
            p.text(Pos2::new(rect.left() + 110.0, rect.top() + 24.0), Align2::LEFT_CENTER, format!("{}", bad), num_b(24.0), RED());
            p.text(Pos2::new(rect.left() + 110.0 + 28.0, rect.top() + 30.0), Align2::LEFT_CENTER, "项变差", txt(10.0), MUTED());
            p.text(
                Pos2::new(rect.right() - 16.0, rect.center().y),
                Align2::RIGHT_CENTER,
                if bad == 0 { "状态良好" } else if bad <= 2 { "需要关注" } else { "建议干预" },
                txt(11.0),
                if bad == 0 { GREEN() } else if bad <= 2 { AMBER() } else { RED() },
            );
        }

        // 明细
        if !d1.is_empty() {
            let h = 16.0 + d1.len() as f32 * 26.0;
            let (rect, _) = shell(ui, h, Sense::hover(), CARD(), LINE(), 14.0);
            let p = ui.painter().clone();
            for (i, d) in d1.iter().enumerate() {
                let y = rect.top() + 24.0 + i as f32 * 26.0;
                let (v, c) = verdict(d);
                p.text(Pos2::new(rect.left() + 16.0, y), Align2::LEFT_CENTER, d.name, txt(10.5), DIM());
                let arrow = if d.b > d.a { "↑" } else { "↓" };
                p.text(
                    Pos2::new(rect.left() + 96.0, y),
                    Align2::LEFT_CENTER,
                    format!("{:.prec$} → {:.prec$}", d.a, d.b, prec = d.dec),
                    num(10.5),
                    TEXT(),
                );
                p.text(
                    Pos2::new(rect.right() - 16.0, y),
                    Align2::RIGHT_CENTER,
                    format!("{} {}", arrow, v),
                    txt(10.0),
                    c,
                );
            }
        }

        // 建议
        section(ui, "接下来", None);
        for a in advice(&tank) {
            let w = crate::theme::cw(ui);
            let p = ui.painter();
            let g = wrap(p, &a, txt(10.5), DIM(), w - 30.0);
            let hh = g.size().y + 18.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::new(w, hh), Sense::hover());
            let p = ui.painter();
            p.rect_filled(rect, egui::Rounding::same(12.0), set_alpha(AMBER(), 0.08));
            p.rect_filled(
                Rect::from_min_size(rect.min + Vec2::new(0.0, 7.0), Vec2::new(2.5, rect.height() - 14.0)),
                egui::Rounding::same(1.5),
                AMBER(),
            );
            p.galley(Pos2::new(rect.left() + 12.0, rect.top() + 9.0), g, DIM());
            ui.add_space(6.0);
        }

        // 全部日期
        section(ui, "全部记录", Some("点开看当天"));
        let mut open: Option<usize> = None;
        for i in (0..tank.logs.len()).rev() {
            let e = &tank.logs[i];
            let (rect, resp) = shell(ui, 62.0, Sense::click(), CARD(), LINE(), 12.0);
            let p = ui.painter().clone();
            p.text(Pos2::new(rect.left() + 16.0, rect.top() + 22.0), Align2::LEFT_CENTER, fmt_date_cn(&e.date), txt(12.5), TEXT());
            p.text(
                Pos2::new(rect.left() + 16.0, rect.top() + 42.0),
                Align2::LEFT_CENTER,
                format!("{} 项指标", e.vals.len()),
                txt(9.5),
                MUTED(),
            );
            let note = tank.notes.iter().find(|n| n.date == e.date);
            if let Some(n) = note {
                p.text(
                    Pos2::new(rect.left() + 96.0, rect.top() + 42.0),
                    Align2::LEFT_CENTER,
                    n.text.chars().take(14).collect::<String>(),
                    txt(9.5),
                    DIM(),
                );
            }
            p.text(Pos2::new(rect.right() - 14.0, rect.center().y), Align2::RIGHT_CENTER, "›", txt(15.0), MUTED());
            if resp.clicked() {
                open = Some(i);
            }
            ui.add_space(6.0);
        }
        if let Some(i) = open {
            self.go(ui.ctx(), View::Day(i));
        }
    }

    pub fn view_day(&mut self, ui: &mut Ui, idx: usize) {
        let tank = self.store.tank().clone();
        if idx >= tank.logs.len() {
            self.go(ui.ctx(), View::Tabs);
            return;
        }
        let e = tank.logs[idx].clone();
        if back_bar(ui, &fmt_date_cn(&e.date)) {
            self.go(ui.ctx(), View::Journal);
            return;
        }
        ui.add_space(8.0);
        let w = crate::theme::cw(ui);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 46.0), Sense::hover());
        let p = ui.painter().clone();
        p.text(Pos2::new(rect.left(), rect.top() + 18.0), Align2::LEFT_CENTER, &e.date, num(18.0), TEXT());
        p.text(
            Pos2::new(rect.left(), rect.top() + 36.0),
            Align2::LEFT_CENTER,
            format!("第 {} 天 · {} 项指标", days_since(&tank.started), e.vals.len()),
            txt(9.5),
            MUTED(),
        );

        let mut deltas_here: Vec<Delta> = Vec::new();
        if idx > 0 {
            let prev = &tank.logs[idx - 1];
            for d in params::PARAMS {
                let a = prev.vals.iter().find(|(k, _)| k == d.key).map(|(_, v)| *v);
                let b = e.vals.iter().find(|(k, _)| k == d.key).map(|(_, v)| *v);
                if let (Some(a), Some(b)) = (a, b) {
                    let good = {
                        let da = dist(d, a);
                        let db = dist(d, b);
                        if (da - db).abs() < 0.0001 { None } else { Some(db < da) }
                    };
                    deltas_here.push(Delta { name: d.name, unit: d.unit, dec: d.dec, a, b, good });
                }
            }
        }

        section(ui, "当天数据", None);
        for d in params::PARAMS {
            if let Some((_, v)) = e.vals.iter().find(|(k, _)| k == d.key) {
                let st = d.status(*v);
                let (rect, _) = shell(ui, 46.0, Sense::hover(), CARD(), LINE(), 10.0);
                let p = ui.painter().clone();
                p.text(Pos2::new(rect.left() + 14.0, rect.center().y), Align2::LEFT_CENTER, d.name, txt(11.0), TEXT());
                p.text(
                    Pos2::new(rect.left() + 96.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    format!("{} {}", d.fmt(*v), d.unit),
                    num(12.0),
                    TEXT(),
                );
                p.text(
                    Pos2::new(rect.right() - 14.0, rect.center().y),
                    Align2::RIGHT_CENTER,
                    st.label(),
                    txt(10.0),
                    st.color(),
                );
                ui.add_space(4.0);
            }
        }

        if !deltas_here.is_empty() {
            section(ui, "比上一次", None);
            let h = 16.0 + deltas_here.len() as f32 * 24.0;
            let (rect, _) = shell(ui, h, Sense::hover(), CARD(), LINE(), 12.0);
            let p = ui.painter().clone();
            for (i, d) in deltas_here.iter().enumerate() {
                let y = rect.top() + 22.0 + i as f32 * 24.0;
                let (v, c) = verdict(d);
                p.text(Pos2::new(rect.left() + 14.0, y), Align2::LEFT_CENTER, d.name, txt(10.0), DIM());
                p.text(
                    Pos2::new(rect.left() + 92.0, y),
                    Align2::LEFT_CENTER,
                    format!("{:.prec$} → {:.prec$}", d.a, d.b, prec = d.dec),
                    num(10.0),
                    TEXT(),
                );
                p.text(Pos2::new(rect.right() - 14.0, y), Align2::RIGHT_CENTER, v, txt(9.5), c);
            }
        }

        for n in tank.notes.iter().filter(|n| n.date == e.date) {
            section(ui, "当天笔记", Some(&n.tag));
            let w = crate::theme::cw(ui);
            let p = ui.painter();
            let g = wrap(p, &n.text, txt(10.5), DIM(), w - 24.0);
            let hh = g.size().y + 20.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::new(w, hh), Sense::hover());
            let p = ui.painter();
            p.rect_filled(rect, egui::Rounding::same(12.0), CARD());
            p.galley(Pos2::new(rect.left() + 12.0, rect.top() + 10.0), g, DIM());
            ui.add_space(6.0);
        }
        let _ = Stroke::new(1.0, LINE());
    }
}
