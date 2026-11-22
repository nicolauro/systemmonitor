mod api;
mod models;
mod system;

use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let app = api::create_router();

    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Server konnte nicht gestartet werden");

    println!("System Monitor läuft auf http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .expect("Serverfehler");
}