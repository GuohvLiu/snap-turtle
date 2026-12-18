use serde::Deserialize;

const ZH_CN: &str = include_str!("../../src/locales/zh-CN.json");
const EN_US: &str = include_str!("../../src/locales/en-US.json");

#[derive(Debug, Clone, Deserialize)]
pub struct Tray {
    pub tooltip: String,
    pub capture: String,
    pub region: String,
    pub window: String,
    pub full: String,
    pub scroll: String,
    pub record: String,
    pub pin: String,
    pub album: String,
    pub models: String,
    pub settings: String,
    pub quit: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Dict {
    tray: Tray,
}

pub fn tray() -> Tray {
    let (first, second) = if is_chinese() {
        (ZH_CN, EN_US)
    } else {
        (EN_US, ZH_CN)
    };

    let dict: Dict = serde_json::from_str(first)
        .or_else(|_| serde_json::from_str(second))
        .expect("locale file is not valid json");

    dict.tray
}

fn is_chinese() -> bool {
    sys_locale::get_locale()
        .map(|tag| tag.to_lowercase().starts_with("zh"))
        .unwrap_or(false)
}