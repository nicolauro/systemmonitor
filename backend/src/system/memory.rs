use sysinfo::System;

pub fn get_memory_usage() -> Result<MemoryInfo, Box<dyn std::error::Error + Send + Sync>> {
    let mut system = System::new()?;

    system.refresh_memory();

    let total = system.total_memory();
    let used = system.used_memory();

    let usage = if total > 0 {
        (used as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    Ok(MemoryInfo{
        total,
        used,
        usage,
    })
}

pub struct MemoryInfo {
    pub total: u64,
    pub used: u64,
    pub usage: f64,
}