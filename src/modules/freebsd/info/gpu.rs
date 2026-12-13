use std::time::Duration;

use crate::modules::{cmd, parsers};

pub fn get_gpus() -> Vec<String> {
    let gpus = cmd::run("pciconf", &["-lv"], Duration::from_millis(1500))
        .map(|text| parsers::parse_pciconf_gpus(&text))
        .unwrap_or_default();

    if gpus.is_empty() {
        vec!["Unknown GPU".to_string()]
    } else {
        gpus
    }
}
