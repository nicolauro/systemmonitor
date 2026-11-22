use serde::Serialize;

#[derive(Serialize, Clone, Default)]
pub struct SystemInfo {
    pub cpu_usage: f32,
    pub ram_total: u64,
    pub ram_used: u64,
    pub ram_usage: f64,
}