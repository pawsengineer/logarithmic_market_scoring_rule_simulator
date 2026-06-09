mod handlers;
mod state;

use state::AppState;

#[tokio::main]
async fn main() {
    let state = AppState::new();
    let app = handlers::create_router(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("LMSR server running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
