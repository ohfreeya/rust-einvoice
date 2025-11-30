mod app;
mod handlers;
mod middleware;
mod routes;

use axum;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let app = app::create_app();
    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app)
    .await
    .unwrap();
}