use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use thiserror::Error;

#[derive(Copy, Clone, Debug, PartialEq, Deserialize)]
pub enum AppEnv {
    Development,
    Production,
}

#[derive(Deserialize, Debug)]
pub struct DatabaseConfig {
    pub username: String,
    pub password: SecretString,
    pub host: String,
    pub port: u16,
    pub database_name: String,
}

impl DatabaseConfig {
    pub fn connection_string(&self) -> String {
        format!(
            "postgres://{}:{}@{}:{}/{}",
            self.username,
            self.password
                .expose_secret(),
            self.host,
            self.port,
            self.database_name
        )
    }
}

#[derive(Deserialize, Debug)]
pub struct Config {
    pub port: u16,
    pub ip_address: String,
    pub database_config: DatabaseConfig,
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

        let db_host = get("DATABASE_HOST").ok_or(ConfigError::Missing("DATABASE_HOST"))?;
        let db_port_str = get("DATABASE_PORT").ok_or(ConfigError::Missing("DATABASE_PORT"))?;

        let db_port = db_port_str
            .parse::<u16>()
            .map_err(|_| ConfigError::Invalid {
                name: "DATABASE_PORT",
                value: db_port_str.to_string(),
            })?;
        let db_username =
            get("DATABASE_USERNAME").ok_or(ConfigError::Missing("DATABASE_USERNAME"))?;
        let db_password =
            get("DATABASE_PASSWORD").ok_or(ConfigError::Missing("DATABASE_PASSWORD"))?;
        let db_name = get("DATABASE_NAME").ok_or(ConfigError::Missing("DATABASE_NAME"))?;

        let database_config = DatabaseConfig {
            username: db_username,
            password: SecretString::from(db_password),
            port: db_port,
            host: db_host,
            database_name: db_name,
        };

        Ok(Self {
            port,
            ip_address,
            database_config,
            env,
        })
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_vars(|name| std::env::var(name).ok())
    }

    pub fn load_configuration() -> Result<Config, config::ConfigError> {
        let settings = config::Config::builder()
            .add_source(config::File::new(
                "configuration.yaml",
                config::FileFormat::Yaml,
            ))
            .build()?;

        settings.try_deserialize::<Config>()
    }
}
