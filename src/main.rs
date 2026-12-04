use anyhow::Result;
use std::net::TcpListener;

use zero2prod::config::Config;
use zero2prod::run;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    dotenvy::dotenv()?;
    let config = Config::from_env().unwrap_or_else(|err| {
        eprintln!("configuration invalid: {err}");
        std::process::exit(0);
    });
    let listener = TcpListener::bind(format!("{}:{}", config.ip_address, config.port))
        .expect("Can't bind listener");

    let _ = run(listener)?.await;

    Ok(())
}
