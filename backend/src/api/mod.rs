use sysinfo::System;

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
    routing::get, 
    Json, 
    Router
};

use std::{
    error::Error,
    sync::{Arc, Mutex},
    time::Duration,
};

use tokio::sync::RwLock;
use tokio::time::{self, MissedTickBehavior};

use tower_http::cors::CorsLayer;

use crate::models::SystemInfo;
use crate::system::{cpu, memory};

//Gemeinsamer Zustand für alle API-Anfragen
type SharedSystemInfo = Arc<RwLock<SystemInfo>>;

// CPU und RAM gemeinsam abfragen
fn collect_system_info(sys: &Arc<Mutex<System>>) -> Result<SystemInfo, String> {
    //? ist für Error also hier einfach ein String
    let mut system = sys.lock().map_err(|e| format!("Mutex-Fehler: {e}"))?;
    
    let cpu_usage = cpu::get_cpu_usage(&mut system);
    let ram = memory::get_memory_usage(&mut system);

    //Return
    Ok(SystemInfo {
        cpu_usage,
        ram_total: ram.total,
        ram_used: ram.used,
        ram_usage: ram.usage,
    })
}


// Hintergrundtask starten
fn start_background_task(state: SharedSystemInfo) {
    tokio::spawn(async move {
        // 1. Einmalig beim Start anlegen & initiale CPU-Baseline erfassen
        let sys = Arc::new(Mutex::new(System::new().expect("System-Init Error")));
        if let Ok(mut s) = sys.lock() {
            s.refresh_cpu_usage();
        }

        let mut interval = time::interval(Duration::from_secs(1));
        interval.set_missed_tick_behavior(MissedTickBehavior::Skip);

        loop {
            // Auf den nächsten Messzeitpunkt warten
            interval.tick().await;

            // Zeiger auf dieselbe System-Instanz klonen
            let sys_clone = Arc::clone(&sys);

            // Systemabfrage auf einem Blocking-Thread starten
            let result = tokio::task::spawn_blocking(move || collect_system_info(&sys_clone)).await;

            match result {
                Ok(Ok(system_info)) => {
                    // Cache aktualisieren
                    *state.write().await = system_info;
                }

                Ok(Err(error)) => {
                    eprintln!("Systemabfrage fehlgeschlagen: {error}");
                }

                Err(error) => {
                    eprintln!("Blocking-Task fehlgeschlagen: {error}");
                }
            }
        }
    });
}


// HTTP API
async fn get_system_info(State(state): State<SharedSystemInfo>) -> Json<SystemInfo> {
    let system_info = state.read().await;
    //Return als Json
    Json(system_info.clone())
}

// Nimmt die Verbindung entgegen und wechselt auf WebSocket
async fn ws_handler(ws: WebSocketUpgrade, State(state): State<SharedSystemInfo>,) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

// Schickt jede Sekunde die Daten aus dem Cache an den verbundenen Client
async fn handle_socket(mut socket: WebSocket, state: SharedSystemInfo) {
    let mut interval = time::interval(Duration::from_secs(1));
    interval.set_missed_tick_behavior(MissedTickBehavior::Skip);

    loop {
        interval.tick().await;

        let payload = {
            let system_info = state.read().await;
            serde_json::to_string(&*system_info)
        };

        if let Ok(json_text) = payload {
            if socket.send(Message::Text(json_text.into())).await.is_err() {
                break;
            }
        }
    }
}

// Router erstellen
pub fn create_router() -> Router {
    let state = Arc::new(RwLock::new(SystemInfo::default()));

    // Hintergrundtask starten
    start_background_task(Arc::clone(&state));

    Router::new()
        .route("/api/system", get(get_system_info))
        .route("/ws", get(ws_handler))
        .layer(CorsLayer::permissive())
        .with_state(state)
}