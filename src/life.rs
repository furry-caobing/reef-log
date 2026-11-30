//! 生物图鉴与疾病库
use egui::Color32;
use crate::app::{App, View};
use crate::catalog::{self, Kind, Life, Tier};
use crate::model::*;
use crate::theme::*;
use crate::widgets::*;
use egui::{Align2, Pos2, Rect, Sense, Stroke, Ui, Vec2};

impl App {
    pub fn view_life(&mut self, ui: &mut Ui) {
        self.top_bar(ui);
        ui.add_space(4.0);
        let w = crate::theme::cw(ui);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 36.0), Sense::hover());
        ui.painter().text(
            Pos2::new(rect.left(), rect.center().y),
            Align2::LEFT_CENTER,
            "生物图鉴",
            txt(16.0),
            TEXT(),
        );

        ui.add_space(6.0);
        if let Some(i) = segmented(ui, &["图鉴", "我的缸"], if self.life_mine { 1 } else { 0 }, CYAN()) {
            self.life_mine = i == 1;
        }
        ui.add_space(10.0);

        if self.life_mine {
            self.life_owned(ui);
            return;
        }

        // 搜索
        let (rect, _) = shell(ui, 42.0, Sense::hover(), CARD(), LINE(), 12.0);
        let mut child = ui.child_ui(
            Rect::from_min_max(Pos2::new(rect.left() + 12.0, rect.top() + 8.0), Pos2::new(rect.right() - 12.0, rect.bottom() - 6.0)),
            egui::Layout::top_down(egui::Align::LEFT),
        );
        child.add(
            egui::TextEdit::singleline(&mut self.life_q)
                .font(egui::FontId::proportional(12.0))
                .desired_width(f32::INFINITY)
                .hint_text("搜索名称 / 拉丁名")
                .frame(false),
        );
        ui.add_space(8.0);
        egui::ScrollArea::horizontal().drag_to_scroll(false).id_source("lk").show(ui, |ui| {
            ui.horizontal(|ui| {
                if pill(ui, "全部", self.life_kind.is_none(), CYAN()) {
                    self.life_kind = None;
                }
                for k in Kind::all() {
                    if pill(ui, k.label(), self.life_kind == Some(k), k.color()) {
                        self.life_kind = Some(k);
                    }
                }
            });
        });
        ui.add_space(8.0);

        let q = self.life_q.trim().to_lowercase();
        let mut open: Option<&'static str> = None;
        for tier in [Tier::Good, Tier::Careful, Tier::No] {
            let items: Vec<&Life> = catalog::all()
                .iter()
                .filter(|l| l.tier == tier)
                .filter(|l| self.life_kind.map(|k| l.kind == k).unwrap_or(true))
                .filter(|l| {
                    q.is_empty()
                        || l.name.to_lowercase().contains(&q)
                        || l.latin.to_lowercase().contains(&q)
                })
                .collect();
            if items.is_empty() {
                continue;
            }
            section(ui, tier.label(), Some(&format!("{}", items.len())));
            for l in items {
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(crate::theme::cw(ui), 72.0), Sense::click());
                draw_life_row(ui, rect, resp.hovered(), l);
                if resp.clicked() {
                    open = Some(l.name);
                }
                ui.add_space(5.0);
            }
        }
        if let Some(n) = open {
            self.go(ui.ctx(), View::Life(n));
        }
    }

    fn life_owned(&mut self, ui: &mut Ui) {
        let owned = self.store.tank().owned.clone();
        if owned.is_empty() {
            let (rect, _) = shell(ui, 90.0, Sense::hover(), CARD(), LINE(), 16.0);
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                "还没有记录生物\n去「图鉴」里点开一个，加入我的缸",
                txt(11.0),
                MUTED(),
            );
            return;
        }
        let mut del: Option<usize> = None;
        let mut open_d: Option<&'static str> = None;
        for (i, o) in owned.iter().enumerate().rev() {
            let life = catalog::all().iter().find(|l| l.name == o.species);
            let kind = life.map(|l| l.kind).unwrap_or(Kind::Fish);
            let (rect, _) = shell(ui, 76.0, Sense::hover(), CARD(), LINE(), 14.0);
            let p = ui.painter().clone();
            p.rect_filled(
                Rect::from_min_size(rect.min + Vec2::new(0.0, 10.0), Vec2::new(3.0, rect.height() - 20.0)),
                egui::Rounding::same(2.0),
                kind.color(),
            );
            p.text(Pos2::new(rect.left() + 16.0, rect.top() + 22.0), Align2::LEFT_CENTER, &o.species, txt(13.0), TEXT());
            p.text(
                Pos2::new(rect.left() + 16.0, rect.top() + 40.0),
                Align2::LEFT_CENTER,
                format!("{} · {} 只 · 入缸 {}", kind.label(), o.qty, fmt_date_cn(&o.added)),
                txt(9.5),
                MUTED(),
            );
            if !o.note.is_empty() {
                let g = wrap(&p, &o.note, txt(9.5), DIM(), rect.width() - 90.0);
                p.galley(Pos2::new(rect.left() + 16.0, rect.top() + 54.0), g, DIM());
            }
            let dr = Rect::from_min_size(Pos2::new(rect.right() - 50.0, rect.top() + 14.0), Vec2::new(40.0, 22.0));
            let r = ui.interact(dr, egui::Id::new(("own_del", i)), Sense::click());
            p.text(dr.center(), Align2::CENTER_CENTER, "移除", txt(9.5), if r.hovered() { RED() } else { MUTED() });
            if r.clicked() {
                del = Some(i);
            }
            if let Some(l) = life {
                let br = Rect::from_min_size(Pos2::new(rect.left() + 16.0, rect.top() + 54.0), Vec2::new(60.0, 18.0));
                let rb = ui.interact(br, egui::Id::new(("own_open", i)), Sense::click());
                p.text(br.center(), Align2::LEFT_CENTER, "查看养护 ›", txt(9.0), if rb.hovered() { CYAN() } else { MUTED() });
                if rb.clicked() {
                    open_d = Some(l.name);
                }
            }
            ui.add_space(6.0);
        }
        if let Some(i) = del {
            self.store.tank_mut().owned.remove(i);
        }
        if let Some(n) = open_d {
            self.go(ui.ctx(), View::Life(n));
        }
    }

    pub fn view_life_detail(&mut self, ui: &mut Ui, name: &'static str) {
        let l = match catalog::all().iter().find(|x| x.name == name) {
            Some(x) => x,
            None => {
                self.go(ui.ctx(), View::Tabs);
                self.tab = crate::app::Tab::Life;
                return;
            }
        };
        if back_bar(ui, l.kind.label()) {
            self.go(ui.ctx(), View::Tabs);
            self.tab = crate::app::Tab::Life;
            return;
        }

        ui.add_space(6.0);
        let w = crate::theme::cw(ui);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 74.0), Sense::hover());
        let p = ui.painter().clone();
        p.text(Pos2::new(rect.left(), rect.top() + 20.0), Align2::LEFT_CENTER, l.name, txt(21.0), TEXT());
        p.text(
            Pos2::new(rect.left(), rect.top() + 42.0),
            Align2::LEFT_CENTER,
            l.latin,
            txt(10.0),
            MUTED(),
        );
        // 标签
        let mut x = rect.left();
        for (t, c) in [(l.kind.label(), l.kind.color()), (l.tier.label(), l.tier.color())] {
            let g = p.layout_no_wrap(t.to_string(), txt(9.5), c);
            let bw = g.size().x + 16.0;
            let br = Rect::from_min_size(Pos2::new(x, rect.top() + 52.0), Vec2::new(bw, 18.0));
            p.rect_filled(br, egui::Rounding::same(9.0), set_alpha(c, 0.13));
            p.galley(br.min + Vec2::new(8.0, 3.5), g, c);
            x += bw + 6.0;
        }

        // 三项数据
        ui.add_space(6.0);
        let stats = [
            ("难度", format!("{}/5", l.diff)),
            ("光照", if l.light == 0 { "—".into() } else { format!("{}/5", l.light) }),
            ("水流", if l.flow == 0 { "—".into() } else { format!("{}/5", l.flow) }),
            ("最小水体", format!("{}L", l.min_l)),
        ];
        let w = crate::theme::cw(ui);
        let cw = (w - 3.0 * 10.0) / 4.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            for (k, v) in stats.iter() {
                let (r, _) = ui.allocate_exact_size(Vec2::new(cw, 62.0), Sense::hover());
                let p = ui.painter();
                p.rect_filled(r, egui::Rounding::same(12.0), CARD());
                p.rect_stroke(r, egui::Rounding::same(12.0), Stroke::new(1.0, LINE()));
                p.text(Pos2::new(r.center().x, r.top() + 18.0), Align2::CENTER_CENTER, *k, txt(9.0), MUTED());
                p.text(Pos2::new(r.center().x, r.top() + 40.0), Align2::CENTER_CENTER, v, num_b(14.0), TEXT());
            }
        });

        section(ui, "养护要点", None);
        info(ui, l.care, DIM());
        section(ui, "喂食", None);
        info(ui, l.feed, DIM());

        if !l.diseases.is_empty() {
            section(ui, "可能遇到的病", Some("点开看治疗"));
            let mut open: Option<&'static str> = None;
            for id in l.diseases {
                if let Some(d) = catalog::disease(id) {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(crate::theme::cw(ui), 54.0), Sense::click());
                    let p = ui.painter();
                    let hov = resp.hovered();
                    p.rect_filled(rect, egui::Rounding::same(12.0), if hov { CARD2() } else { CARD() });
                    p.rect_stroke(rect, egui::Rounding::same(12.0), Stroke::new(1.0, if hov { LINE2() } else { LINE() }));
                    p.circle_filled(Pos2::new(rect.left() + 16.0, rect.center().y), 3.0, AMBER());
                    p.text(Pos2::new(rect.left() + 28.0, rect.top() + 19.0), Align2::LEFT_CENTER, d.name, txt(12.0), TEXT());
                    p.text(
                        Pos2::new(rect.left() + 28.0, rect.top() + 36.0),
                        Align2::LEFT_CENTER,
                        d.alias,
                        txt(9.0),
                        MUTED(),
                    );
                    p.text(Pos2::new(rect.right() - 14.0, rect.center().y), Align2::RIGHT_CENTER, "›", txt(14.0), MUTED());
                    if resp.clicked() {
                        open = Some(id);
                    }
                    ui.add_space(5.0);
                }
            }
            if let Some(id) = open {
                self.go(ui.ctx(), View::Disease(id));
            }
        }

        ui.add_space(14.0);
        let already = self.store.tank().owned.iter().any(|o| o.species == l.name);
        if already {
            ui.label(egui::RichText::new("✓ 已在你的缸里").size(11.0).color(GREEN()));
        } else if button(ui, "加入我的缸", CYAN(), 44.0) {
            let e = Owned {
                species: l.name.to_string(),
                added: today(),
                qty: 1,
                note: String::new(),
            };
            self.store.tank_mut().owned.push(e);
        }
    }

    pub fn view_disease(&mut self, ui: &mut Ui, id: &'static str) {
        let d = match catalog::disease(id) {
            Some(x) => x,
            None => {
                self.go(ui.ctx(), View::Tabs);
                return;
            }
        };
        if back_bar(ui, "疾病处理") {
            self.go(ui.ctx(), View::Tabs);
            self.tab = crate::app::Tab::Life;
            return;
        }
        ui.add_space(8.0);
        let w = crate::theme::cw(ui);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 70.0), Sense::hover());
        let p = ui.painter().clone();
        p.text(Pos2::new(rect.left(), rect.top() + 20.0), Align2::LEFT_CENTER, d.name, txt(21.0), TEXT());
        p.text(Pos2::new(rect.left(), rect.top() + 42.0), Align2::LEFT_CENTER, d.alias, txt(10.0), MUTED());
        let g = p.layout_no_wrap(format!("作用于 {}", d.target), txt(9.5), AMBER());
        let bw = g.size().x + 16.0;
        let br = Rect::from_min_size(Pos2::new(rect.left(), rect.top() + 50.0), Vec2::new(bw, 18.0));
        p.rect_filled(br, egui::Rounding::same(9.0), set_alpha(AMBER(), 0.12));
        p.galley(br.min + Vec2::new(8.0, 3.5), g, AMBER());

        section(ui, "症状", None);
        info(ui, d.sign, DIM());
        section(ui, "原因", None);
        info(ui, d.cause, DIM());
        section(ui, "怎么治", None);
        info(ui, d.treat, Color32::from_rgb(255, 214, 150));
        section(ui, "怎么防", None);
        info(ui, d.prevent, Color32::from_rgb(160, 230, 190));
    }
}

fn info(ui: &mut Ui, text: &str, color: Color32) {
    let w = crate::theme::cw(ui);
    let p = ui.painter();
    let g = wrap(p, text, txt(11.0), color, w - 24.0);
    let h = g.size().y + 22.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, egui::Rounding::same(12.0), CARD());
    p.rect_stroke(rect, egui::Rounding::same(12.0), Stroke::new(1.0, LINE()));
    p.galley(Pos2::new(rect.left() + 12.0, rect.top() + 11.0), g, color);
    ui.add_space(6.0);
}

fn draw_life_row(ui: &Ui, r: Rect, hover: bool, l: &Life) {
    let p = ui.painter();
    p.rect_filled(r, egui::Rounding::same(14.0), if hover { CARD2() } else { CARD() });
    p.rect_stroke(r, egui::Rounding::same(14.0), Stroke::new(1.0, if hover { LINE2() } else { LINE() }));
    p.rect_filled(
        Rect::from_min_size(r.min + Vec2::new(0.0, 10.0), Vec2::new(3.0, r.height() - 20.0)),
        egui::Rounding::same(2.0),
        l.kind.color(),
    );
    p.text(Pos2::new(r.left() + 16.0, r.top() + 22.0), Align2::LEFT_CENTER, l.name, txt(13.0), TEXT());
    p.text(Pos2::new(r.left() + 16.0, r.top() + 39.0), Align2::LEFT_CENTER, l.latin, txt(9.0), MUTED());

    // 难度点
    let mut x = r.left() + 16.0;
    for i in 0..5u8 {
        let c = if i < l.diff { AMBER() } else { LINE2() };
        p.circle_filled(Pos2::new(x, r.top() + 55.0), 2.2, c);
        x += 9.0;
    }
    p.text(Pos2::new(x + 4.0, r.top() + 55.0), Align2::LEFT_CENTER, "难度", txt(8.5), MUTED());

    p.text(Pos2::new(r.right() - 14.0, r.center().y), Align2::RIGHT_CENTER, "›", txt(15.0), MUTED());
}
