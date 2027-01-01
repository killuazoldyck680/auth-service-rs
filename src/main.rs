use tracing_subscriber::EnvFilter;


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

   let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,auth_service_rs=debug".into());

   let database_url =  std::env::var("DATABASE_URL");

    std::env::var("PORT").unwrap_or_else(op).parse::<u16>().expect("PORT must be a valid u16");
}
