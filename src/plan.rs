//! 完整开缸/维护计划 + 设备清单
use crate::app::{current_step, App, View};
use crate::model::*;
use crate::theme::*;
use crate::widgets::*;
use egui::{Align2, Pos2, Rect, Sense, Stroke, Vec2};

impl App {
    pub fn view_plan(&mut self, ui: &mut egui::Ui) {
        let tank = self.store.tank().clone();
        if back_bar(ui, "完整计划") {
            self.go(ui.ctx(), View::Tabs);
            self.tab = crate::app::Tab::Overview;
            return;
        }
        ui.add_space(8.0);

        let w = crate::theme::cw(ui);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 66.0), Sense::hover());
        let p = ui.painter().clone();
        p.text(Pos2::new(rect.left(), rect.top() + 18.0), Align2::LEFT_CENTER, tank.sys.label(), txt(20.0), TEXT());
        p.text(
            Pos2::new(rect.left(), rect.top() + 40.0),
            Align2::LEFT_CENTER,
            tank.sys.desc(),
            txt(10.0),
            MUTED(),
        );
        p.text(
            Pos2::new(rect.right(), rect.top() + 18.0),
            Align2::RIGHT_CENTER,
            if tank.sys.has_stage() { tank.stage.label() } else { "按天计" },
            txt(10.0),
            CYAN(),
        );

        // 现在进行到
        let cur = current_step(&tank);
        let steps = plan(tank.sys, tank.stage);
        let now = &steps[cur.min(steps.len() - 1)];
        section(ui, "你现在在这里", Some(&format!("第 {} 天", tank.day())));
        let (r2, _) = shell(ui, 54.0, Sense::hover(), set_alpha(CYAN(), 0.09), set_alpha(CYAN(), 0.3), 14.0);
        {
            let p = ui.painter().clone();
            p.text(Pos2::new(r2.left() + 16.0, r2.center().y), Align2::LEFT_CENTER, now.range, num(13.0), CYAN());
            p.text(Pos2::new(r2.left() + 86.0, r2.center().y), Align2::LEFT_CENTER, now.title, txt(12.5), TEXT());
        }

        section(ui, "全部步骤", Some("当前这步高亮"));
        for (i, s) in steps.iter().enumerate() {
            let active = i == cur;
            let h = 44.0 + s.tasks.len() as f32 * 26.0;
            let (rect, _) = shell(
                ui,
                h,
                Sense::hover(),
                if active { set_alpha(CYAN(), 0.06) } else { CARD() },
                if active { set_alpha(CYAN(), 0.35) } else { LINE() },
                14.0,
            );
            let p = ui.painter().clone();
            p.text(Pos2::new(rect.left() + 16.0, rect.top() + 20.0), Align2::LEFT_CENTER, s.range, num(12.0), if active { CYAN() } else { MUTED() });
            p.text(Pos2::new(rect.left() + 84.0, rect.top() + 20.0), Align2::LEFT_CENTER, s.title, txt(12.0), if active { TEXT() } else { DIM() });
            for (j, t) in s.tasks.iter().enumerate() {
                let y = rect.top() + 42.0 + j as f32 * 26.0;
                p.circle_filled(Pos2::new(rect.left() + 20.0, y), 1.8, if active { CYAN() } else { LINE2() });
                p.text(Pos2::new(rect.left() + 30.0, y), Align2::LEFT_CENTER, *t, txt(10.0), if active { TEXT() } else { DIM() });
            }
            ui.add_space(6.0);
        }

        section(ui, "这套系统需要什么", None);
        for e in tank.sys.equipment() {
            let w = crate::theme::cw(ui);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::hover());
            let p = ui.painter();
            p.circle_filled(Pos2::new(rect.left() + 6.0, rect.center().y), 2.0, CYAN());
            p.text(Pos2::new(rect.left() + 16.0, rect.center().y), Align2::LEFT_CENTER, *e, txt(11.0), DIM());
        }

        ui.add_space(12.0);
        let _ = Stroke::new(1.0, LINE());
    }
}
