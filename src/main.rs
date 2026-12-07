use anyhow::Result;
use std::net::TcpListener;

use zero2prod::{configuration::Config, database, startup, telemetry};

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    dotenvy::dotenv()?;
    let config = Config::load_configuration().unwrap_or_else(|err| {
        eprintln!("configuration invalid: {err}");
        std::process::exit(0);
    });
    telemetry::init(config.env);
    tracing::info!("{:?}", &config);
    let listener = TcpListener::bind(format!("{}:{}", config.ip_address, config.port))
        .expect("Can't bind listener");

    let pg_pool = database::init(config.database_config);

    tracing::info!("Starting server on {}:{}", config.ip_address, config.port);

    let _ = startup::run(listener, pg_pool)?.await;

    Ok(())
}
