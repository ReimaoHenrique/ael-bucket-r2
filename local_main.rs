use ael_bucket_r2::router;
use axum::serve;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let listener = TcpListener::bind("0.0.0.0:3001").await.unwrap();
    println!("listening on http://0.0.0.0:3001");
    serve(listener, router::router()).await.unwrap();
}
