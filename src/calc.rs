//! 计算器：水体/重量、补剂、换水、盐度、消耗速率、循环倍率、加热功率
use egui::Color32;
use crate::app::{App, View};
use crate::model::*;
use crate::params::{Dose, PARAMS};
use crate::theme::*;
use crate::widgets::*;
use egui::{Align2, Pos2, Rect, Sense, Stroke, Ui, Vec2};

// ---------------- 公式 ----------------

pub fn volume(l: f32, w: f32, h: f32, gap: f32, sand: f32, rock_kg: f32) -> (f32, f32, f32, f32) {
    let wh = (h - gap).max(0.0);
    let water_only = l * w * wh / 1000.0;
    let sand_vol = l * w * sand / 1000.0;
    let sand_disp = sand_vol * 0.55;
    let rock_disp = rock_kg * 0.75;
    let net = (water_only - sand_disp - rock_disp).max(0.0);
    (water_only, sand_disp, rock_disp, net)
}

pub fn glass_weight(l: f32, w: f32, h: f32, t_mm: f32) -> f32 {
    let t = t_mm / 10.0; // mm -> cm
    let area = l * w * 1.0 + 2.0 * l * h + 2.0 * w * h; // cm²
    area * t / 1000.0 * 2.5 // cm³ -> L -> kg
}

/// 每 100L 提升 1 个单位需要的克数
pub fn coef(kind: Dose) -> f32 {
    match kind {
        Dose::KhBicarb => 3.00,
        Dose::KhSoda => 1.89,
        Dose::CalciumDi => 0.367,
        Dose::CalciumAnh => 0.277,
        Dose::Magnesium => 0.837,
        _ => 1.0,
    }
}

/// 每种药剂对应的目标值默认值与单位
pub fn target_default(kind: Dose) -> &'static str {
    match kind {
        Dose::KhBicarb | Dose::KhSoda => "8.5",
        Dose::CalciumDi | Dose::CalciumAnh => "420",
        Dose::Magnesium => "1350",
        _ => "",
    }
}

pub fn target_unit(kind: Dose) -> &'static str {
    match kind {
        Dose::KhBicarb | Dose::KhSoda => "dKH",
        Dose::CalciumDi | Dose::CalciumAnh => "ppm",
        Dose::Magnesium => "ppm",
        _ => "",
    }
}

pub fn daily_cap(kind: Dose) -> f32 {
    match kind {
        Dose::KhBicarb | Dose::KhSoda => 1.0,
        Dose::CalciumDi | Dose::CalciumAnh => 20.0,
        Dose::Magnesium => 50.0,
        _ => 999.0,
    }
}

pub fn dose_name(kind: Dose) -> &'static str {
    match kind {
        Dose::KhBicarb => "碳酸氢钠（小苏打）",
        Dose::KhSoda => "碳酸钠（苏打）",
        Dose::CalciumDi => "二水氯化钙",
        Dose::CalciumAnh => "无水氯化钙",
        Dose::Magnesium => "六水氯化镁",
        Dose::Generic => "商业补充剂",
        Dose::None => "—",
    }
}

pub fn salinity_ppt(sg: f32) -> f32 {
    (sg - 1.0) * 1340.0
}

// ---------------- 状态 ----------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Volume,
    Dose,
    Change,
    Salt,
    Consume,
    Turn,
    Heat,
}

impl Tool {
    pub fn all() -> [Tool; 7] {
        [Tool::Volume, Tool::Dose, Tool::Change, Tool::Salt, Tool::Consume, Tool::Turn, Tool::Heat]
    }
    pub fn label(self) -> &'static str {
        match self {
            Tool::Volume => "水体",
            Tool::Dose => "补剂",
            Tool::Change => "换水",
            Tool::Salt => "盐度",
            Tool::Consume => "消耗",
            Tool::Turn => "循环",
            Tool::Heat => "加热",
        }
    }
}

pub struct CalcState {
    pub tool: Tool,
    pub l: String,
    pub w: String,
    pub h: String,
    pub gap: String,
    pub sand: String,
    pub rock: String,
    pub glass: String,
    pub plenum: String,
    pub sump: String,
    pub refg: String,
    pub dose_kind: Dose,
    pub vol: String,
    pub cur: String,
    pub tgt: String,
    pub generic_ml: String,
    pub chg_pct: String,
    pub chg_new: String,
    pub sg: String,
    pub salt_g: String,
    pub a: String,
    pub b: String,
    pub days: String,
    pub pump: String,
    pub dt: String,
}

impl Default for CalcState {
    fn default() -> Self {
        CalcState {
            tool: Tool::Volume,
            l: String::new(),
            w: String::new(),
            h: String::new(),
            gap: String::new(),
            sand: String::new(),
            rock: String::new(),
            glass: String::new(),
            plenum: String::new(),
            sump: String::new(),
            refg: String::new(),
            dose_kind: Dose::KhBicarb,
            vol: String::new(),
            cur: String::new(),
            tgt: "8.5".into(),
            generic_ml: String::new(),
            chg_pct: String::new(),
            chg_new: String::new(),
            sg: String::new(),
            salt_g: "35".into(),
            a: String::new(),
            b: String::new(),
            days: String::new(),
            pump: String::new(),
            dt: String::new(),
        }
    }
}

fn f(s: &str) -> f32 {
    s.trim().parse::<f32>().unwrap_or(0.0)
}

// ---------------- 视图 ----------------

impl App {
    pub fn view_calc(&mut self, ui: &mut Ui) {
        if back_bar(ui, "计算器") {
            self.go(ui.ctx(), View::Tabs);
            self.tab = crate::app::Tab::More;
        }
        ui.add_space(8.0);
        egui::ScrollArea::horizontal().drag_to_scroll(false).id_source("ct").show(ui, |ui| {
            ui.horizontal(|ui| {
                for t in Tool::all() {
                    if pill(ui, t.label(), self.calc.tool == t, CYAN()) {
                        self.calc.tool = t;
                    }
                }
            });
        });
        ui.add_space(10.0);
        match self.calc.tool {
            Tool::Volume => self.tool_volume(ui),
            Tool::Dose => self.tool_dose(ui),
            Tool::Change => self.tool_change(ui),
            Tool::Salt => self.tool_salt(ui),
            Tool::Consume => self.tool_consume(ui),
            Tool::Turn => self.tool_turn(ui),
            Tool::Heat => self.tool_heat(ui),
        }
        ui.add_space(20.0);
    }

    fn tool_volume(&mut self, ui: &mut Ui) {
        let c = &mut self.calc;
        field2(ui, "长 cm", &mut c.l, "宽 cm", &mut c.w);
        field2(ui, "高 cm", &mut c.h, "离缸沿 cm", &mut c.gap);
        field2(ui, "沙层 cm", &mut c.sand, "活石 kg", &mut c.rock);
        field2(ui, "玻璃厚度 mm", &mut c.glass, "隔水层 cm", &mut c.plenum);
        field2(ui, "底滤 L", &mut c.sump, "藻缸/藻盒 L", &mut c.refg);

        let (l, w, h, gap, sand, rock) = (f(&c.l), f(&c.w), f(&c.h), f(&c.gap), f(&c.sand), f(&c.rock));
        let (gt, pl, sq, rg) = (f(&c.glass), f(&c.plenum), f(&c.sump), f(&c.refg));

        let t = gt / 10.0;
        let il = (l - t * 2.0).max(0.0);
        let iw = (w - t * 2.0).max(0.0);
        let ih = (h - t).max(0.0);
        let water_h = (ih - gap).max(0.0);
        let water_only = il * iw * water_h / 1000.0;
        let plenum_v = il * iw * pl / 1000.0;
        let sand_disp = il * iw * sand / 1000.0 * 0.55;
        let rock_disp = rock * 0.75;
        let net = (water_only - sand_disp - rock_disp + plenum_v + sq + rg).max(0.0);
        let gw = glass_weight(l, w, h, gt);
        let sand_kg = il * iw * sand / 1000.0 * 1.6;
        let total = net + gw + sand_kg + rock;

        ui.add_space(10.0);
        big_result(ui, "净水体", &format!("{:.1}", net), "L", CYAN());
        ui.add_space(8.0);
        rows(ui, &[
            ("毛容积（外径长×宽×高）", format!("{:.1} L", l * w * h / 1000.0)),
            ("缸内净尺寸（长×宽×高）", format!("{:.1} × {:.1} × {:.1} cm", il, iw, ih)),
            ("水位高", format!("{:.1} cm", water_h)),
            ("水位容积", format!("{:.1} L", water_only)),
            ("隔水层存水", format!("+{:.1} L", plenum_v)),
            ("沙层置换", format!("-{:.1} L", sand_disp)),
            ("活石置换", format!("-{:.1} L", rock_disp)),
            ("底滤", format!("+{:.1} L", sq)),
            ("藻缸/藻盒", format!("+{:.1} L", rg)),
            ("玻璃重量", format!("{:.1} kg", gw)),
            ("沙子重量", format!("{:.1} kg", sand_kg)),
            ("整缸总重（估算）", format!("{:.0} kg", total)),
        ]);
        ui.add_space(6.0);
        note(ui, "净水体 = 缸内净容积（长宽各扣两侧玻璃，高只扣底部玻璃，不扣顶）− 沙层与活石置换 + 隔水层存水 + 底滤 + 藻缸。沙层按 55% 置换率，活石 0.75 L/kg。");
    }
    fn tool_dose(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            for (k, n) in [
                (Dose::KhBicarb, "KH·小苏打"),
                (Dose::KhSoda, "KH·苏打"),
                (Dose::CalciumDi, "钙·二水"),
                (Dose::CalciumAnh, "钙·无水"),
                (Dose::Magnesium, "镁·六水"),
                (Dose::Generic, "商业药剂"),
            ] {
                if pill(ui, n, self.calc.dose_kind == k, CYAN()) {
                    if self.calc.dose_kind != k {
                        self.calc.dose_kind = k;
                        self.calc.tgt = target_default(k).to_string();
                        self.calc.cur = String::new();
                    }
                }
            }
        });
        ui.add_space(8.0);
        let c = &mut self.calc;
        if c.dose_kind == Dose::Generic {
            field1(ui, "水体 L", &mut c.vol);
            let un = target_unit(c.dose_kind);
            field2(ui, &format!("当前值 {}", un), &mut c.cur, &format!("目标值 {}", un), &mut c.tgt);
            field1(ui, "每 100L 升 1 单位需 ml", &mut c.generic_ml);
        } else {
            field1(ui, "水体 L", &mut c.vol);
            let un = target_unit(c.dose_kind);
            field2(ui, &format!("当前值 {}", un), &mut c.cur, &format!("目标值 {}", un), &mut c.tgt);
        }
        let vol = f(&c.vol);
        let delta = f(&c.tgt) - f(&c.cur);
        ui.add_space(10.0);

        if delta <= 0.0 {
            ui.label(egui::RichText::new("目标值要高于当前值，才会计算补量。").size(11.0).color(MUTED()));
            return;
        }
        let kind = c.dose_kind;
        let (amount, unit) = if kind == Dose::Generic {
            let per = f(&c.generic_ml);
            (delta * per * vol / 100.0, "ml")
        } else {
            (coef(kind) * delta * vol / 100.0, "g")
        };
        let cap = daily_cap(kind);
        let times = (delta / cap).ceil().max(1.0) as u32;

        big_result(ui, "需要添加", &format!("{:.1}", amount), unit, CYAN());
        ui.add_space(8.0);
        rows(ui, &[
            ("药剂", dose_name(kind).to_string()),
            ("需要提升", format!("{:.2}", delta)),
            ("单日上限", format!("{:.2}", cap.min(delta))),
            ("建议分次", format!("{} 次", times)),
            ("每次用量", format!("{:.1} {}", amount / times as f32, unit)),
        ]);
        ui.add_space(6.0);
        let tip = match kind {
            Dose::KhBicarb | Dose::KhSoda => {
                "先用 1L RO 水完全溶解，再沿水流缓慢倒入或滴流。一天最多升 1 dKH；KH 与钙不要同时加，间隔 2 小时以上。"
            }
            Dose::CalciumDi | Dose::CalciumAnh => {
                "1L RO 水溶解后滴流加入。一天最多升 20 ppm；加钙前后 2 小时别加 KH 剂，否则会沉淀。"
            }
            Dose::Magnesium => {
                "1L RO 水溶解后缓慢加入。一天最多升 50 ppm。先补镁到 1250 以上，再调钙与 KH。"
            }
            _ => "严格按产品说明的剂量，先从一半开始，加完 2 小时复测。",
        };
        note(ui, tip);
    }

    fn tool_change(&mut self, ui: &mut Ui) {
        let c = &mut self.calc;
        field1(ui, "水体 L", &mut c.vol);
        field2(ui, "当前值", &mut c.cur, "新水值", &mut c.chg_new);
        field1(ui, "换水比例 %", &mut c.chg_pct);
        let vol = f(&c.vol);
        let cur = f(&c.cur);
        let nw = f(&c.chg_new);
        let pct = f(&c.chg_pct) / 100.0;
        let after = cur * (1.0 - pct) + nw * pct;
        let drop = if (cur - nw).abs() < 0.0001 {
            0.0
        } else {
            ((cur - after) / (cur - nw) * 100.0).max(0.0)
        };
        ui.add_space(10.0);
        big_result(ui, "换水后", &format!("{:.2}", after), "", CYAN());
        ui.add_space(8.0);
        rows(ui, &[
            ("换水量", format!("{:.1} L", vol * pct)),
            ("稀释效果", format!("降低 {:.1}%", drop)),
            ("降幅", format!("{:.2}", cur - after)),
        ]);
        ui.add_space(6.0);
        note(ui, "一次换水最多降 20–30%，想降更多要分几天做。换水的水温与盐度必须和缸里一致，新水要提前化盐并打气。");
    }

    fn tool_salt(&mut self, ui: &mut Ui) {
        let c = &mut self.calc;
        field2(ui, "目标 SG", &mut c.sg, "目标水量 L", &mut c.vol);
        field1(ui, "每升需盐 g（看盐桶）", &mut c.salt_g);
        let sg = f(&c.sg);
        let vol = f(&c.vol);
        let g = f(&c.salt_g);
        ui.add_space(10.0);
        big_result(ui, "需要海盐", &format!("{:.0}", g * vol), "g", CYAN());
        ui.add_space(8.0);
        rows(ui, &[
            ("对应盐度", format!("{:.1} ppt", salinity_ppt(sg))),
            ("单次配水量", format!("{:.1} L", vol)),
            ("盐度 1.023 ≈", format!("{:.1} ppt", salinity_ppt(1.023))),
            ("盐度 1.026 ≈", format!("{:.1} ppt", salinity_ppt(1.026))),
        ]);
        ui.add_space(6.0);
        note(ui, "SG 与 ppt 是近似换算（S ≈ 1340×(SG−1)），日常按盐桶标注的克数最准。配好的水要打气 2 小时以上、盐完全溶解且温度到 26℃ 再用。");
    }

    fn tool_consume(&mut self, ui: &mut Ui) {
        field2(ui, "上次测得", &mut self.calc.a, "这次测得", &mut self.calc.b);
        field1(ui, "间隔天数", &mut self.calc.days);
        field1(ui, "水体 L", &mut self.calc.vol);
        ui.add_space(6.0);
        let mut kind = self.calc.dose_kind;
        ui.horizontal_wrapped(|ui| {
            for (k, n) in [(Dose::KhBicarb, "KH·小苏打"), (Dose::CalciumDi, "钙·二水"), (Dose::Magnesium, "镁·六水")] {
                if pill(ui, n, kind == k, CYAN()) {
                    kind = k;
                }
            }
        });
        self.calc.dose_kind = kind;
        let d = f(&self.calc.days).max(1.0);
        let daily = (f(&self.calc.a) - f(&self.calc.b)) / d;
        let vol = f(&self.calc.vol);
        let per_day = (coef(kind) * daily * vol / 100.0).max(0.0);
        ui.add_space(10.0);
        big_result(ui, "每天消耗", &format!("{:.2}", daily), "", AMBER());
        ui.add_space(8.0);
        rows(ui, &[
            ("折合每天补", format!("{:.1} g", per_day)),
            ("一周需补", format!("{:.1} g", per_day * 7.0)),
            ("药剂", dose_name(kind).to_string()),
        ]);
        ui.add_space(6.0);
        note(ui, "两次测量之间不要补剂，否则算出来的是「消耗−补充」。测出速率后，把每天的量溶在 RO 水里用滴定泵或手动分次添加，比「低了才补」稳得多。");
    }

    fn tool_turn(&mut self, ui: &mut Ui) {
        let c = &mut self.calc;
        field1(ui, "水体 L", &mut c.vol);
        field1(ui, "水泵流量 L/h", &mut c.pump);
        let turn = if f(&c.vol) > 0.0 { f(&c.pump) / f(&c.vol) } else { 0.0 };
        ui.add_space(10.0);
        big_result(ui, "循环倍率", &format!("{:.0}", turn), "×/h", CYAN());
        ui.add_space(8.0);
        let (r, col) = if turn < 5.0 {
            ("偏弱：软体勉强，容易堆垃圾", AMBER())
        } else if turn < 15.0 {
            ("合适：软体与 LPS 的常规区间", GREEN())
        } else if turn < 40.0 {
            ("充足：SPS 也能用", CYAN())
        } else {
            ("偏强：注意别吹沙、别直吹珊瑚", AMBER())
        };
        ui.label(egui::RichText::new(r).size(11.5).color(col));
        ui.add_space(6.0);
        note(ui, "注意：厂商标的流量是零背压理想值，实际通常只有 60–70%。对厚沙缸来说，重要的不是倍率数字，而是沙面有没有被「扫过」。");
    }

    fn tool_heat(&mut self, ui: &mut Ui) {
        let c = &mut self.calc;
        field1(ui, "水体 L", &mut c.vol);
        field1(ui, "室温与目标温差 ℃", &mut c.dt);
        let w = f(&c.vol) * f(&c.dt) / 5.0;
        ui.add_space(10.0);
        big_result(ui, "建议功率", &format!("{:.0}", w), "W", CYAN());
        ui.add_space(8.0);
        rows(ui, &[
            ("保险起见选", format!("{:.0} W", (w * 1.3).ceil())),
            ("常见规格", "100 / 200 / 300 W".into()),
            ("温差 5℃ 时", format!("{:.0} W", f(&c.vol) / 5.0 * 5.0)),
        ]);
        ui.add_space(6.0);
        note(ui, "经验值：每升水配 1W 可应对 5℃ 温差。一定要配独立温控器——加热棒卡死是最常见的「煮鱼」原因。");
    }
}

// ---------------- 小控件 ----------------

fn field1(ui: &mut Ui, label: &str, val: &str) {
    let w = crate::theme::cw(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 56.0), Sense::hover());
    let p = ui.painter().clone();
    p.rect_filled(rect, egui::Rounding::same(12.0), CARD());
    p.rect_stroke(rect, egui::Rounding::same(12.0), Stroke::new(1.0, LINE()));
    p.text(Pos2::new(rect.left() + 12.0, rect.top() + 13.0), Align2::LEFT_CENTER, label, txt(9.5), MUTED());
    p.text(
        Pos2::new(rect.left() + 12.0, rect.top() + 36.0),
        Align2::LEFT_CENTER,
        if val.is_empty() { "点一下填写" } else { val },
        num(15.0),
        if val.is_empty() { MUTED() } else { TEXT() },
    );
    let r = ui.interact(rect, ui.id().with(("cf1", label)), Sense::click());
    ui.add_space(6.0);
    if r.clicked() {
        set_tap(label);
    }
}

fn field2(ui: &mut Ui, l1: &str, v1: &str, l2: &str, v2: &str) {
    let w = crate::theme::cw(ui);
    let half = (w - 8.0) / 2.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 56.0), Sense::hover());
    for (r, lab, val) in [
        (Rect::from_min_size(rect.min, Vec2::new(half, 56.0)), l1, v1),
        (Rect::from_min_size(Pos2::new(rect.left() + half + 8.0, rect.top()), Vec2::new(half, 56.0)), l2, v2),
    ] {
        let p = ui.painter().clone();
        p.rect_filled(r, egui::Rounding::same(12.0), CARD());
        p.rect_stroke(r, egui::Rounding::same(12.0), Stroke::new(1.0, LINE()));
        p.text(Pos2::new(r.left() + 12.0, r.top() + 13.0), Align2::LEFT_CENTER, lab, txt(9.5), MUTED());
        p.text(
            Pos2::new(r.left() + 12.0, r.top() + 36.0),
            Align2::LEFT_CENTER,
            if val.is_empty() { "点一下填写" } else { val },
            num(15.0),
            if val.is_empty() { MUTED() } else { TEXT() },
        );
        if ui.interact(r, ui.id().with(("cf2", lab)), Sense::click()).clicked() {
            set_tap(lab);
        }
    }
    ui.add_space(6.0);
}

// ---------- 输入回调 ----------
static TAP: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

fn set_tap(l: &str) {
    if let Ok(mut t) = TAP.lock() {
        *t = Some(l.to_string());
    }
}

pub fn take_tap() -> Option<String> {
    TAP.lock().ok().and_then(|mut t| t.take())
}

pub fn field_of(c: &CalcState, label: &str) -> String {
    match label {
        "长 cm" => c.l.clone(),
        "宽 cm" => c.w.clone(),
        "高 cm" => c.h.clone(),
        "离缸沿 cm" => c.gap.clone(),
        "沙层 cm" => c.sand.clone(),
        "活石 kg" => c.rock.clone(),
        "玻璃厚度 mm" => c.glass.clone(),
        "隔水层 cm" => c.plenum.clone(),
        "底滤 L" => c.sump.clone(),
        "藻缸/藻盒 L" => c.refg.clone(),
        "水体 L" => c.vol.clone(),
        "当前值" => c.cur.clone(),
        "目标值" => c.tgt.clone(),
        "每 100L 升 1 单位需 ml" => c.generic_ml.clone(),
        "上次测得" => c.a.clone(),
        "这次测得" => c.b.clone(),
        "间隔天数" => c.days.clone(),
        "换水比例 %" => c.chg_pct.clone(),
        "新水值" => c.chg_new.clone(),
        "当前 SG" => c.sg.clone(),
        "每升需盐 g" => c.salt_g.clone(),
        "水泵流量 L/h" => c.pump.clone(),
        "室温与目标温差 ℃" => c.dt.clone(),
        _ => String::new(),
    }
}

pub fn set_field(c: &mut CalcState, label: &str, s: String) {
    match label {
        "长 cm" => c.l = s,
        "宽 cm" => c.w = s,
        "高 cm" => c.h = s,
        "离缸沿 cm" => c.gap = s,
        "沙层 cm" => c.sand = s,
        "活石 kg" => c.rock = s,
        "玻璃厚度 mm" => c.glass = s,
        "隔水层 cm" => c.plenum = s,
        "底滤 L" => c.sump = s,
        "藻缸/藻盒 L" => c.refg = s,
        "水体 L" => c.vol = s,
        "当前值" => c.cur = s,
        "目标值" => c.tgt = s,
        "每 100L 升 1 单位需 ml" => c.generic_ml = s,
        "上次测得" => c.a = s,
        "这次测得" => c.b = s,
        "间隔天数" => c.days = s,
        "换水比例 %" => c.chg_pct = s,
        "新水值" => c.chg_new = s,
        "当前 SG" => c.sg = s,
        "每升需盐 g" => c.salt_g = s,
        "水泵流量 L/h" => c.pump = s,
        "室温与目标温差 ℃" => c.dt = s,
        _ => {}
    }
}

fn big_result(ui: &mut Ui, label: &str, value: &str, unit: &str, color: egui::Color32) {
    let w = crate::theme::cw(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 84.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, egui::Rounding::same(16.0), set_alpha(color, 0.08));
    p.rect_stroke(rect, egui::Rounding::same(16.0), Stroke::new(1.0, set_alpha(color, 0.25)));
    p.text(Pos2::new(rect.left() + 18.0, rect.top() + 20.0), Align2::LEFT_CENTER, label, txt(10.0), MUTED());
    p.text(Pos2::new(rect.left() + 18.0, rect.top() + 50.0), Align2::LEFT_CENTER, value, num_b(30.0), color);
    let wv = p.layout_no_wrap(value.to_string(), num_b(30.0), color).size().x;
    p.text(Pos2::new(rect.left() + 24.0 + wv, rect.top() + 56.0), Align2::LEFT_CENTER, unit, txt(11.0), MUTED());
}

fn rows(ui: &mut Ui, items: &[(&str, String)]) {
    for (k, v) in items {
        let w = crate::theme::cw(ui);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
        let p = ui.painter();
        p.text(Pos2::new(rect.left() + 2.0, rect.center().y), Align2::LEFT_CENTER, *k, txt(10.5), MUTED());
        p.text(Pos2::new(rect.right() - 2.0, rect.center().y), Align2::RIGHT_CENTER, v, num(11.5), TEXT());
    }
}

fn note(ui: &mut Ui, s: &str) {
    ui.add_space(8.0);
    let w = crate::theme::cw(ui);
    let p = ui.painter();
    let g = wrap(p, s, txt(10.0), MUTED(), w - 20.0);
    let h = g.size().y + 20.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, egui::Rounding::same(10.0), SUNKEN());
    p.galley(Pos2::new(rect.left() + 10.0, rect.top() + 10.0), g, MUTED());
}
