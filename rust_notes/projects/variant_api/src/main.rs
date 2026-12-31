use variant_api::{AppState, app, connect, demo_tokens};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // e.g. DATABASE_URL=sqlite://variants.db?mode=rwc ; defaults to a file next to the binary
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://variants.db?mode=rwc".into());
    let db = connect(&url).await?;
    let state = AppState { db, tokens: demo_tokens() };

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("listening on http://{}", listener.local_addr()?);
    axum::serve(listener, app(state))
        .with_graceful_shutdown(async { tokio::signal::ctrl_c().await.ok(); })
        .await?;
    Ok(())
}
