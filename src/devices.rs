//! 我的设备：自己加灯 / 造浪 / 蛋分，记下参数随时翻看
use crate::app::{App, View};
use crate::model::*;
use crate::theme::*;
use crate::widgets::*;
use egui::{Align2, Pos2, Rect, Sense, Stroke, Vec2};

impl App {
    pub fn view_devices(&mut self, ui: &mut egui::Ui) {
        if back_bar(ui, "我的设备") {
            self.go(ui.ctx(), View::Tabs);
            self.tab = crate::app::Tab::Device;
            return;
        }
        ui.add_space(6.0);
        section(ui, "添加设备", Some("选类型"));
        let mut add: Option<DeviceKind> = None;
        ui.horizontal_wrapped(|ui| {
            for k in DeviceKind::all() {
                if pill(ui, k.label(), false, CYAN()) {
                    add = Some(k);
                }
            }
        });
        if let Some(k) = add {
            self.store.tank_mut().devices.push(Device::new(k));
        }

        let list: Vec<(String, &'static str)> = self
            .store
            .tank()
            .devices
            .iter()
            .map(|d| (d.name.clone(), d.kind.label()))
            .collect();
        section(ui, "已记录", Some(&format!("{} 台", list.len())));
        if list.is_empty() {
            let (rect, _) = shell(ui, 64.0, Sense::hover(), CARD(), LINE(), 14.0);
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                "还没有设备\n点上面的类型加一台",
                txt(10.5),
                MUTED(),
            );
            return;
        }
        let mut open: Option<usize> = None;
        for (i, (name, kind)) in list.iter().enumerate() {
            let (rect, resp) = shell(ui, 60.0, Sense::click(), CARD(), LINE(), 12.0);
            let p = ui.painter().clone();
            p.text(Pos2::new(rect.left() + 16.0, rect.top() + 22.0), Align2::LEFT_CENTER, name, txt(12.5), TEXT());
            p.text(Pos2::new(rect.left() + 16.0, rect.top() + 41.0), Align2::LEFT_CENTER, *kind, txt(9.5), MUTED());
            p.text(Pos2::new(rect.right() - 14.0, rect.center().y), Align2::RIGHT_CENTER, "›", txt(15.0), MUTED());
            if resp.clicked() {
                open = Some(i);
            }
            ui.add_space(6.0);
        }
        if let Some(i) = open {
            self.go(ui.ctx(), View::DeviceEdit(i));
        }
    }

    pub fn view_device_edit(&mut self, ui: &mut egui::Ui, idx: usize) {
        let n = self.store.tank().devices.len();
        if idx >= n {
            self.go(ui.ctx(), View::Devices);
            return;
        }
        let mut d = self.store.tank().devices[idx].clone();
        if back_bar(ui, d.kind.label()) {
            self.store.tank_mut().devices[idx] = d;
            self.go(ui.ctx(), View::Devices);
            return;
        }
        ui.add_space(6.0);
        let mut nm = d.name.clone();
        if input_row(ui, "名称", &mut nm, "设备名称", false) {
            self.ask(crate::app::Target::DevName(idx), "设备名称", &nm, false);
        }
        ui.add_space(4.0);
        section(ui, "参数", Some("照着说明书填"));
        for i in 0..d.fields.len() {
            let label = d.fields[i].0.clone();
            let mut v = d.fields[i].1.clone();
            if input_row(ui, &label, &mut v, "点一下填写", false) {
                self.ask(crate::app::Target::DevField(idx, i), &label, &v, false);
            }
            d.fields[i].1 = v;
        }
        ui.add_space(4.0);
        section(ui, "备注", None);
        let (rect, _) = shell(ui, 78.0, Sense::hover(), CARD(), LINE(), 12.0);
        let mut child = ui.child_ui(rect.shrink(12.0), egui::Layout::top_down(egui::Align::LEFT));
        child.add(
            egui::TextEdit::multiline(&mut d.note)
                .font(egui::FontId::proportional(11.0))
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .hint_text("型号、摆了多久、有什么毛病")
                .frame(false),
        );
        ui.add_space(10.0);
        if ghost(ui, "删除这台设备", RED(), 38.0) {
            self.store.tank_mut().devices.remove(idx);
            self.go(ui.ctx(), View::Devices);
            return;
        }
        self.store.tank_mut().devices[idx] = d;
    }
}

fn field(ui: &mut egui::Ui, label: &str, val: &mut String) {
    let w = crate::theme::cw(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 54.0), Sense::hover());
    let p = ui.painter().clone();
    p.rect_filled(rect, egui::Rounding::same(12.0), CARD());
    p.rect_stroke(rect, egui::Rounding::same(12.0), Stroke::new(1.0, LINE()));
    p.text(Pos2::new(rect.left() + 12.0, rect.top() + 13.0), Align2::LEFT_CENTER, label, txt(9.5), MUTED());
    let mut child = ui.child_ui(
        Rect::from_min_max(
            Pos2::new(rect.left() + 12.0, rect.top() + 21.0),
            Pos2::new(rect.right() - 8.0, rect.bottom() - 5.0),
        ),
        egui::Layout::top_down(egui::Align::LEFT),
    );
    child.add(
        egui::TextEdit::singleline(val)
            .font(egui::FontId::proportional(12.5))
            .desired_width(f32::INFINITY)
            .frame(false),
    );
    ui.add_space(6.0);
}
