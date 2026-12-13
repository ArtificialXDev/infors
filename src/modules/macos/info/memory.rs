use crate::modules::{enums::MemoryUnit, parsers, sysctl};

pub fn get_memory(memory_percent: bool, memory_unit: MemoryUnit) -> Option<String> {
    let total = sysctl::u64("hw.memsize")?;
    if total == 0 {
        return None;
    }

    let page_size = sysctl::u64("hw.pagesize").unwrap_or(4096);
    let (free, inactive, speculative) = vm_page_counts()?;
    let available = (free + inactive + speculative).saturating_mul(page_size);
    let used = total.saturating_sub(available);

    Some(parsers::format_memory(
        used,
        total,
        memory_percent,
        memory_unit,
    ))
}

/// Free, inactive and speculative page counts straight from the Mach VM.
///
/// `mach_host_self` is marked deprecated in favour of the `mach2` crate; the
/// in-process libc binding is kept so infors needs no extra dependency.
#[allow(deprecated)]
fn vm_page_counts() -> Option<(u64, u64, u64)> {
    // SAFETY: `host_statistics64` writes at most `HOST_VM_INFO64_COUNT`
    // integers into a struct of exactly that size.
    unsafe {
        let mut stats: libc::vm_statistics64 = std::mem::zeroed();
        let mut count = libc::HOST_VM_INFO64_COUNT;
        let host = libc::mach_host_self();
        let status = libc::host_statistics64(
            host,
            libc::HOST_VM_INFO64,
            std::ptr::addr_of_mut!(stats).cast(),
            &mut count,
        );
        if status != libc::KERN_SUCCESS {
            return None;
        }

        Some((
            stats.free_count as u64,
            stats.inactive_count as u64,
            stats.speculative_count as u64,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_is_reported() {
        let value = get_memory(false, MemoryUnit::GiB).expect("hw.memsize must work");
        assert!(value.contains("GiB"), "unexpected memory: {value}");
    }
}
