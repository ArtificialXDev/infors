use std::time::Duration;

use crate::modules::{cmd, parsers, sysctl};

pub fn get_gpus() -> Vec<String> {
    // `system_profiler` is the only source of PCIe GPU names, but it is slow;
    // the timeout keeps a hung profiler from stalling the whole run.
    if let Some(text) = cmd::run(
        "system_profiler",
        &["-detailLevel", "mini", "SPDisplaysDataType"],
        Duration::from_millis(3000),
    ) {
        let gpus = parsers::parse_system_profiler_displays(&text);
        if !gpus.is_empty() {
            return gpus;
        }
    }

    // Apple Silicon always has an integrated GPU named after the SoC.
    if let Some(brand) = sysctl::string("machdep.cpu.brand_string")
        && brand.starts_with("Apple ")
    {
        return vec![format!("{brand} (Integrated)")];
    }

    vec!["Unknown GPU".to_string()]
}
