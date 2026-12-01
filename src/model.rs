//! 数据模型与本地持久化
use serde::{Deserialize, Serialize};

pub const STORAGE_KEY: &str = "reef.store.v1";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Store {
    pub tanks: Vec<Tank>,
    pub active: usize,
    pub onboarded: bool,
    #[serde(default)]
    pub theme: ThemeCfg,
}

impl Default for Store {
    fn default() -> Self {
        Store { tanks: vec![Tank::jadefi()], active: 0, onboarded: false, theme: ThemeCfg::default() }
    }
}

impl Store {
    pub fn tank(&self) -> &Tank {
        &self.tanks[self.active.min(self.tanks.len().saturating_sub(1))]
    }
    pub fn tank_mut(&mut self) -> &mut Tank {
        let i = self.active.min(self.tanks.len().saturating_sub(1));
        &mut self.tanks[i]
    }
    pub fn load(storage: Option<&dyn eframe::Storage>) -> Self {
        storage
            .and_then(|s| s.get_string(STORAGE_KEY))
            .and_then(|j| serde_json::from_str::<Store>(&j).ok())
            .unwrap_or_default()
    }
    /// 候选落盘路径，逐个尝试，第一个能写成功并回读一致的留下
    fn candidates() -> Vec<std::path::PathBuf> {
        let mut v: Vec<std::path::PathBuf> = Vec::new();
        if let Some(d) = crate::DATA_DIR.get() {
            v.push(d.join("reef.json"));
            v.push(d.join("files").join("reef.json"));
        }
        v.push(std::path::PathBuf::from("reef.json"));
        if let Ok(h) = std::env::var("HOME") {
            v.push(std::path::PathBuf::from(h).join("reef.json"));
        }
        v
    }

    pub fn file_path() -> std::path::PathBuf {
        Self::candidates()
            .into_iter()
            .find(|p| p.exists())
            .unwrap_or_else(|| crate::DATA_DIR.get().map(|d| d.join("reef.json")).unwrap_or_else(|| std::path::PathBuf::from("reef.json")))
    }

    pub fn load_file() -> Option<Self> {
        for p in Self::candidates() {
            if let Ok(s) = std::fs::read_to_string(&p) {
                if let Ok(v) = serde_json::from_str::<Store>(&s) {
                    return Some(v);
                }
            }
        }
        None
    }

    pub fn save_file(&self) {
        let j = match serde_json::to_string(self) {
            Ok(j) => j,
            Err(_) => return,
        };
        for p in Self::candidates() {
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            if std::fs::write(&p, &j).is_ok() {
                if std::fs::read_to_string(&p).map(|s| s == j).unwrap_or(false) {
                    return;
                }
            }
        }
    }

    pub fn backup_dir() -> std::path::PathBuf {
        match crate::EXPORT_DIR.get() {
            Some(d) => d.clone(),
            None => crate::DATA_DIR.get().cloned().unwrap_or_else(|| std::path::PathBuf::from(".")),
        }
    }

    /// 导出，返回写到的路径（失败返回错误文字）
    pub fn export_file(&self) -> Result<std::path::PathBuf, String> {
        let dir = Self::backup_dir();
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join("reef-backup.json");
        let j = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&p, j).map_err(|e| e.to_string())?;
        Ok(p)
    }

    /// 从备份目录读 reef-backup.json
    pub fn import_file() -> Result<Store, String> {
        let p = Self::backup_dir().join("reef-backup.json");
        let s = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
        serde_json::from_str::<Store>(&s).map_err(|e| e.to_string())
    }

    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        if let Ok(j) = serde_json::to_string(self) {
            storage.set_string(STORAGE_KEY, j);
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Tank {
    pub id: u64,
    pub name: String,
    pub len: f32,
    pub wid: f32,
    pub hei: f32,
    pub sand: f32,
    pub volume: f32,
    #[serde(default = "def_gap")]
    pub water_gap: f32,
    #[serde(default = "def_rock")]
    pub rock_kg: f32,
    /// 隔水层厚度 cm（Jaubert 系统用）
    #[serde(default = "def_plenum")]
    pub plenum: f32,
    /// 玻璃厚度 mm
    #[serde(default = "def_glass")]
    pub glass_mm: f32,
    /// 底滤水体 L（没有就 0）
    #[serde(default)]
    pub sump_l: f32,
    /// 藻缸/藻盒水体 L（没有就 0）
    #[serde(default)]
    pub refugia_l: f32,
    #[serde(default = "sys_def")]
    pub sys: Sys,
    #[serde(default)]
    pub devices: Vec<Device>,
    #[serde(default = "stage_def")]
    pub stage: Stage,
    pub started: String,
    pub method: String,
    pub logs: Vec<LogEntry>,
    pub light: LightCfg,
    pub wave: WaveCfg,
    pub owned: Vec<Owned>,
    pub notes: Vec<Note>,
}

impl Tank {
    pub fn jadefi() -> Self {
        Tank {
            id: 1,
            name: "作者 2026 主缸 · JB 厚沙 + 外置藻缸".into(),
            len: 60.0,
            wid: 45.0,
            hei: 45.0,
            sand: 15.5,
            plenum: 3.0,
            glass_mm: 10.0,
            sump_l: 0.0,
            refugia_l: 0.0,
            volume: 90.0,
            water_gap: 3.0,
            rock_kg: 10.0,
            sys: Sys::JbAlgae,
            devices: Vec::new(),
            stage: Stage::Cycling,
            started: today(),
            method: "Jaubert 充水层厚沙 · 无蛋分".into(),
            logs: Vec::new(),
            light: LightCfg::preset("K7 Pro IV 100W", Phase::A),
            wave: WaveCfg::default(),
            owned: Vec::new(),
            notes: Vec::new(),
        }
    }

    pub fn week(&self) -> u32 {
        let d = days_since(&self.started);
        ((d.max(0) / 7) + 1) as u32
    }

    pub fn day(&self) -> i64 {
        days_since(&self.started).max(0)
    }

    pub fn phase(&self) -> Phase {
        match self.week() {
            0..=4 => Phase::A,
            5..=8 => Phase::B,
            9..=15 => Phase::C,
            16..=24 => Phase::D,
            _ => Phase::E,
        }
    }

    pub fn latest(&self, key: &str) -> Option<f32> {
        self.logs
            .iter()
            .rev()
            .find_map(|e| e.vals.iter().find(|(k, _)| k == key).map(|(_, v)| *v))
    }

    /// 精确取某一天的数值（该天没记就是 None）
    pub fn value_on(&self, key: &str, date: &str) -> Option<f32> {
        self.logs
            .iter()
            .rev()
            .find(|e| e.date == date)
            .and_then(|e| e.vals.iter().find(|(k, _)| k == key).map(|(_, v)| *v))
    }

    pub fn series(&self, key: &str) -> Vec<f32> {
        let mut v: Vec<(String, f32)> = self
            .logs
            .iter()
            .filter_map(|e| {
                e.vals
                    .iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, val)| (e.date.clone(), *val))
            })
            .collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v.into_iter().map(|(_, x)| x).collect()
    }

    pub fn last_log(&self) -> Option<&LogEntry> {
        self.logs.last()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LogEntry {
    pub date: String,
    pub vals: Vec<(String, f32)>,
    pub note: String,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    A,
    B,
    C,
    D,
    E,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Phase::A => "A 养水",
            Phase::B => "B 藻相",
            Phase::C => "C 软体",
            Phase::D => "D LPS",
            Phase::E => "E 稳定",
        }
    }
    pub fn desc(self) -> &'static str {
        match self {
            Phase::A => "W1–4 · 建菌膜，不给藻机会",
            Phase::B => "W5–8 · 让硅藻走完",
            Phase::C => "W9–15 · 软珊瑚区间",
            Phase::D => "W16–24 · LPS 与显色",
            Phase::E => "M6+ · 只给 SPS",
        }
    }
    pub fn channels(self) -> [u8; 6] {
        match self {
            Phase::A => [8, 25, 30, 20, 0, 0],
            Phase::B => [20, 45, 50, 35, 2, 0],
            Phase::C => [28, 60, 65, 45, 4, 0],
            Phase::D => [38, 72, 78, 55, 6, 2],
            Phase::E => [48, 85, 92, 65, 8, 3],
        }
    }
    pub fn hours(self) -> &'static str {
        match self {
            Phase::A => "3–4h",
            Phase::B => "6–8h",
            Phase::C => "9h",
            Phase::D => "10h",
            Phase::E => "11h",
        }
    }
}

pub const CH_NAMES: [&str; 6] = ["白光", "浅蓝光", "深蓝光", "UV", "红暖白", "绿蓝光"];
pub const CH_WEIGHT: [f32; 6] = [0.14, 0.29, 0.19, 0.24, 0.10, 0.05];

pub fn watts(ch: [u8; 6]) -> f32 {
    let mut s = 0.0;
    for i in 0..6 {
        s += CH_WEIGHT[i] * ch[i] as f32;
    }
    s
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LightCfg {
    pub fixture: String,
    pub ch: [u8; 6],
    pub on_h: f32,
    pub off_h: f32,
    pub ramp: u32,
    pub moon: bool,
}

impl LightCfg {
    pub fn preset(fixture: &str, p: Phase) -> Self {
        LightCfg {
            fixture: fixture.to_string(),
            ch: p.channels(),
            on_h: 11.0,
            off_h: 23.0,
            ramp: 120,
            moon: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum WaveMode {
    Constant,
    Pulse,
    Tidal,
    Random,
    Feed,
}

impl WaveMode {
    pub fn label(self) -> &'static str {
        match self {
            WaveMode::Constant => "恒流",
            WaveMode::Pulse => "正弦",
            WaveMode::Tidal => "经典",
            WaveMode::Random => "随机",
            WaveMode::Feed => "喂食",
        }
    }
    pub fn all() -> [WaveMode; 5] {
        [
            WaveMode::Constant,
            WaveMode::Pulse,
            WaveMode::Tidal,
            WaveMode::Random,
            WaveMode::Feed,
        ]
    }
    pub fn hint(self) -> &'static str {
        match self {
            WaveMode::Constant => "单向稳定，适合日常与厚沙表层扫流",
            WaveMode::Pulse => "正弦波式强弱交替，模拟涌浪，软组织喜欢",
            WaveMode::Tidal => "长周期正反交替，最接近自然",
            WaveMode::Random => "随机变化，防死角堆积",
            WaveMode::Feed => "短暂降速，方便摄食与拍照",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WaveCfg {
    pub model: String,
    pub mode: WaveMode,
    pub speed: u8,
    pub period: u32,
    pub note: String,
}

impl Default for WaveCfg {
    fn default() -> Self {
        WaveCfg {
            model: "捷宝 ALW-20".into(),
            mode: WaveMode::Constant,
            speed: 100,
            period: 6,
            note: "水面下 10–15cm，沿长边、上扬 10–15°".into(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Owned {
    pub species: String,
    pub added: String,
    pub qty: u32,
    pub note: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Note {
    pub date: String,
    pub tag: String,
    pub text: String,
}

// ---------- 时间 ----------
fn sys_def() -> Sys { Sys::Jb }
fn stage_def() -> Stage { Stage::Cycling }
fn def_gap() -> f32 {
    3.0
}
fn def_glass() -> f32 {
    10.0
}
fn def_plenum() -> f32 {
    2.0
}
fn def_rock() -> f32 {
    10.0
}

pub fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

pub fn days_since(date: &str) -> i64 {
    let d = chrono::NaiveDate::parse_from_str(date.get(0..10).unwrap_or(date), "%Y-%m-%d");
    match d {
        Ok(d) => {
            let now = chrono::Local::now().date_naive();
            (now - d).num_days()
        }
        Err(_) => 0,
    }
}

pub fn fmt_date_cn(date: &str) -> String {
    if let Ok(d) = chrono::NaiveDate::parse_from_str(date.get(0..10).unwrap_or(date), "%Y-%m-%d") {
        format!("{}月{}日", d.format("%m"), d.format("%d").to_string().trim_start_matches('0'))
    } else {
        date.to_string()
    }
}

// ---------- 鱼缸类型 ----------
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sys {
    Jb,
    JbAlgae,
    Dsb,
    Berlin,
    Quarantine,
    Frag,
}

impl Sys {
    pub fn label(self) -> &'static str {
        match self {
            Sys::Jb => "JB 厚沙",
            Sys::JbAlgae => "JB 厚沙 + 外置藻缸",
            Sys::Dsb => "纯厚沙",
            Sys::Berlin => "柏林系统",
            Sys::Quarantine => "隔离缸",
            Sys::Frag => "断枝缸",
        }
    }
    pub fn all() -> [Sys; 6] {
        [Sys::Jb, Sys::JbAlgae, Sys::Dsb, Sys::Berlin, Sys::Quarantine, Sys::Frag]
    }
    /// 只有主缸才分「开缸中 / 稳定运行」
    pub fn has_stage(self) -> bool {
        matches!(self, Sys::Jb | Sys::JbAlgae | Sys::Dsb | Sys::Berlin)
    }
    pub fn desc(self) -> &'static str {
        match self {
            Sys::Jb => "厚沙 + 2cm 隔水层（Jaubert），底层缺氧区更稳，开缸慢但之后省心",
            Sys::JbAlgae => "JB 厚沙 + 外置藻缸，夜间藻缸补氧、白天吸收营养盐，容错更高",
            Sys::Dsb => "厚沙直接铺在缸底，没有隔水层；结构简单，但厌氧层建立更慢",
            Sys::Berlin => "活石 + 蛋分 + 藻缸，最常见的现代系统，容错高",
            Sys::Quarantine => "用主缸的水，只观察不下药；新鱼新珊瑚的第一站",
            Sys::Frag => "断枝暂养，强光强流无沙，随时可拆",
        }
    }
    pub fn equipment(self) -> &'static [&'static str] {
        match self {
            Sys::Jb => &["厚沙层 10–12cm + 隔水层 2cm", "沙子 1–2mm", "造浪 ×1", "加热棒 + 温控", "补水泵", "无蛋分"],
            Sys::JbAlgae => &["厚沙层 10–12cm + 隔水层", "沙子 1–2mm", "造浪 ×1", "加热棒 + 温控", "补水泵", "外置藻缸 + 藻灯（夜间亮）", "无蛋分"],
            Sys::Dsb => &["厚沙层 10–15cm（直接铺缸底）", "沙子 1–2mm，最细的铺最上面", "造浪 ×1", "加热棒 + 温控", "补水泵", "无蛋分"],
            Sys::Berlin => &["活石 + 底缸", "蛋分（必须）", "造浪 ×1–2", "上水泵", "加热棒 + 温控", "藻缸（建议）"],
            Sys::Quarantine => &["裸缸 + 过滤棉", "小造浪", "加热棒", "打气", "无蛋分无活石"],
            Sys::Frag => &["断枝架", "强光", "强流", "加热棒", "无沙"],
        }
    }
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Cycling,
    Running,
}

impl Stage {
    pub fn label(self) -> &'static str {
        match self {
            Stage::Cycling => "开缸中",
            Stage::Running => "稳定运行",
        }
    }
}

// ---------- 外观 ----------
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ThemeCfg {
    #[serde(default)]
    pub preset: usize,
    #[serde(default)]
    pub mode: u8,
    #[serde(default = "one")]
    pub auto_by: u8,
    #[serde(default = "hue_def")]
    pub hue: f32,
    #[serde(default = "day_def")]
    pub day: f32,
    #[serde(default = "night_def")]
    pub night: f32,
}

fn one() -> u8 { 1 }
fn hue_def() -> f32 { 185.0 }
fn day_def() -> f32 { 7.0 }
fn night_def() -> f32 { 19.0 }

impl Default for ThemeCfg {
    fn default() -> Self {
        ThemeCfg { preset: 0, mode: 0, auto_by: 1, hue: 185.0, day: 7.0, night: 19.0 }
    }
}

impl ThemeCfg {
    pub fn is_dark(&self, hour: f32) -> bool {
        match self.mode {
            1 => false,
            2 => true,
            _ => {
                if self.auto_by == 0 {
                    true
                } else {
                    !(hour >= self.day && hour < self.night)
                }
            }
        }
    }
    pub fn palette(&self, hour: f32) -> crate::theme::Palette {
        let dark = self.is_dark(hour);
        if self.preset >= crate::theme::PRESETS.len() {
            crate::theme::custom_palette(self.hue, dark)
        } else {
            crate::theme::preset_palette(self.preset, dark)
        }
    }
}
// ---------- 设备 ----------
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeviceKind {
    Light,
    Wave,
    Skimmer,
    Return,
    Heater,
    Other,
}

impl DeviceKind {
    pub fn label(self) -> &'static str {
        match self {
            DeviceKind::Light => "灯",
            DeviceKind::Wave => "造浪",
            DeviceKind::Skimmer => "蛋分",
            DeviceKind::Return => "上水泵",
            DeviceKind::Heater => "加热",
            DeviceKind::Other => "其他",
        }
    }
    pub fn all() -> [DeviceKind; 6] {
        [
            DeviceKind::Light,
            DeviceKind::Wave,
            DeviceKind::Skimmer,
            DeviceKind::Return,
            DeviceKind::Heater,
            DeviceKind::Other,
        ]
    }
    pub fn default_fields(self) -> &'static [&'static str] {
        match self {
            DeviceKind::Light => &["开灯", "关灯", "峰值功率", "通道/光谱"],
            DeviceKind::Wave => &["模式", "功率", "周期"],
            DeviceKind::Skimmer => &["水位", "进气", "干湿泡"],
            DeviceKind::Return => &["流量", "扬程"],
            DeviceKind::Heater => &["设定温度", "功率"],
            DeviceKind::Other => &["说明"],
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Device {
    pub kind: DeviceKind,
    pub name: String,
    pub fields: Vec<(String, String)>,
    pub note: String,
}

impl Device {
    pub fn new(kind: DeviceKind) -> Self {
        Device {
            kind,
            name: kind.label().to_string(),
            fields: kind
                .default_fields()
                .iter()
                .map(|s| (s.to_string(), String::new()))
                .collect(),
            note: String::new(),
        }
    }
}

// ---------- 开缸计划 ----------
pub struct PlanStep {
    pub range: &'static str,
    pub title: &'static str,
    pub tasks: &'static [&'static str],
}

pub fn plan(sys: Sys, stage: Stage) -> &'static [PlanStep] {
    match (sys, stage) {
        (Sys::Jb, Stage::Cycling) => JB_CYCLE,
        (Sys::Jb, Stage::Running) => JB_RUN,
        (Sys::JbAlgae, Stage::Cycling) => JB_CYCLE,
        (Sys::JbAlgae, Stage::Running) => JB_RUN,
        (Sys::Dsb, Stage::Cycling) => DSB_CYCLE,
        (Sys::Dsb, Stage::Running) => DSB_RUN,
        (Sys::Berlin, Stage::Cycling) => BERLIN_CYCLE,
        (Sys::Berlin, Stage::Running) => BERLIN_RUN,
        (Sys::Quarantine, _) => QT_PLAN,
        (Sys::Frag, _) => FRAG_PLAN,
    }
}

static JB_CYCLE: &[PlanStep] = &[
    PlanStep { range: "W1–2", title: "建菌膜", tasks: &[
        "加硝化菌，开泵，盐度 1.025",
        "灯 3 小时 / 20%，只为长菌膜",
        "每天测氨，不换水不喂食",
    ]},
    PlanStep { range: "W3–4", title: "氮循环", tasks: &[
        "等亚硝酸盐归零，期间别加任何药",
        "加 1–2 块老活石引种",
        "双零后换水 30%",
    ]},
    PlanStep { range: "W5–6", title: "清洁队", tasks: &[
        "下钟螺 3–4、织纹螺 5、寄居蟹 2、蛇尾 1",
        "褐藻爆发是正常的，别翻沙",
        "灯升到 6 小时 / 35%",
    ]},
    PlanStep { range: "W7–8", title: "第一条鱼", tasks: &[
        "公子小丑 1–2 条，入缸前检疫",
        "主缸放第一丛红藻",
        "首测 KH 与钙",
    ]},
    PlanStep { range: "W9–15", title: "软体期", tasks: &[
        "菇类 / 皮革 / 纽扣，先缸底低光 3 天",
        "W13 上外挂藻盒（10–15L）",
        "固定每周换水 10–15%",
    ]},
    PlanStep { range: "W16–24", title: "LPS 期", tasks: &[
        "每 2 周上调一档光，盯 3 天藻类反应",
        "每周单独喂一次 LPS，关泵 10 分钟",
        "W24 评估是否试 SPS",
    ]},
];

static JB_RUN: &[PlanStep] = &[
    PlanStep { range: "每周", title: "固定维护", tasks: &[
        "换水 10–15%，每天补淡水到标记线",
        "测 KH 与 NO₃，记进日记",
        "擦缸壁、拔丝藻",
    ]},
    PlanStep { range: "每两周", title: "藻盒与参数", tasks: &[
        "藻盒收割一半，剪下来的扔出缸外",
        "测钙与镁",
    ]},
    PlanStep { range: "每月", title: "体检", tasks: &[
        "查沙层贴玻璃面有没有黑斑（硫化氢）",
        "检查造浪、加热棒、补水是否正常",
    ]},
];

static BERLIN_CYCLE: &[PlanStep] = &[
    PlanStep { range: "W1–3", title: "活石养水（柏林的核心）", tasks: &[
        "活石 + 底缸，开蛋分但先别调高",
        "灯 4 小时 / 30%，每天测氨与亚硝酸盐",
        "蛋白分离器第一周会打出很多脏水，正常",
    ]},
    PlanStep { range: "W4–5", title: "蛋分调机 + 氮循环", tasks: &[
        "蛋分水位调到杯口下 1–2cm，打干泡",
        "亚硝酸盐归零后换水 30%",
        "上水泵循环 6–10 倍/小时",
    ]},
    PlanStep { range: "W6–7", title: "清洁队 + 藻缸", tasks: &[
        "下螺与寄居蟹，藻缸放钢丝藻",
        "灯升到 6–8 小时 / 40%",
    ]},
    PlanStep { range: "W8–12", title: "软体与第一条鱼", tasks: &[
        "先软体后鱼，鱼必须检疫",
        "每周测 KH / NO₃ / PO₄",
    ]},
    PlanStep { range: "W13–24", title: "LPS 与硬骨", tasks: &[
        "LPS 稳定后每 2 周加一株",
        "M4 之后再考虑 SPS",
    ]},
];

static BERLIN_RUN: &[PlanStep] = &[
    PlanStep { range: "每周", title: "维护", tasks: &[
        "换水 10%，清洗蛋分收集杯",
        "测 KH / NO₃",
        "擦缸壁、收藻",
    ]},
    PlanStep { range: "每两周", title: "设备检查", tasks: &[
        "蛋分进气口有没有堵、水位有没有漂",
        "上水泵流量是否下降",
    ]},
    PlanStep { range: "每月", title: "深度", tasks: &[
        "清洗上水泵与造浪叶轮",
        "换活性炭（如果用）",
    ]},
];

static QT_PLAN: &[PlanStep] = &[
    PlanStep { range: "D0", title: "入缸", tasks: &[
        "直接用主缸的水，缸里只放滤材和打气",
        "关灯或弱光，减少应激",
        "不要和主缸共用捞网",
    ]},
    PlanStep { range: "D1–7", title: "观察期", tasks: &[
        "每天看白点、擦身、呼吸、开口情况",
        "测氨，有氨就换一半水（同温同盐）",
        "不预防性下药",
    ]},
    PlanStep { range: "D8–21", title: "确认期", tasks: &[
        "白点病：低盐度 1.009 或铜药（仅此缸）",
        "无症状满 14 天可入主缸",
        "入主缸前做一次淡水浴更稳",
    ]},
];

static FRAG_PLAN: &[PlanStep] = &[
    PlanStep { range: "第 1 周", title: "愈合", tasks: &[
        "断枝粘在基座上，别频繁挪动",
        "强光强流，KH 稳定在 8",
    ]},
    PlanStep { range: "第 2–4 周", title: "上色", tasks: &[
        "观察是否出芽、颜色是否回来",
        "每周换水 20%",
    ]},
];
static DSB_CYCLE: &[PlanStep] = &[
    PlanStep { range: "W1–2", title: "铺沙养水", tasks: &[
        "沙子直接铺缸底，10–15cm，最细的铺最上面",
        "不要铺格子板或隔水层，纯厚沙就是一层到底",
        "加硝化菌，盐度 1.025，灯 3 小时 / 20%",
    ]},
    PlanStep { range: "W3–4", title: "氮循环", tasks: &[
        "等亚硝酸盐归零，期间不换水不喂食",
        "沙面出现褐藻、气泡都是正常的",
        "双零后换水 30%",
    ]},
    PlanStep { range: "W5–6", title: "清洁队（只放翻沙螺）", tasks: &[
        "织纹螺 5 只，只翻表层 1cm",
        "绝对不要下翻沙海星、海参、挖沙虾虎",
        "灯升到 6 小时 / 35%",
    ]},
    PlanStep { range: "W7–8", title: "第一条鱼", tasks: &[
        "公子小丑 1–2 条，先检疫",
        "主缸放第一丛红藻",
        "首测 KH 与钙",
    ]},
    PlanStep { range: "W9–15", title: "软体期", tasks: &[
        "菇类 / 皮革 / 纽扣，先缸底低光 3 天",
        "W13 上外挂藻盒（10–15L）",
        "固定每周换水 10–15%",
    ]},
    PlanStep { range: "W16–24", title: "LPS 期", tasks: &[
        "每 2 周上调一档光，盯 3 天藻类反应",
        "每周单独喂一次 LPS，关泵 10 分钟",
        "注意沙层有没有板结、贴玻璃面有没有黑斑",
    ]},
];

static DSB_RUN: &[PlanStep] = &[
    PlanStep { range: "每周", title: "固定维护", tasks: &[
        "换水 10–15%，每天补淡水到标记线",
        "测 KH 与 NO₃，记进日记",
        "擦缸壁，别让丝藻连成片",
    ]},
    PlanStep { range: "每两周", title: "藻盒与参数", tasks: &[
        "藻盒收割一半，剪下来的扔出缸外",
        "测钙与镁",
    ]},
    PlanStep { range: "每月", title: "查沙层", tasks: &[
        "贴着玻璃看沙层有没有变黑、发臭（硫化氢）",
        "表面水流要够，但绝不能吹出坑",
        "纯厚沙厌氧层要 8–12 个月才成熟，别急着下 SPS",
    ]},
];

impl LightCfg {
    pub fn blank() -> Self {
        LightCfg { fixture: String::new(), ch: [0; 6], on_h: 0.0, off_h: 0.0, ramp: 0, moon: false }
    }
}

impl WaveCfg {
    pub fn blank() -> Self {
        WaveCfg { model: String::new(), mode: WaveMode::Constant, speed: 0, period: 0, note: String::new() }
    }
}
