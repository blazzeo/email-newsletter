use config::ConfigError;
use secrecy::SecretString;
use serde::Deserialize;

#[derive(Copy, Clone, Debug, PartialEq, Deserialize)]
pub enum AppEnv {
    Development,
    Production,
}

fn default_app_port() -> u16 {
    8080
}
fn default_app_host() -> String {
    "0.0.0.0".into()
}

#[derive(Deserialize, Debug)]
pub struct ApplicationConfig {
    #[serde(default = "default_app_port")]
    pub port: u16,
    #[serde(default = "default_app_host")]
    pub host: String,
    pub env: AppEnv,
}

#[derive(Deserialize, Debug)]
pub struct DatabaseConfig {
    pub username: String,
    pub password: SecretString,
    pub host: String,
    pub port: u16,
    pub name: String,
}

#[derive(Deserialize, Debug)]
pub struct RedisConfig {
    pub host: String,
    pub port: u16,
    pub password: SecretString,
}

#[derive(Deserialize, Debug)]
pub struct Config {
    pub database: DatabaseConfig,
    pub application: ApplicationConfig,
    pub redis: RedisConfig,
}

impl Config {
    pub fn from_settings(settings: config::Config) -> Result<Self, ConfigError> {
        settings.try_deserialize()
    }

    pub fn load() -> Result<Config, ConfigError> {
        let settings = config::Config::builder()
            .add_source(config::File::new(
                "configuration.yaml",
                config::FileFormat::Yaml,
            ))
            .add_source(config::Environment::default().separator("__"))
            .build()?;

        settings.try_deserialize::<Config>()
    }
}
