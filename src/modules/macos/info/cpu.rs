use crate::modules::{parsers, sysctl};

/// Apple Silicon exposes no `hw.cpufrequency`, so the clock is only reported
/// on Intel Macs. Temperatures need `powermetrics` (root) and are omitted.
pub fn get_cpu(
    cpu_brand: bool,
    show_freq: bool,
    show_cores: bool,
    show_temp: bool,
    speed_shorthand: bool,
    _temp_unit: Option<char>,
) -> Option<String> {
    let brand = sysctl::string("machdep.cpu.brand_string")
        .or_else(|| sysctl::string("hw.model").map(|model| format!("Apple {model}")))?;

    let cores = if show_cores {
        sysctl::u64("hw.logicalcpu")
            .or_else(|| sysctl::u64("hw.ncpu"))
            .map(|count| count as u32)
    } else {
        None
    };

    let freq_mhz = if show_freq {
        sysctl::u64("hw.cpufrequency_max")
            .or_else(|| sysctl::u64("hw.cpufrequency"))
            .map(|hz| hz / 1_000_000)
    } else {
        None
    };

    let _ = show_temp;

    let brand = parsers::clean_cpu_brand(&brand, cpu_brand);
    if brand.is_empty() {
        return None;
    }

    Some(parsers::format_cpu(
        &brand,
        cores,
        freq_mhz,
        speed_shorthand,
    ))
}
