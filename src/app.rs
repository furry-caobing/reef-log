//! 应用主体：状态、导航、概览、鱼缸管理、笔记
use egui::Color32;
use crate::catalog::{self, Kind, Tier};
use crate::model::*;
use crate::params::{Group, Status};
use crate::theme::*;
use crate::widgets::*;
use egui::{Align2, Pos2, Rect, Sense, Stroke, Ui, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Overview,
    Water,
    Life,
    Device,
    More,
}

impl Tab {
    pub fn all() -> [Tab; 5] {
        [Tab::Overview, Tab::Water, Tab::Life, Tab::Device, Tab::More]
    }
    pub fn label(self) -> &'static str {
        match self {
            Tab::Overview => "概览",
            Tab::Water => "水质",
            Tab::Life => "生物",
            Tab::Device => "设备",
            Tab::More => "更多",
        }
    }
    pub fn icon(self) -> Icon {
        match self {
            Tab::Overview => Icon::Home,
            Tab::Water => Icon::Drop,
            Tab::Life => Icon::Fish,
            Tab::Device => Icon::Sliders,
            Tab::More => Icon::More,
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum View {
    Tabs,
    Param(&'static str),
    Life(&'static str),
    Disease(&'static str),
    TankForm(usize),
    Calc,
    Journal,
    Day(usize),
    Plan,
    Calendar,
    Devices,
    DeviceEdit(usize),
    Theme,
}

#[derive(Clone, PartialEq)]
pub enum Target {
    Param(&'static str),
    Tank(usize),
    DevName(usize),
    DevField(usize, usize),
    DevNote(usize),
    Note,
    Search,
    Chan(usize),
    CalcField(String),
}

pub struct App {
    pub store: Store,
    pub tab: Tab,
    pub view: View,
    pub t0: f64,

    pub wg: Option<Group>,
    pub edit_text: String,
    pub edit_val: f32,

    pub life_kind: Option<Kind>,
    pub life_q: String,
    pub life_mine: bool,
    pub life_open: Option<&'static str>,
    pub dis_open: Option<&'static str>,

    pub note_buf: String,
    pub note_tag: usize,

    pub form_name: String,
    pub form_len: String,
    pub form_wid: String,
    pub form_hei: String,
    pub form_sand: String,
    pub form_vol: String,
    pub form_date: String,
    pub form_plenum: String,
    pub form_sump: String,
    pub form_refugia: String,
    pub form_glass: String,

    pub add_species: Option<&'static str>,
    pub edit_key: String,
    pub calc: crate::calc::CalcState,
    pub last_theme: (usize, u8, bool),
    pub last_dark: bool,
    pub press_t: Option<f64>,
    pub glass_drag: bool,
    pub form_sys: Sys,
    pub form_stage: Stage,
    pub view_date: Option<String>,
    pub cal_month: (i32, u32),
    pub tab_mem: [Option<View>; 5],
    pub hist: Vec<(Tab, View)>,
    pub sw_x: f32,
    pub sw_y: f32,
    pub sw_start: Option<egui::Pos2>,
    pub sw_side: i32,
    pub flash_t: Option<f64>,
    pub back_dir: bool,
    pub prev: Option<(Tab, View)>,
    pub pending: Option<(i32, Target)>,
    pub last_saved: String,
    pub last_write: f64,
    pub data_msg: String,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        crate::theme::install(&cc.egui_ctx);
        #[cfg(target_os = "android")]
        {
            let _ = crate::CTX.set(cc.egui_ctx.clone());
        }
        let store = Store::load_file().unwrap_or_else(|| Store::load(cc.storage));
        let store_snapshot = serde_json::to_string(&store).unwrap_or_default();
        let t = store.tank().phase();
        let mut app = App {
            store,
            tab: Tab::Overview,
            view: View::Tabs,
            t0: 0.0,
            wg: None,
            edit_text: String::new(),
            edit_val: 0.0,
            life_kind: None,
            life_q: String::new(),
            life_mine: false,
            life_open: None,
            dis_open: None,
            note_buf: String::new(),
            note_tag: 0,
            form_name: String::new(),
            form_len: String::new(),
            form_wid: String::new(),
            form_hei: String::new(),
            form_sand: String::new(),
            form_vol: String::new(),
            form_date: String::new(),
            form_plenum: String::new(),
            form_sump: String::new(),
            form_refugia: String::new(),
            form_glass: String::new(),
            add_species: None,
            edit_key: String::new(),
            calc: Default::default(),
            last_theme: (99, 9, false),
            last_dark: true,
            press_t: None,
            glass_drag: false,
            form_sys: Sys::Jb,
            form_stage: Stage::Cycling,
            view_date: None,
            cal_month: { let n = chrono::Local::now(); (chrono::Datelike::year(&n), chrono::Datelike::month(&n)) },
            tab_mem: [None, None, None, None, None],
            hist: Vec::new(),
            sw_x: 0.0,
            sw_y: 0.0,
            sw_start: None,
            sw_side: 0,
            flash_t: None,
            back_dir: false,
            prev: None,
            pending: None,
            last_saved: store_snapshot.clone(),
            last_write: 0.0,
            data_msg: String::new(),
        }
        .with_phase(t);

        if std::env::var("REEF_DEMO").is_ok() {
            app.seed_demo();
        }
        if let Ok(v) = std::env::var("REEF_TAB") {
            app.tab = match v.as_str() {
                "water" => Tab::Water,
                "life" => Tab::Life,
                "device" => Tab::Device,
                "more" => Tab::More,
                _ => Tab::Overview,
            };
        }
        if let Ok(v) = std::env::var("REEF_VIEW") {
            if let Some(k) = v.strip_prefix("param:") {
                if crate::params::by_key(k).is_some() {
                    let kk: &'static str = crate::params::by_key(k).unwrap().key;
                    app.view = View::Param(kk);
                    app.edit_key = String::new();
                }
            } else if v == "life" {
                app.view = View::Life("榔头");
            } else if v == "disease" {
                app.view = View::Disease("ich");
            } else if v == "calc" {
                app.view = View::Calc;
            }
        }
        app
    }

    fn seed_demo(&mut self) {
        let t = self.store.tank_mut();
        t.started = "2026-11-17".into();
        t.logs = vec![
            LogEntry {
                date: "2026-11-17".into(),
                vals: vec![("sg".into(), 1.025), ("temp".into(), 25.8), ("kh".into(), 7.6), ("ph".into(), 8.12)],
                note: String::new(),
            },
            LogEntry {
                date: "2026-11-24".into(),
                vals: vec![
                    ("sg".into(), 1.026),
                    ("temp".into(), 26.2),
                    ("kh".into(), 8.2),
                    ("ca".into(), 425.0),
                    ("mg".into(), 1310.0),
                    ("no3".into(), 12.0),
                    ("po4".into(), 0.04),
                    ("ph".into(), 8.21),
                ],
                note: String::new(),
            },
            LogEntry {
                date: "2026-11-30".into(),
                vals: vec![
                    ("sg".into(), 1.024),
                    ("temp".into(), 25.4),
                    ("kh".into(), 6.4),
                    ("ca".into(), 388.0),
                    ("mg".into(), 1240.0),
                    ("no3".into(), 18.0),
                    ("po4".into(), 0.08),
                    ("cu".into(), 0.0),
                    ("i".into(), 0.05),
                ],
                note: String::new(),
            },
        ];
        t.notes = vec![
            Note { date: "2026-11-24".into(), tag: "观察".into(), text: "褐藻开始退，玻璃上出现零星的紫点，应该是钙藻。".into() },
            Note { date: "2026-11-29".into(), tag: "异常".into(), text: "KH 掉得比预期快，一天掉 0.4，先查是不是藻盒灯开太久了。".into() },
        ];
        t.owned = vec![
            Owned { species: "公子小丑".into(), added: "2026-11-24".into(), qty: 2, note: "都开口了".into() },
            Owned { species: "钟螺".into(), added: "2026-11-24".into(), qty: 4, note: String::new() },
            Owned { species: "菇类".into(), added: "2026-11-27".into(), qty: 1, note: "红色".into() },
        ];
        t.light = LightCfg::preset("K7 Pro IV 100W", Phase::C);
    }

    fn with_phase(mut self, _p: Phase) -> Self {
        self
    }

    pub fn go(&mut self, ctx: &egui::Context, v: View) {
        self.prev = Some((self.tab, self.view.clone()));
        self.push_hist();
        self.back_dir = false;
        self.view = v;
        self.t0 = ctx.input(|i| i.time);
        ctx.request_repaint();
    }

    pub fn set_tab(&mut self, ctx: &egui::Context, t: Tab) {
        if self.tab == t {
            return;
        }
        self.prev = Some((self.tab, self.view.clone()));
        self.push_hist();
        let old = self.tab as usize;
        self.tab_mem[old] = if matches!(self.view, View::Tabs) {
            None
        } else {
            Some(self.view.clone())
        };
        self.tab = t;
        self.view = self.tab_mem[t as usize].clone().unwrap_or(View::Tabs);
        self.t0 = ctx.input(|i| i.time);
    }

    /// 内容进入动画的纵向偏移
    fn slide(&self, ctx: &egui::Context) -> f32 {
        let t = (ctx.input(|i| i.time) - self.t0) as f32;
        if t >= 0.30 {
            return 0.0;
        }
        ctx.request_repaint();
        let k = 1.0 - (t / 0.30).clamp(0.0, 1.0);
        let e = k * k;
        22.0 * e
    }

    // ---------------------------------------------------------------
    pub fn ui(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_input();
        {
            let j = serde_json::to_string(&self.store).unwrap_or_default();
            let now = ctx.input(|i| i.time);
            let closing = ctx.input(|i| i.viewport().close_requested());
            if j != self.last_saved && (now - self.last_write > 0.35 || closing) {
                self.last_saved = j;
                self.last_write = now;
                self.store.save_file();
            }
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            if !self.hist.is_empty() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.flash_t = Some(ctx.input(|i| i.time));
                self.back(ctx);
            }
        }
        #[cfg(target_os = "android")]
        if crate::BACK_REQ.swap(false, std::sync::atomic::Ordering::SeqCst) {
            if !self.hist.is_empty() {
                self.back(ctx);
            }
        }

        if ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { key: egui::Key::Escape, pressed: true, .. }))) {
            self.back(ctx);
        }

        let hour = crate::settings::hour_now();
        let pal = self.store.theme.palette(hour);
        crate::theme::set(pal);
        let sig = (self.store.theme.preset, self.store.theme.mode, pal.dark);
        if self.last_theme != sig || self.last_dark != pal.dark {
            self.last_theme = sig;
            self.last_dark = pal.dark;
            crate::theme::apply_style(ctx);
        }

        crate::theme::set_cw(ctx.available_rect().width() - 30.0);
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG0()))
            .show(ctx, |ui| {
                paint_backdrop(ui);
                let off = self.slide(ctx);
                let t = ((ctx.input(|i| i.time) as f32) - (self.t0 as f32)) / 0.30;
                let w = ctx.available_rect().width();
                let top = crate::nav::safe_top();
                if t >= 1.0 {
                    self.prev = None;
                }
                let same = self
                    .prev
                    .as_ref()
                    .map(|(pt, pv)| *pt == self.tab && *pv == self.view)
                    .unwrap_or(true);
                if t < 1.0 && self.prev.is_some() && !same {
                    ctx.request_repaint();
                    let k = t.clamp(0.0, 1.0);
                    let e = 1.0 - (1.0 - k).powi(3);
                    let (pt, pv) = self.prev.clone().unwrap();
                    let idx_old = pt as i32;
                    let idx_new = self.tab as i32;
                    let tab_switch = matches!(pv, View::Tabs) && matches!(self.view, View::Tabs) && idx_new != idx_old;
                    let dir: f32 = if tab_switch {
                        if idx_new > idx_old { 1.0 } else { -1.0 }
                    } else if self.back_dir {
                        -1.0
                    } else {
                        1.0
                    };
                    let full = ui.available_rect_before_wrap();
                    let body = egui::Rect::from_min_max(
                        egui::Pos2::new(full.left(), full.top() + top + 6.0),
                        full.max,
                    );
                    ui.set_clip_rect(body);
                    {
                        let old_rect = body.translate(egui::vec2(-dir * w * 0.55 * e, 0.0));
                        crate::theme::paint_page_bg(ui, old_rect);
                        let mut ch = ui.child_ui(
                            body.translate(egui::vec2(-dir * w * 0.55 * e, 0.0)),
                            egui::Layout::top_down(egui::Align::Min),
                        );
                        ch.set_clip_rect(body);
                        egui::Frame::none()
                            .inner_margin(egui::Margin { left: 15.0, right: 15.0, top: 0.0, bottom: 0.0 })
                            .show(&mut ch, |ui| {
                                ui.set_width(crate::theme::cw(ui));
                                self.render_page(ui, pt, pv);
                            });
                    }
                    {
                        let new_rect = body.translate(egui::vec2(dir * w * (1.0 - e), 0.0));
                        crate::theme::paint_page_bg(ui, new_rect);
                        let mut ch = ui.child_ui(
                            body.translate(egui::vec2(dir * w * (1.0 - e), 0.0)),
                            egui::Layout::top_down(egui::Align::Min),
                        );
                        ch.set_clip_rect(body);
                        egui::Frame::none()
                            .inner_margin(egui::Margin { left: 15.0, right: 15.0, top: 0.0, bottom: 0.0 })
                            .show(&mut ch, |ui| {
                                ui.set_width(crate::theme::cw(ui));
                                self.body(ui);
                            });
                    }
                } else {
                    egui::ScrollArea::vertical()
                        .id_source(self.view_key())
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add_space(6.0 + off + crate::nav::safe_top());
                            egui::Frame::none()
                                .inner_margin(egui::Margin { left: 15.0, right: 15.0, top: 0.0, bottom: 0.0 })
                                .show(ui, |ui| {
                                    ui.set_width(crate::theme::cw(ui));
                                    self.body(ui);
                                });
                            ui.add_space(120.0);
                        });
                }

            });
        if let Ok(mut q) = crate::IMPORT_QUEUE.lock() {
            if let Some(j) = q.pop() {
                match serde_json::from_str::<Store>(&j) {
                    Ok(s) => {
                        self.store = s;
                        self.store.save_file();
                        self.data_msg = "已从文件恢复".into();
                    }
                    Err(e) => self.data_msg = format!("文件格式不对：{}", e),
                }
            }
        }
        if let Some(l) = crate::calc::take_tap() {
            let init = crate::calc::field_of(&self.calc, &l);
            self.ask(Target::CalcField(l.clone()), &l, &init, true);
        }
        self.nav_overlay(ctx);
    }

    fn render_page(&mut self, ui: &mut egui::Ui, tab: Tab, view: View) {
        let (ct, cv) = (self.tab, self.view.clone());
        self.tab = tab;
        self.view = view;
        self.body(ui);
        self.tab = ct;
        self.view = cv;
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        match self.view.clone() {
            View::Tabs => match self.tab {
                Tab::Overview => self.view_overview(ui),
                Tab::Water => self.view_water(ui),
                Tab::Life => self.view_life(ui),
                Tab::Device => self.view_device(ui),
                Tab::More => self.view_more(ui),
            },
            View::Param(k) => self.view_param(ui, k),
            View::Life(n) => self.view_life_detail(ui, n),
            View::Disease(d) => self.view_disease(ui, d),
            View::TankForm(i) => self.view_tank_form(ui, i),
            View::Calc => self.view_calc(ui),
            View::Journal => self.view_journal(ui),
            View::Day(i) => self.view_day(ui, i),
            View::Theme => self.view_theme(ui),
            View::Plan => self.view_plan(ui),
            View::Calendar => self.view_calendar(ui),
            View::Devices => self.view_devices(ui),
            View::DeviceEdit(i) => self.view_device_edit(ui, i),
        }
    }

    fn nav_bar(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let r = ui.max_rect();
        let p = ui.painter();
        p.rect_filled(r, egui::Rounding::ZERO, BG0());
        p.line_segment(
            [Pos2::new(r.left() + 20.0, r.top()), Pos2::new(r.right() - 20.0, r.top())],
            Stroke::new(1.0, LINE()),
        );
        let n = 5.0;
        let cw = r.width() / n;
        let mut hit = None;
        for (i, t) in Tab::all().iter().enumerate() {
            let cr = Rect::from_min_size(Pos2::new(r.left() + cw * i as f32, r.top()), Vec2::new(cw, r.height()));
            let resp = ui.interact(cr, egui::Id::new(("nav", i)), Sense::click());
            let active = self.tab == *t && self.view == View::Tabs;
            let c = if active { CYAN() } else if resp.hovered() { TEXT() } else { MUTED() };
            let icon_rect = Rect::from_center_size(Pos2::new(cr.center().x, cr.top() + 24.0), Vec2::splat(22.0));
            icon(p, icon_rect, t.icon(), c, active);
            p.text(
                Pos2::new(cr.center().x, cr.top() + 44.0),
                Align2::CENTER_CENTER,
                t.label(),
                txt(10.0),
                c,
            );
            if active {
                p.circle_filled(Pos2::new(cr.center().x, cr.top() + 8.0), 2.0, CYAN());
            }
            if resp.clicked() {
                hit = Some(*t);
            }
        }
        if let Some(t) = hit {
            self.set_tab(ctx, t);
        }
    }

    // ---------------------------------------------------------------
    //  概览
    // ---------------------------------------------------------------
    fn view_overview(&mut self, ui: &mut Ui) {
        self.top_bar(ui);

        let tank = self.store.tank().clone();
        let week = tank.week();
        let phase = tank.phase();
        let vol = tank.volume;

        // 主卡
        let h = 186.0;
        let (rect, _) = shell(ui, h, Sense::hover(), CARD(), LINE(), 18.0);
        let p = ui.painter().clone();
        p.text(
            Pos2::new(rect.left() + 18.0, rect.top() + 22.0),
            Align2::LEFT_CENTER,
            &tank.name,
            txt(if tank.name.chars().count() > 16 { 12.0 } else if tank.name.chars().count() > 12 { 13.5 } else { 15.0 }),
            TEXT(),
        );
        p.text(
            Pos2::new(rect.left() + 18.0, rect.top() + 42.0),
            Align2::LEFT_CENTER,
            format!("{} · {}", tank.sys.label(), if tank.sys.has_stage() { tank.stage.label() } else { "随时可用" }),
            txt(10.5),
            MUTED(),
        );

        // 环
        let ring_c = Pos2::new(rect.right() - 62.0, rect.top() + 60.0);
        let frac = (week as f32 / 24.0).clamp(0.02, 1.0);
        let r = 34.0;
        let start = std::f32::consts::FRAC_PI_2 * 3.0;
        p.add(egui::Shape::circle_stroke(ring_c, r, Stroke::new(5.0, TRACK())));
        let n = 64;
        let mut prev: Option<Pos2> = None;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            if t > frac {
                break;
            }
            let a = start + t * std::f32::consts::TAU;
            let pt = Pos2::new(ring_c.x + a.cos() * r, ring_c.y + a.sin() * r);
            if let Some(q) = prev {
                p.line_segment([q, pt], Stroke::new(5.0, lerp_color(CYAN(), VIOLET(), t)));
            }
            prev = Some(pt);
        }
        p.text(ring_c + Vec2::new(0.0, -4.0), Align2::CENTER_CENTER, if tank.stage == Stage::Running { format!("{}", tank.day()) } else { format!("W{}", week) }, num_b(20.0), TEXT());
        p.text(ring_c + Vec2::new(0.0, 15.0), Align2::CENTER_CENTER, if tank.stage == Stage::Running { "天" } else if tank.sys.has_stage() { "24 周" } else { "天" }, txt(9.0), MUTED());
        let ring_rect = Rect::from_center_size(ring_c, Vec2::splat(78.0));
        if ui.interact(ring_rect, egui::Id::new("ring_cal"), Sense::click()).clicked() {
            self.go(ui.ctx(), View::Calendar);
            return;
        }

        // 阶段
        let chips_y = rect.top() + 74.0;
        let mut x = rect.left() + 18.0;
        let mut chips: Vec<(String, Color32)> = vec![(format!("第 {} 天", tank.day()), CYAN())];
        if tank.sys.has_stage() {
            chips.push((if tank.stage == Stage::Cycling { phase.label().to_string() } else { "稳定运行".to_string() }, VIOLET()));
        }
        for (txt_s, col) in chips {
            let g = p.layout_no_wrap(txt_s.clone(), txt(10.5), col);
            let w = g.size().x + 18.0;
            let cr = Rect::from_min_size(Pos2::new(x, chips_y), Vec2::new(w, 22.0));
            p.rect_filled(cr, egui::Rounding::same(11.0), set_alpha(col, 0.12));
            p.rect_stroke(cr, egui::Rounding::same(11.0), Stroke::new(1.0, set_alpha(col, 0.3)));
            p.galley(cr.min + Vec2::new(9.0, 4.0), g, col);
            x += w + 8.0;
        }
        {
            let dim = format!(
                "{}×{}×{} cm · 玻璃 {:.0}mm · 隔水层 {:.0}cm · {}L",
                tank.len, tank.wid, tank.hei, tank.glass_mm, tank.plenum, vol
            );
            p.text(
                Pos2::new(rect.left() + 18.0, rect.bottom() - 80.0),
                Align2::LEFT_CENTER,
                dim,
                txt(9.5),
                MUTED(),
            );
        }

        p.text(
            Pos2::new(rect.left() + 18.0, rect.bottom() - 62.0),
            Align2::LEFT_CENTER,
            tank.sys.desc(),
            txt(10.0),
            DIM(),
        );

        // 三格数据
        let stats = [
            ("水体", format!("{:.0}", vol), "L"),
            ("厚沙", format!("{:.1}", tank.sand), "cm"),
            ("灯", format!("{:.0}%", watts(tank.light.ch)), ""),
        ];
        let base_y = rect.bottom() - 22.0;
        for (i, (k, v, u)) in stats.iter().enumerate() {
            let cx = rect.left() + 18.0 + i as f32 * 96.0;
            p.text(Pos2::new(cx, base_y - 17.0), Align2::LEFT_CENTER, *k, txt(9.5), MUTED());
            p.text(Pos2::new(cx, base_y + 4.0), Align2::LEFT_CENTER, v, num_b(16.0), TEXT());
            if !u.is_empty() {
                let w = p.layout_no_wrap(v.clone(), num_b(16.0), TEXT()).size().x;
                p.text(Pos2::new(cx + w + 3.0, base_y + 6.0), Align2::LEFT_CENTER, *u, txt(9.0), MUTED());
            }
        }

        // 警报
        self.alerts(ui);

        // 关键参数
        section(ui, "关键参数", Some("点击进入水质"));
        let keys = ["kh", "no3", "sg", "temp"];
        let mut open: Option<&'static str> = None;
        let avail = crate::theme::cw(ui);
        let tw = (avail - 10.0) / 2.0;
        for row in 0..2 {
            ui.horizontal(|ui| {
                for col in 0..2 {
                    let k = keys[row * 2 + col];
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(tw, 74.0), Sense::click());
                    let v = self.store.tank().value_on(k, &self.current_date());
                    draw_mini_param(ui, r, resp.hovered(), k, v);
                    if resp.clicked() {
                        open = Some(k);
                    }
                    ui.add_space(if col == 0 { 10.0 } else { 0.0 });
                }
            });
            ui.add_space(10.0);
        }
        if let Some(k) = open {
            self.go(ui.ctx(), View::Param(k));
        }

        // 当前计划
        let steps = crate::model::plan(tank.sys, tank.stage);
        let cur = current_step(&tank);
        let step = &steps[cur.min(steps.len() - 1)];
        section(ui, "当前计划", Some(&format!("{} · {}", tank.sys.label(), step.range)));
        let h = 26.0 + step.tasks.len() as f32 * 30.0 + 24.0;
        let (rect, resp) = shell(ui, h, Sense::click(), CARD(), LINE(), 16.0);
        {
            let p = ui.painter().clone();
            p.text(
                Pos2::new(rect.left() + 18.0, rect.top() + 20.0),
                Align2::LEFT_CENTER,
                step.title,
                txt(12.5),
                CYAN(),
            );
            for (i, t) in step.tasks.iter().enumerate() {
                let y = rect.top() + 46.0 + i as f32 * 30.0;
                p.circle_filled(Pos2::new(rect.left() + 18.0, y), 2.5, CYAN());
                p.text(Pos2::new(rect.left() + 28.0, y), Align2::LEFT_CENTER, *t, txt(10.5), TEXT());
            }
            p.text(
                Pos2::new(rect.right() - 16.0, rect.bottom() - 13.0),
                Align2::RIGHT_CENTER,
                "查看完整计划 ›",
                txt(9.5),
                MUTED(),
            );
        }
        if resp.clicked() {
            self.go(ui.ctx(), View::Plan);
        }

        // 最近
        section(ui, "最近动态", None);
        if tank.notes.is_empty() && tank.logs.is_empty() {
            let (rect, _) = shell(ui, 58.0, Sense::hover(), CARD(), LINE(), 16.0);
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                "还没有记录 · 去「水质」记下第一个数",
                txt(11.0),
                MUTED(),
            );
        } else {
            let mut items: Vec<(String, String)> = Vec::new();
            for n in tank.notes.iter().rev().take(3) {
                items.push((n.date.clone(), n.text.clone()));
            }
            if items.is_empty() {
                if let Some(l) = tank.last_log() {
                    items.push((l.date.clone(), format!("记录了 {} 项水质指标", l.vals.len())));
                }
            }
            let h = 14.0 + items.len() as f32 * 34.0;
            let (rect, _) = shell(ui, h, Sense::hover(), CARD(), LINE(), 16.0);
            let p = ui.painter().clone();
            for (i, (d, t)) in items.iter().enumerate() {
                let y = rect.top() + 24.0 + i as f32 * 34.0;
                p.text(Pos2::new(rect.left() + 18.0, y), Align2::LEFT_CENTER, fmt_date_cn(d), txt(10.0), MUTED());
                p.text(Pos2::new(rect.left() + 82.0, y), Align2::LEFT_CENTER, t, txt(11.0), DIM());
            }
        }
    }

    fn alerts(&mut self, ui: &mut Ui) {
        let tank = self.store.tank();
        let date = self.current_date();
        let mut bad: Vec<(&'static str, f32, Status)> = Vec::new();
        for d in crate::params::PARAMS {
            if let Some(v) = tank.value_on(d.key, &date) {
                let s = d.status(v);
                if s == Status::Danger || s == Status::High || s == Status::Low {
                    bad.push((d.name, v, s));
                }
            }
        }
        if bad.is_empty() {
            return;
        }
        let h = 22.0 + bad.len().min(3) as f32 * 22.0;
        let (rect, _) = shell(ui, h, Sense::hover(), set_alpha(AMBER(), 0.08), set_alpha(AMBER(), 0.28), 14.0);
        let p = ui.painter().clone();
        p.text(
            Pos2::new(rect.left() + 16.0, rect.top() + 16.0),
            Align2::LEFT_CENTER,
            "需要关注",
            txt(11.0),
            AMBER(),
        );
        for (i, (n, v, s)) in bad.iter().take(3).enumerate() {
            let y = rect.top() + 38.0 + i as f32 * 22.0;
            p.text(Pos2::new(rect.left() + 16.0, y), Align2::LEFT_CENTER, *n, txt(10.5), DIM());
            p.text(
                Pos2::new(rect.left() + 90.0, y),
                Align2::LEFT_CENTER,
                format!("{:.2}  {}", v, s.label()),
                txt(10.5),
                s.color(),
            );
        }
        ui.add_space(10.0);
    }

    pub fn top_bar(&mut self, ui: &mut Ui) {
        let w = crate::theme::cw(ui);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 46.0), Sense::hover());
        let p = ui.painter().clone();
        p.text(
            Pos2::new(rect.left(), rect.top() + 18.0),
            Align2::LEFT_CENTER,
            "礁石日志",
            txt(19.0),
            TEXT(),
        );
        p.text(
            Pos2::new(rect.left(), rect.top() + 36.0),
            Align2::LEFT_CENTER,
            "REEF LOG · furry_caobing · DeepSeek V4.1 Flash Max",
            txt(8.5),
            MUTED(),
        );

        // 鱼缸切换
        let name = self.store.tank().name.clone();
        let short: String = if name.chars().count() > 7 {
            name.chars().take(7).collect::<String>() + "…"
        } else {
            name.clone()
        };
        let g = p.layout_no_wrap(short, txt(10.5), CYAN());
        let bw = (g.size().x + 34.0).min(132.0);
        let br = Rect::from_min_size(
            Pos2::new(rect.right() - bw, rect.top() + 8.0),
            Vec2::new(bw, 26.0),
        );
        let resp = ui.interact(br, egui::Id::new("tank_switch"), Sense::click());
        p.rect_filled(br, egui::Rounding::same(13.0), set_alpha(CYAN(), 0.10));
        p.rect_stroke(br, egui::Rounding::same(13.0), Stroke::new(1.0, set_alpha(CYAN(), 0.35)));
        p.circle_filled(Pos2::new(br.left() + 11.0, br.center().y), 3.0, CYAN());
        p.galley(Pos2::new(br.left() + 20.0, br.center().y - 7.0), g, CYAN());

        if resp.clicked() {
            let n = self.store.tanks.len();
            self.store.active = (self.store.active + 1) % n;
        }
    }

    // ---------------------------------------------------------------
    //  更多
    // ---------------------------------------------------------------
    fn view_more(&mut self, ui: &mut Ui) {
        self.top_bar(ui);
        section(ui, "我的鱼缸", Some(&format!("{} 个", self.store.tanks.len())));

        let mut switch_to: Option<usize> = None;
        let mut edit: Option<usize> = None;
        let n = self.store.tanks.len();
        for i in 0..n {
            let t = &self.store.tanks[i];
            let active = i == self.store.active;
            let (rect, resp) = shell(
                ui,
                62.0,
                Sense::click(),
                if active { set_alpha(CYAN(), 0.07) } else { CARD() },
                if active { set_alpha(CYAN(), 0.30) } else { LINE() },
                14.0,
            );
            let p = ui.painter().clone();
            p.text(
                Pos2::new(rect.left() + 16.0, rect.top() + 22.0),
                Align2::LEFT_CENTER,
                &t.name,
                txt(12.5),
                TEXT(),
            );
            p.text(
                Pos2::new(rect.left() + 16.0, rect.top() + 42.0),
                Align2::LEFT_CENTER,
                format!("{}×{}×{}cm · {:.0}L · {}", t.len, t.wid, t.hei, t.volume, t.method),
                txt(9.5),
                MUTED(),
            );
            if active {
                p.text(
                    Pos2::new(rect.right() - 16.0, rect.top() + 22.0),
                    Align2::RIGHT_CENTER,
                    "使用中",
                    txt(10.0),
                    CYAN(),
                );
            }
            if resp.clicked() {
                switch_to = Some(i);
            }
            // 编辑按钮
            let er = Rect::from_min_size(Pos2::new(rect.right() - 60.0, rect.bottom() - 26.0), Vec2::new(46.0, 20.0));
            let eresp = ui.interact(er, egui::Id::new(("edit", i)), Sense::click());
            p.text(er.center(), Align2::CENTER_CENTER, "编辑", txt(9.5), if eresp.hovered() { CYAN() } else { MUTED() });
            if eresp.clicked() {
                edit = Some(i);
            }
            ui.add_space(8.0);
        }
        if ghost(ui, "＋ 新建海缸", DIM(), 40.0) {
            self.form_reset(None);
            self.go(ui.ctx(), View::TankForm(usize::MAX));
        }
        if let Some(i) = switch_to {
            self.store.active = i;
        }
        if let Some(i) = edit {
            self.form_reset(Some(i));
            self.go(ui.ctx(), View::TankForm(i));
        }

        // 笔记
        section(ui, "笔记", Some("记录状态 / 异常 / 换水"));
        let tags = ["观察", "换水", "入缸", "异常"];
        ui.horizontal_wrapped(|ui| {
            for (i, t) in tags.iter().enumerate() {
                if pill(ui, t, self.note_tag == i, if i == 3 { RED() } else { CYAN() }) {
                    self.note_tag = i;
                }
            }
        });
        ui.add_space(6.0);
        let (rect, _) = shell(ui, 84.0, Sense::hover(), CARD(), LINE(), 14.0);
        let mut child = ui.child_ui(rect.shrink(12.0), egui::Layout::top_down(egui::Align::LEFT));
        child.add(
            egui::TextEdit::multiline(&mut self.note_buf)
                .font(egui::FontId::proportional(12.0))
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .hint_text("今天观察到什么？")
                .frame(false),
        );
        ui.add_space(6.0);
        let can = !self.note_buf.trim().is_empty();
        if button(ui, "保存笔记", if can { CYAN() } else { MUTED() }, 38.0) && can {
            let tag = tags[self.note_tag].to_string();
            let text = self.note_buf.trim().to_string();
            let d = today();
            self.store.tank_mut().notes.push(Note { date: d, tag, text });
            self.note_buf.clear();
        }

        // 列表
        let notes = self.store.tank().notes.clone();
        let mut del: Option<usize> = None;
        for (i, n) in notes.iter().enumerate().rev() {
            let (rect, _) = shell(ui, 56.0, Sense::hover(), CARD(), LINE(), 12.0);
            let p = ui.painter().clone();
            p.text(Pos2::new(rect.left() + 14.0, rect.top() + 18.0), Align2::LEFT_CENTER, &n.tag, txt(10.0), CYAN());
            p.text(Pos2::new(rect.left() + 62.0, rect.top() + 18.0), Align2::LEFT_CENTER, fmt_date_cn(&n.date), txt(10.0), MUTED());
            let g = wrap(&p, &n.text, txt(11.0), DIM(), rect.width() - 28.0);
            p.galley(Pos2::new(rect.left() + 14.0, rect.top() + 30.0), g, DIM());
            let dr = Rect::from_min_size(Pos2::new(rect.right() - 46.0, rect.top() + 8.0), Vec2::new(36.0, 20.0));
            let r = ui.interact(dr, egui::Id::new(("delnote", i)), Sense::click());
            p.text(dr.center(), Align2::CENTER_CENTER, "删除", txt(9.5), if r.hovered() { RED() } else { MUTED() });
            if r.clicked() {
                del = Some(i);
            }
            ui.add_space(6.0);
        }
        if let Some(i) = del {
            self.store.tank_mut().notes.remove(i);
        }

        section(ui, "记录与外观", None);
        let (r1, resp1) = shell(ui, 60.0, Sense::click(), CARD(), LINE(), 14.0);
        {
            let p = ui.painter().clone();
            p.text(Pos2::new(r1.left() + 16.0, r1.top() + 24.0), Align2::LEFT_CENTER, "日记", txt(12.5), TEXT());
            p.text(Pos2::new(r1.left() + 16.0, r1.top() + 42.0), Align2::LEFT_CENTER, "每天记录了什么 · 与前一天/一周前对比", txt(9.5), MUTED());
            p.text(Pos2::new(r1.right() - 16.0, r1.center().y), Align2::RIGHT_CENTER, "›", txt(15.0), MUTED());
        }
        if resp1.clicked() {
            self.go(ui.ctx(), View::Journal);
        }
        ui.add_space(8.0);
        let (r2, resp2) = shell(ui, 60.0, Sense::click(), CARD(), LINE(), 14.0);
        {
            let p = ui.painter().clone();
            p.text(Pos2::new(r2.left() + 16.0, r2.top() + 24.0), Align2::LEFT_CENTER, "外观", txt(12.5), TEXT());
            p.text(Pos2::new(r2.left() + 16.0, r2.top() + 42.0), Align2::LEFT_CENTER, "配色预设 · 自定义色相 · 天亮天黑自动切换", txt(9.5), MUTED());
            p.text(Pos2::new(r2.right() - 16.0, r2.center().y), Align2::RIGHT_CENTER, "›", txt(15.0), MUTED());
        }
        if resp2.clicked() {
            self.go(ui.ctx(), View::Theme);
        }
        ui.add_space(10.0);

        section(ui, "工具", Some("7 个计算器"));
        let (rect, resp) = shell(ui, 78.0, Sense::click(), CARD(), if false { LINE() } else { LINE() }, 14.0);
        {
            let p = ui.painter().clone();
            let hov = resp.hovered();
            p.text(
                Pos2::new(rect.left() + 16.0, rect.top() + 24.0),
                Align2::LEFT_CENTER,
                "计算器",
                txt(13.0),
                if hov { CYAN() } else { TEXT() },
            );
            p.text(
                Pos2::new(rect.left() + 16.0, rect.top() + 44.0),
                Align2::LEFT_CENTER,
                "水体与整缸重量 · 补剂用量 · 换水稀释 · 盐度配比",
                txt(9.5),
                MUTED(),
            );
            p.text(
                Pos2::new(rect.left() + 16.0, rect.top() + 60.0),
                Align2::LEFT_CENTER,
                "消耗速率 · 循环倍率 · 加热功率",
                txt(9.5),
                MUTED(),
            );
            p.text(Pos2::new(rect.right() - 16.0, rect.center().y), Align2::RIGHT_CENTER, "›", txt(16.0), MUTED());
        }
        if resp.clicked() {
            self.go(ui.ctx(), View::Calc);
        }
        ui.add_space(8.0);

        section(ui, "数据备份", None);
        if ghost(ui, "导出备份（选择保存位置）", CYAN(), 42.0) {
            match serde_json::to_string_pretty(&self.store) {
                Ok(j) => {
                    crate::android_input::save_json(&j);
                    self.data_msg = "已打开保存窗口，选个位置存下来即可".into();
                }
                Err(e) => self.data_msg = format!("导出失败：{}", e),
            }
        }
        ui.add_space(6.0);
        if ghost(ui, "从文件恢复（覆盖当前数据）", AMBER(), 42.0) {
            crate::android_input::open_json();
            self.data_msg = "已打开文件选择器".into();
        }
        ui.add_space(6.0);
        if !self.data_msg.is_empty() {
            note_line(ui, &self.data_msg);
        }
        section(ui, "关于", None);
        let (rect, _) = shell(ui, 96.0, Sense::hover(), CARD(), LINE(), 14.0);
        let p = ui.painter().clone();
        p.text(Pos2::new(rect.left() + 14.0, rect.top() + 20.0), Align2::LEFT_CENTER, if Store::file_path().exists() { "礁石日志 v1.2.4 · 已保存" } else { "礁石日志 v1.2.4 · 未写入" }, txt(11.5), TEXT());
        let body = "面向各类海缸的记录工具：参数范围、阶段光照、生物图鉴与疾病处理均内置，数据只存在本机，可导出备份。";
        let g = wrap(&p, body, txt(10.0), MUTED(), rect.width() - 28.0);
        p.galley(Pos2::new(rect.left() + 14.0, rect.top() + 36.0), g, MUTED());
    }

    fn form_reset(&mut self, i: Option<usize>) {
        match i {
            Some(i) => {
                let t = &self.store.tanks[i];
                self.form_name = t.name.clone();
                self.form_len = format!("{:.0}", t.len);
                self.form_wid = format!("{:.0}", t.wid);
                self.form_hei = format!("{:.0}", t.hei);
                self.form_sand = format!("{:.1}", t.sand);
                self.form_vol = format!("{:.0}", t.volume);
                self.form_date = t.started.clone();
                self.form_plenum = format!("{}", t.plenum);
                self.form_glass = format!("{}", t.glass_mm);
                self.form_sump = if t.sump_l > 0.0 { format!("{}", t.sump_l) } else { String::new() };
                self.form_refugia = if t.refugia_l > 0.0 { format!("{}", t.refugia_l) } else { String::new() };
                self.form_sys = t.sys;
                self.form_stage = t.stage;
            }
            None => {
                self.form_name = "新鱼缸".into();
                self.form_len = "60".into();
                self.form_wid = "45".into();
                self.form_hei = "45".into();
                self.form_sand = "0".into();
                self.form_vol = "90".into();
                self.form_date = today();
                self.form_plenum = "2".to_string();
                self.form_sump = String::new();
                self.form_refugia = String::new();
                self.form_sys = Sys::Jb;
                self.form_stage = Stage::Cycling;
            }
        }
    }

    fn view_tank_form(&mut self, ui: &mut Ui, idx: usize) {
        if back_bar(ui, if idx == usize::MAX { "新建海缸" } else { "编辑鱼缸" }) {
            self.go(ui.ctx(), View::Tabs);
            self.tab = Tab::More;
            return;
        }
        ui.add_space(4.0);
        section(ui, "系统类型", None);
        let mut pick_sys = self.form_sys;
        ui.horizontal_wrapped(|ui| {
            for s in Sys::all() {
                if pill(ui, s.label(), pick_sys == s, CYAN()) {
                    pick_sys = s;
                }
            }
        });
        self.form_sys = pick_sys;
        ui.add_space(4.0);
        note_line(ui, self.form_sys.desc());
        if self.form_sys.has_stage() {
        section(ui, "阶段", None);
        let mut pick_stage = self.form_stage;
        if let Some(i) = segmented(ui, &["开缸中", "稳定运行"], if pick_stage == Stage::Cycling { 0 } else { 1 }, CYAN()) {
            pick_stage = if i == 0 { Stage::Cycling } else { Stage::Running };
        }
        self.form_stage = pick_stage;
        ui.add_space(6.0);
        note_line(
            ui,
            if self.form_stage == Stage::Cycling {
                "开缸中：会按周给你排 24 周的开缸计划与光照阶段。"
            } else {
                "稳定运行：不排开缸计划，只做每天记录与趋势对比。"
            },
        );
        }
        section(ui, "基本参数", None);
        let v = self.form_name.clone();
        if input_row(ui, "名称", &mut self.form_name, "主缸 · JB 厚沙", false) {
            self.ask(Target::Tank(0), "鱼缸名称", &v, false);
        }
        let v = self.form_len.clone();
        if input_row(ui, "长 cm", &mut self.form_len, "60", true) {
            self.ask(Target::Tank(1), "长 cm", &v, true);
        }
        let v = self.form_wid.clone();
        if input_row(ui, "宽 cm", &mut self.form_wid, "45", true) {
            self.ask(Target::Tank(2), "宽 cm", &v, true);
        }
        let v = self.form_hei.clone();
        if input_row(ui, "高 cm", &mut self.form_hei, "45", true) {
            self.ask(Target::Tank(3), "高 cm", &v, true);
        }
        let v = self.form_sand.clone();
        if input_row(ui, "沙层 cm", &mut self.form_sand, "15.5", true) {
            self.ask(Target::Tank(4), "沙层厚度 cm", &v, true);
        }
        let v = self.form_glass.clone();
        if input_row(ui, "玻璃厚度 mm", &mut self.form_glass, "点一下填写", true) {
            self.ask(Target::Tank(10), "玻璃厚度 mm", &v, true);
        }
        let v = self.form_plenum.clone();
        if input_row(ui, "隔水层 cm", &mut self.form_plenum, "2", true) {
            self.ask(Target::Tank(7), "隔水层厚度 cm（铺在厚沙下面那层）", &v, true);
        }
        let v = self.form_sump.clone();
        if input_row(ui, "底滤水量 L", &mut self.form_sump, "没有就留空或填 0", true) {
            self.ask(Target::Tank(8), "底滤水体 L", &v, true);
        }
        let v = self.form_refugia.clone();
        if input_row(ui, "藻缸/藻盒 L", &mut self.form_refugia, "没有就留空或填 0", true) {
            self.ask(Target::Tank(9), "藻缸水体 L", &v, true);
        }
        let v = self.form_vol.clone();
        if input_row(ui, "水体 L", &mut self.form_vol, "90", true) {
            self.ask(Target::Tank(5), "水体 L", &v, true);
        }
        let v = self.form_date.clone();
        if input_row(ui, "开缸日期", &mut self.form_date, "2026-12-01", false) {
            self.ask(Target::Tank(6), "开缸日期 YYYY-MM-DD", &v, false);
        }
        ui.add_space(8.0);
        if button(ui, if idx == usize::MAX { "创建" } else { "保存修改" }, CYAN(), 44.0) {
            let len: f32 = self.form_len.parse().unwrap_or(60.0);
            let wid: f32 = self.form_wid.parse().unwrap_or(45.0);
            let hei: f32 = self.form_hei.parse().unwrap_or(45.0);
            let sump: f32 = self.form_sump.parse().unwrap_or(0.0);
            let refg: f32 = self.form_refugia.parse().unwrap_or(0.0);
            let plen: f32 = self.form_plenum.parse().unwrap_or(2.0);
            let gls: f32 = self.form_glass.parse().unwrap_or(10.0);
            let nm: String = if self.form_name.trim().is_empty() { "新海缸".to_string() } else { self.form_name.clone() };
            let vol: f32 = self.form_vol.parse().unwrap_or(len * wid * hei / 1000.0) + sump + refg;
            let sand: f32 = self.form_sand.parse().unwrap_or(0.0);
            if idx == usize::MAX {
                let mut t = Tank::jadefi();
                t.id = self.store.tanks.len() as u64 + 1;
                t.name = nm.clone();
                t.len = len;
                t.wid = wid;
                t.hei = hei;
                t.sand = sand;
                t.glass_mm = gls;
                t.volume = vol;
                t.plenum = plen;
                t.sump_l = sump;
                t.refugia_l = refg;
                t.started = self.form_date.clone();
                t.sys = self.form_sys;
                t.stage = self.form_stage;
                t.devices.clear();
                t.light = crate::model::LightCfg::blank();
                t.wave = crate::model::WaveCfg::blank();
                self.store.tanks.push(t);
                self.store.active = self.store.tanks.len() - 1;
            } else {
                let t = &mut self.store.tanks[idx];
                t.name = self.form_name.clone();
                t.len = len;
                t.wid = wid;
                t.hei = hei;
                t.sand = sand;
                t.volume = vol;
                t.plenum = plen;
                t.sump_l = sump;
                t.refugia_l = refg;
                t.started = self.form_date.clone();
                t.sys = self.form_sys;
                t.stage = self.form_stage;
            }
            self.go(ui.ctx(), View::Tabs);
            self.tab = Tab::More;
        }
        ui.add_space(10.0);
        if idx != usize::MAX && self.store.tanks.len() > 1 {
            if ghost(ui, "删除这个鱼缸", RED(), 38.0) {
                self.store.tanks.remove(idx);
                self.store.active = 0;
                self.go(ui.ctx(), View::Tabs);
                self.tab = Tab::More;
            }
        }
    }

    fn apply_input(&mut self, t: Target, s: String) {
        match t {
            Target::Param(k) => {
                if let Ok(v) = s.trim().replace(',', ".").parse::<f32>() {
                    self.record_at(k, self.current_date(), v);
                    if self.edit_key == k {
                        self.edit_text = s.clone();
                    }
                }
            }
            Target::Tank(i) => match i {
                0 => self.form_name = s,
                1 => self.form_len = s,
                2 => self.form_wid = s,
                3 => self.form_hei = s,
                4 => self.form_sand = s,
                5 => self.form_vol = s,
                6 => self.form_date = s,
                7 => self.form_plenum = s,
                8 => self.form_sump = s,
                10 => self.form_glass = s,
                10 => self.form_glass = s,
                _ => self.form_refugia = s,
            },
            Target::DevName(i) => {
                if let Some(d) = self.store.tank_mut().devices.get_mut(i) {
                    d.name = s;
                }
            }
            Target::DevField(i, f) => {
                if let Some(d) = self.store.tank_mut().devices.get_mut(i) {
                    if let Some(x) = d.fields.get_mut(f) {
                        x.1 = s;
                    }
                }
            }
            Target::DevNote(i) => {
                if let Some(d) = self.store.tank_mut().devices.get_mut(i) {
                    d.note = s;
                }
            }
            Target::Chan(i) => {
                if let Ok(v) = s.trim().parse::<f32>() {
                    self.store.tank_mut().light.ch[i.min(5)] = v.clamp(0.0, 100.0) as u8;
                }
            }
            Target::CalcField(l) => crate::calc::set_field(&mut self.calc, &l, s),
            Target::Note => self.note_buf = s,
            Target::Search => self.life_q = s,
        }
    }
}

pub fn current_step(t: &Tank) -> usize {
    let w = t.week();
    let d = t.day();
    match t.sys {
        Sys::Jb | Sys::JbAlgae | Sys::Dsb => {
            if t.stage == Stage::Running { 0 } else {
                match w { 0..=2 => 0, 3..=4 => 1, 5..=6 => 2, 7..=8 => 3, 9..=15 => 4, _ => 5 }
            }
        }
        Sys::Berlin => {
            if t.stage == Stage::Running { 0 } else {
                match w { 0..=3 => 0, 4..=5 => 1, 6..=7 => 2, 8..=12 => 3, _ => 4 }
            }
        }
        Sys::Quarantine => match d { 0 => 0, 1..=7 => 1, _ => 2 },
        Sys::Frag => if w <= 1 { 0 } else { 1 },
    }
}

impl App {
    pub fn back(&mut self, ctx: &egui::Context) {
        if let Some((t, v)) = self.hist.pop() {
            self.back_dir = true;
            self.tab = t;
            self.view = v;
            self.t0 = ctx.input(|i| i.time);
            ctx.request_repaint();
        }
    }

    fn push_hist(&mut self) {
        self.hist.push((self.tab, self.view.clone()));
        if self.hist.len() > 40 {
            self.hist.remove(0);
        }
    }

    fn view_key(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        match &self.view {
            View::Tabs => (self.tab as u8).hash(&mut h),
            View::Param(k) => { 1u8.hash(&mut h); k.hash(&mut h); }
            View::Life(k) => { 2u8.hash(&mut h); k.hash(&mut h); }
            View::Disease(k) => { 3u8.hash(&mut h); k.hash(&mut h); }
            View::TankForm(i) => { 4u8.hash(&mut h); i.hash(&mut h); }
            View::Calc => 5u8.hash(&mut h),
            View::Journal => 6u8.hash(&mut h),
            View::Day(i) => { 7u8.hash(&mut h); i.hash(&mut h); }
            View::Theme => 8u8.hash(&mut h),
            View::Plan => 9u8.hash(&mut h),
            View::Calendar => 10u8.hash(&mut h),
            View::Devices => 11u8.hash(&mut h),
            View::DeviceEdit(i) => { 12u8.hash(&mut h); i.hash(&mut h); }
        }
        h.finish()
    }

    pub fn tank_view(&self) -> Tank {
        let mut t = self.store.tank().clone();
        if let Some(d) = &self.view_date {
            t.logs.retain(|e| e.date.as_str() <= d.as_str());
            t.notes.retain(|n| n.date.as_str() <= d.as_str());
        }
        t
    }
}

fn note_line(ui: &mut egui::Ui, s: &str) {
    let w = crate::theme::cw(ui);
    let g = wrap(ui.painter(), s, txt(10.0), MUTED(), w - 8.0);
    let h = g.size().y + 6.0;
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    ui.painter().galley(Pos2::new(r.left(), r.top() + 2.0), g, MUTED());
}

fn draw_mini_param(ui: &mut Ui, r: Rect, hover: bool, key: &str, v: Option<f32>) {
    let d = match crate::params::by_key(key) { Some(d) => d, None => return };
    let st = v.map(|x| d.status(x)).unwrap_or(crate::params::Status::None);
    let p = ui.painter();
    p.rect_filled(r, egui::Rounding::same(14.0), if hover { CARD2() } else { CARD() });
    p.rect_stroke(r, egui::Rounding::same(14.0), Stroke::new(1.0, if hover { LINE2() } else { LINE() }));
    p.text(Pos2::new(r.left() + 13.0, r.top() + 15.0), Align2::LEFT_CENTER, d.name, txt(10.5), DIM());
    p.circle_filled(Pos2::new(r.right() - 13.0, r.top() + 15.0), 3.0, st.color());
    match v {
        Some(x) => {
            p.text(Pos2::new(r.left() + 13.0, r.top() + 40.0), Align2::LEFT_CENTER, d.fmt(x), num_b(19.0), TEXT());
            let wv = p.layout_no_wrap(d.fmt(x), num_b(19.0), TEXT()).size().x;
            p.text(Pos2::new(r.left() + 17.0 + wv, r.top() + 44.0), Align2::LEFT_CENTER, d.unit, txt(8.5), MUTED());
        }
        None => {
            p.text(Pos2::new(r.left() + 13.0, r.top() + 40.0), Align2::LEFT_CENTER, "--", num_b(19.0), MUTED());
        }
    }
}

impl App {
    pub fn ask(&mut self, t: Target, title: &str, initial: &str, numeric: bool) {
        let id = crate::android_input::ask(title, initial, numeric);
        self.pending = Some((id, t));
    }

    fn drain_input(&mut self) {
        while let Some((id, text)) = crate::android_input::take_result() {
            let t = match self.pending.take() {
                Some((pid, t)) if pid == id => t,
                other => {
                    if let Some(x) = other { self.pending = Some(x); }
                    continue;
                }
            };
            self.apply_input(t, text);
        }
    }
}
