use axum::{routing::get, Json, Router};

use crate::models::SystemInfo;
use crate::system::{cpu, memory};

async fn get_system_info() -> Json<SystemInfo> {
    let cpu_usage = cpu::get_cpu_usage();

    let ram = memory::get_memory_usage()
        .expect("Fehler beim Abrufen des Arbeitsspeichers");

    Json(SystemInfo {
        cpu_usage,
        ram_total: ram.total,
        ram_used: ram.used,
        ram_usage: ram.usage,
    })
}

pub fn create_router() -> Router {
    Router::new()
        .route("/api/system", get(get_system_info))
}