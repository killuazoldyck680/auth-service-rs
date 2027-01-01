use sqlx::PgPool;
use tracing_subscriber::EnvFilter;

#[derive(Clone)]
struct AppState {
    db: PgPool
}

struct HealthResponse {
    status: &'static str,
    db: &'static str
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

   let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,auth_service_rs=debug".into());

   tracing_subscriber::fmt().with_env_filter(filter).init();

   let database_url =  std::env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env");

    let port: u16 = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string()).parse().expect("PORT must be a valid u16");

    let pool = sqlx::postgres::PgPoolOptions::new().max_connections(10).connect(&database_url).await?;

    sqlx::query("SELECT 1").execute(&pool).await?;

    Ok(())
}
