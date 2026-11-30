//! 水质参数定义：范围、说明、偏高怎么降、偏低怎么补
use crate::theme::{AMBER, BLUE, CYAN, GREEN, RED};
use egui::Color32;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Base,
    Macro,
    Nutrient,
    Trace,
}

impl Group {
    pub fn label(self) -> &'static str {
        match self {
            Group::Base => "基础",
            Group::Macro => "巨量元素",
            Group::Nutrient => "营养盐",
            Group::Trace => "微量与污染",
        }
    }
    pub fn color(self) -> Color32 {
        match self {
            Group::Base => CYAN(),
            Group::Macro => Color32::from_rgb(120, 196, 255),
            Group::Nutrient => AMBER(),
            Group::Trace => Color32::from_rgb(180, 150, 255),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Low,
    Ok,
    High,
    Danger,
    None,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Low => "偏低",
            Status::Ok => "正常",
            Status::High => "偏高",
            Status::Danger => "危险",
            Status::None => "未录入",
        }
    }
    pub fn color(self) -> Color32 {
        match self {
            Status::Low => BLUE(),
            Status::Ok => GREEN(),
            Status::High => AMBER(),
            Status::Danger => RED(),
            Status::None => Color32::from_rgb(90, 105, 122),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dose {
    KhBicarb,
    KhSoda,
    CalciumDi,
    CalciumAnh,
    Magnesium,
    Generic,
    None,
}

pub struct ParamDef {
    pub key: &'static str,
    pub name: &'static str,
    pub unit: &'static str,
    pub group: Group,
    pub lo: f32,
    pub hi: f32,
    pub hard_lo: f32,
    pub hard_hi: f32,
    pub dec: usize,
    pub hint: &'static str,
    pub high_fix: &'static str,
    pub low_fix: &'static str,
    pub dose: Dose,
}

impl ParamDef {
    pub fn status(&self, v: f32) -> Status {
        if v <= self.hard_lo - 0.00001 || v >= self.hard_hi {
            return Status::Danger;
        }
        if v < self.lo {
            return Status::Low;
        }
        if v > self.hi {
            return Status::High;
        }
        Status::Ok
    }
    pub fn ideal(&self) -> String {
        if self.lo <= 0.0 {
            format!("< {}", self.fmt(self.hi))
        } else {
            format!("{} – {}", self.fmt(self.lo), self.fmt(self.hi))
        }
    }
    pub fn fmt(&self, v: f32) -> String {
        if self.dec == 0 {
            format!("{:.0}", v)
        } else {
            format!("{:.*}", self.dec, v)
        }
    }
    pub fn step(&self) -> f32 {
        match self.dec {
            0 => 1.0,
            1 => 0.1,
            2 => 0.01,
            3 => 0.001,
            _ => 0.0001,
        }
    }
}

pub static PARAMS: &[ParamDef] = &[
    ParamDef {
        key: "sg", name: "盐度", unit: "SG", group: Group::Base,
        lo: 1.023, hi: 1.026, hard_lo: 1.018, hard_hi: 1.030, dec: 3, dose: Dose::None,
        hint: "35‰ 对应 1.025。蒸发会让盐度上升，每天补 RO 水。用光学盐度计，纯水归零后再用 35‰ 校准液核对。",
        high_fix: "先确认是不是补水停了或盐度计没校准。真高了就缓慢补 RO 水稀释，24 小时内降幅别超过 0.002。",
        low_fix: "补海盐。盐要先在小桶里化开到 1.025 再倒进缸，千万别直接往缸里撒盐。",
    },
    ParamDef {
        key: "temp", name: "水温", unit: "℃", group: Group::Base,
        lo: 25.0, hi: 26.0, hard_lo: 23.0, hard_hi: 28.0, dec: 1, dose: Dose::None,
        hint: "无蛋分系统最怕温度波动。加热棒必须配独立温控器，别信棒子自己的显示。",
        high_fix: "查加热棒是否卡死在加热状态、温控器是否失灵；加强水面循环与通风，必要时开空调。",
        low_fix: "查加热棒功率是否够；室温骤降时先盖缸保温，别用热水直接兑。",
    },
    ParamDef {
        key: "ph", name: "pH", unit: "", group: Group::Base,
        lo: 8.0, hi: 8.4, hard_lo: 7.6, hard_hi: 8.6, dec: 2, dose: Dose::None,
        hint: "白天光合作用耗 CO₂，pH 升高；夜里下降。藻盒反着开灯能压住这个波动。",
        high_fix: "多为 CO₂ 过低。别用 pH 缓冲剂硬压，先检查藻盒是否全天开灯、水体是否过度曝气。",
        low_fix: "开窗通风、加强水面扰动；把藻盒改成夜间开灯；KH 偏低时先补 KH。",
    },
    ParamDef {
        key: "orp", name: "ORP", unit: "mV", group: Group::Base,
        lo: 300.0, hi: 400.0, hard_lo: 250.0, hard_hi: 450.0, dec: 0, dose: Dose::None,
        hint: "氧化还原电位，反映水体的氧化能力。无蛋分缸通常偏低，不必追高，稳定更重要。",
        high_fix: "通常无需处理，别用氧化剂去追数字。",
        low_fix: "加强水流、规律换水、控制有机物；不要为了 ORP 去加双氧水或臭氧。",
    },
    ParamDef {
        key: "o2", name: "溶解氧", unit: "mg/L", group: Group::Base,
        lo: 6.0, hi: 8.0, hard_lo: 4.0, hard_hi: 10.0, dec: 1, dose: Dose::None,
        hint: "水温越高溶氧越低。造浪打水面是提高溶氧最省事的方式。",
        high_fix: "无需处理。",
        low_fix: "把造浪朝水面、增加水面扰动；降一点水温；减少喂食与生物密度。",
    },
    ParamDef {
        key: "kh", name: "KH", unit: "dKH", group: Group::Macro,
        lo: 7.0, hi: 9.0, hard_lo: 5.0, hard_hi: 12.0, dec: 1, dose: Dose::KhBicarb,
        hint: "最重要的一项。日波动控制在 0.5 以内；测 KH 别只看数值，要看趋势。",
        high_fix: "立刻停加一切 KH 补充剂，让它自然消耗；同时换水 20% 稀释。别用酸去降 KH。",
        low_fix: "用碳酸氢钠或成品 KH 剂缓慢补，一天最多升 1 dKH，分 2–3 次加。",
    },
    ParamDef {
        key: "ca", name: "钙", unit: "ppm", group: Group::Macro,
        lo: 400.0, hi: 450.0, hard_lo: 320.0, hard_hi: 500.0, dec: 0, dose: Dose::CalciumDi,
        hint: "与 KH 一起被珊瑚消耗。下 LPS 之后每两周测一次。",
        high_fix: "停加钙，等珊瑚消耗；换水稀释。钙高但 KH 低时，先补 KH 再说。",
        low_fix: "用二水氯化钙溶液缓慢补，一天最多升 20 ppm；与 KH 间隔 2 小时以上加。",
    },
    ParamDef {
        key: "mg", name: "镁", unit: "ppm", group: Group::Macro,
        lo: 1250.0, hi: 1350.0, hard_lo: 1050.0, hard_hi: 1500.0, dec: 0, dose: Dose::Magnesium,
        hint: "镁不足时钙和 KH 很难同时稳住。低于 1250 再补，别凭感觉加。",
        high_fix: "停加镁，靠换水稀释。镁很难自然消耗，别指望它自己降。",
        low_fix: "用六水氯化镁补，一天最多升 50 ppm，分次加。先补镁再补钙。",
    },
    ParamDef {
        key: "k", name: "钾", unit: "ppm", group: Group::Macro,
        lo: 380.0, hi: 420.0, hard_lo: 340.0, hard_hi: 460.0, dec: 0, dose: Dose::Generic,
        hint: "影响珊瑚蓝色与紫色显色。换水通常就够，不需要单独补。",
        high_fix: "停加钾，换水稀释。钾偏高很难降，重点在别再加。",
        low_fix: "用成品钾补充剂，按说明剂量的一半开始，分次加并复测。",
    },
    ParamDef {
        key: "sr", name: "锶", unit: "ppm", group: Group::Macro,
        lo: 7.0, hi: 10.0, hard_lo: 5.0, hard_hi: 12.0, dec: 1, dose: Dose::Generic,
        hint: "与钙行为相似，随换水补充即可。绝大多数缸不需要单独添加。",
        high_fix: "换水稀释即可。",
        low_fix: "用成品锶剂，按说明；多数缸靠换水就够，别过度添加。",
    },
    ParamDef {
        key: "b", name: "硼", unit: "ppm", group: Group::Macro,
        lo: 4.0, hi: 6.0, hard_lo: 3.0, hard_hi: 7.0, dec: 1, dose: Dose::Generic,
        hint: "维持 pH 缓冲。正常换水就够，过量的硼很难降下来。",
        high_fix: "换水稀释。硼过量很难处理，重点是别再加。",
        low_fix: "用成品硼剂（硼砂/硼酸配方），按说明小剂量补。",
    },
    ParamDef {
        key: "no3", name: "硝酸盐", unit: "ppm", group: Group::Nutrient,
        lo: 0.0, hi: 10.0, hard_lo: 0.0, hard_hi: 50.0, dec: 1, dose: Dose::None,
        hint: "前 3 个月主要盯它。超过 25 先减喂、加大藻盒收割与换水，别急着上药。",
        high_fix: "减喂 1/3、藻盒收割一半、换水 20%；连续两周看趋势。别用碳源（伏特加/NoPox）。",
        low_fix: "适当增加喂食；长期为 0 反而容易起甲藻，保持在 2–5 最稳。",
    },
    ParamDef {
        key: "po4", name: "磷酸盐", unit: "ppm", group: Group::Nutrient,
        lo: 0.0, hi: 0.05, hard_lo: 0.0, hard_hi: 0.5, dec: 3, dose: Dose::None,
        hint: "测不出是好事。莎莉法在这段读不准，重点看缸壁长藻速度与珊瑚颜色。",
        high_fix: "少量多次用 GFO 吸附（一次别放太多，会连带把 KH 拉低）；同时减喂、换水。",
        low_fix: "增加喂食即可。别为了「有点读数」去专门加磷酸盐。",
    },
    ParamDef {
        key: "no2", name: "亚硝酸盐", unit: "ppm", group: Group::Nutrient,
        lo: 0.0, hi: 0.1, hard_lo: 0.0, hard_hi: 1.0, dec: 2, dose: Dose::None,
        hint: "只在养水期有意义。归零即完成氮循环，之后不用再测。",
        high_fix: "加硝化菌、停喂、等。这是开缸必经阶段，别换水太勤反而拖慢。",
        low_fix: "无需处理，0 才是目标。",
    },
    ParamDef {
        key: "nh3", name: "氨", unit: "ppm", group: Group::Nutrient,
        lo: 0.0, hi: 0.05, hard_lo: 0.0, hard_hi: 1.0, dec: 3, dose: Dose::None,
        hint: "开缸第一周每天测。任何可读的氨都意味着系统还没建立好，别下生物。",
        high_fix: "立刻换水 30–50% + 加硝化菌 + 停喂；先查有没有生物死亡或饵料腐败。",
        low_fix: "无需处理。",
    },
    ParamDef {
        key: "si", name: "硅酸盐", unit: "ppm", group: Group::Nutrient,
        lo: 0.0, hi: 0.5, hard_lo: 0.0, hard_hi: 2.0, dec: 2, dose: Dose::None,
        hint: "硅藻的燃料。用自来水或劣质盐会带进来，褐藻期过后自然下降。",
        high_fix: "改用 RO 水、换水；硅藻会自己把它消耗掉，不用专门去吸附。",
        low_fix: "无需处理。",
    },
    ParamDef {
        key: "cu", name: "铜", unit: "ppm", group: Group::Trace,
        lo: 0.0, hi: 0.03, hard_lo: 0.0, hard_hi: 0.1, dec: 4, dose: Dose::None,
        hint: "主缸绝对不能有铜——它会杀死所有螺、虾、蟹和珊瑚。铜药只能在隔离缸用。",
        high_fix: "立刻停用一切含铜药；上铜吸附剂与活性炭；连续换水 30%；螺虾蟹先移出。",
        low_fix: "不需要补。0 才是正确值。",
    },
    ParamDef {
        key: "i", name: "碘", unit: "ppm", group: Group::Trace,
        lo: 0.03, hi: 0.09, hard_lo: 0.0, hard_hi: 0.2, dec: 3, dose: Dose::Generic,
        hint: "软体与甲壳类蜕壳需要。换水通常足够，过量会抑制珊瑚。",
        high_fix: "停加碘，换水稀释。碘过量会让珊瑚缩、颜色发暗。",
        low_fix: "用成品碘剂，从说明剂量的一半开始，每周一次并复测。",
    },
    ParamDef {
        key: "fe", name: "铁", unit: "ppm", group: Group::Trace,
        lo: 0.0, hi: 0.01, hard_lo: 0.0, hard_hi: 0.05, dec: 4, dose: Dose::Generic,
        hint: "主要影响绿色系珊瑚与藻类。缸里通常不缺，缺铁时绿藻先变白。",
        high_fix: "换水稀释；铁在缸里会很快被消耗，通常不用管。",
        low_fix: "用成品铁剂，按说明的 1/4 剂量开始。绝大多数缸不需要单独补铁。",
    },
];

pub fn by_key(key: &str) -> Option<&'static ParamDef> {
    PARAMS.iter().find(|p| p.key == key)
}
