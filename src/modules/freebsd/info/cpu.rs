use crate::modules::{parsers, sysctl};

/// FreeBSD reports the CPU brand as `hw.model`; there is no unprivileged
/// temperature source, so `show_temp` is accepted and ignored.
pub fn get_cpu(
    cpu_brand: bool,
    show_freq: bool,
    show_cores: bool,
    show_temp: bool,
    speed_shorthand: bool,
    _temp_unit: Option<char>,
) -> Option<String> {
    let brand = sysctl::string("hw.model")?;

    let cores = if show_cores {
        sysctl::u64("hw.ncpu").map(|count| count as u32)
    } else {
        None
    };

    let freq_mhz = if show_freq {
        sysctl::u64("dev.cpu.0.freq")
            .filter(|mhz| *mhz > 0)
            .or_else(|| sysctl::u64("hw.clockrate"))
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
