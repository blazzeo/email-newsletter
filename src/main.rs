use anyhow::{Context, Result};
use std::net::TcpListener;

use zero2prod::{configuration::Config, database, startup, telemetry};

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    dotenvy::dotenv().ok();

    let config = Config::load_configuration().with_context(|| "Configuration is invalid")?;

    telemetry::init(
        config
            .application
            .env,
    );

    let address = format!(
        "{}:{}",
        config
            .application
            .host,
        config
            .application
            .port
    );

    let listener =
        TcpListener::bind(&address).with_context(|| format!("Can't bind to {}", address))?;

    let pg_pool = database::init(config.database);

    tracing::info!(%address, "Starting server");

    startup::run(listener, pg_pool)
        .context("Failed to initialize HTTP server")?
        .await
        .context("HTTP server encountered error")?;

    Ok(())
}
