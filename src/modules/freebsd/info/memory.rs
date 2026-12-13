use crate::modules::{enums::MemoryUnit, parsers, sysctl};

pub fn get_memory(memory_percent: bool, memory_unit: MemoryUnit) -> Option<String> {
    let total = sysctl::u64("hw.physmem")?;
    if total == 0 {
        return None;
    }

    let page_size = sysctl::u64("hw.pagesize").unwrap_or(4096);
    // vm.stats.vm.* counts match what `top` shows as free/inactive/cache.
    let free = sysctl::u64("vm.stats.vm.v_free_count").unwrap_or(0);
    let inactive = sysctl::u64("vm.stats.vm.v_inactive_count").unwrap_or(0);
    let cache = sysctl::u64("vm.stats.vm.v_cache_count").unwrap_or(0);

    let available = (free + inactive + cache).saturating_mul(page_size);
    let used = total.saturating_sub(available);

    Some(parsers::format_memory(
        used,
        total,
        memory_percent,
        memory_unit,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_is_reported() {
        let value = get_memory(false, MemoryUnit::GiB).expect("hw.physmem must work");
        assert!(value.contains("GiB"), "unexpected memory: {value}");
    }
}
