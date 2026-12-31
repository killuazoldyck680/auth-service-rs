
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt().with_env_filter().init();

    std::env::var("DATABASE_URL");

    std::env::var("PORT").unwrap_or_else(op).parse::<u16>();
}
