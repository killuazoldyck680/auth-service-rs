use sqlx::PgPool;
use tracing_subscriber::EnvFilter;

#[derive(Clone)]
struct AppState {
    db: PgPool
}

#[derive(serde::Serialize)]
struct HealthResponse {
    status: &'static str,
    db: &'static str
}

async fn health(axum::extract::State(state): axum::extract::State<AppState>) -> Result<axum::Json<HealthResponse>, axum::http::StatusCode> {
    sqlx::query("SELECT 1").execute(&state.db).await.map_err(|_| axum::http::StatusCode::SERVICE_UNAVAILABLE)?;

    Ok(axum::Json(HealthResponse { status: "ok", db: "connected" }))
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

   let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,auth_service_rs=debug".into());

   tracing_subscriber::fmt().with_env_filter(filter).init();

   let database_url =  std::env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env");

    let port: u16 = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string()).parse().expect("PORT must be a valid u16");

    let db = sqlx::postgres::PgPoolOptions::new().max_connections(10).connect(&database_url).await?;

    sqlx::query("SELECT 1").execute(&db).await?;

    let state = AppState {db};

   let app =  axum::Router::new().route("/health", axum::routing::get(health)).with_state(state);


   let addr =  std::net::SocketAddr::from(([0, 0, 0, 0], port));

    tracing::info!(%addr, "starting auth-service-rs");

   let listener = tokio::net::TcpListener::bind(addr).await?;

    axum::serve(listener, app).await?;
    Ok(())
}
