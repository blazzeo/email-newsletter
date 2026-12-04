use serde::Deserialize;
use thiserror::Error;

#[derive(Copy, Clone, Debug, PartialEq, Deserialize)]
pub enum AppEnv {
    Development,
    Production,
}

#[derive(Deserialize, Debug)]
pub struct Config {
    pub port: u16,
    pub ip_address: String,
    pub database_url: String,
    pub env: AppEnv,
}

#[derive(Debug, Error, PartialEq)]
pub enum ConfigError {
    #[error("Missing environment variable {0}")]
    Missing(&'static str),
    #[error("Invalid value for {name}: {value}")]
    Invalid { name: &'static str, value: String },
}

impl Config {
    pub fn from_vars<F>(get: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let port = match get("PORT") {
            None => 8080,
            Some(value) => value
                .parse()
                .map_err(|_| ConfigError::Invalid {
                    name: "PORT",
                    value,
                })?,
        };
        let ip_address = get("ADDRESS").ok_or(ConfigError::Missing("ADDRESS"))?;
        let database_url = get("DATABASE_URL").ok_or(ConfigError::Missing("DATABASE_URL"))?;
        let env = match get("APP_ENV").as_deref() {
            None | Some("development") => AppEnv::Development,
            Some("production") => AppEnv::Production,
            Some(other) => {
                return Err(ConfigError::Invalid {
                    name: "APP_ENV",
                    value: other.into(),
                });
            }
        };

        Ok(Self {
            port,
            ip_address,
            database_url,
            env,
        })
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_vars(|name| std::env::var(name).ok())
    }
}
