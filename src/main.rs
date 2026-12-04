use anyhow::Result;
use std::net::TcpListener;

use zero2prod::run;
use zero2prod::{config::Config, telemetry};

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    dotenvy::dotenv()?;
    let config = Config::from_env().unwrap_or_else(|err| {
        eprintln!("configuration invalid: {err}");
        std::process::exit(0);
    });
    telemetry::init(config.env);
    tracing::info!("{:?}", &config);
    let listener = TcpListener::bind(format!("{}:{}", config.ip_address, config.port))
        .expect("Can't bind listener");

    tracing::info!("Starting server on {}:{}", config.ip_address, config.port);

    let _ = run(listener)?.await;

    Ok(())
}
