use std::collections::HashMap;
use zero2prod::config::{self, Config, ConfigError};

fn config_from(vars: &[(&str, &str)]) -> Result<Config, ConfigError> {
    let map: HashMap<String, String> = vars
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();

    Config::from_vars(|name| {
        map.get(name)
            .cloned()
    })
}

#[test]
fn check_valid_config() {
    let vars = [
        ("DATABASE_URL", "postgres://localhost/test"),
        ("PORT", "3000"),
        ("APP_ENV", "production"),
        ("ADDRESS", "0.0.0.0"),
    ];

    let config = config_from(&vars).unwrap();

    assert_eq!(config.port, 3000);
    assert_eq!(config.database_url, "postgres://localhost/test");
    assert_eq!(config.env, config::AppEnv::Production);
    assert_eq!(config.ip_address, "0.0.0.0");
}

#[test]
fn check_invalid_env_mode() {
    let vars = [
        ("DATABASE_URL", "postgres://localhost/test"),
        ("PORT", "3000"),
        ("APP_ENV", "prod"),
        ("ADDRESS", "0.0.0.0"),
    ];

    let config_err = config_from(&vars).unwrap_err();

    assert_eq!(
        config_err,
        ConfigError::Invalid {
            name: "APP_ENV",
            value: "prod".to_string()
        }
    );
}

#[test]
fn check_missing_db_url() {
    let vars = [
        ("PORT", "3000"),
        ("APP_ENV", "production"),
        ("ADDRESS", "0.0.0.0"),
    ];

    let config_err = config_from(&vars).unwrap_err();

    assert_eq!(config_err, ConfigError::Missing("DATABASE_URL"));
}

#[test]
fn check_default_port() {
    let vars = [
        ("DATABASE_URL", "postgres"),
        ("APP_ENV", "production"),
        ("ADDRESS", "0.0.0.0"),
    ];

    let config = config_from(&vars).unwrap();

    assert_eq!(config.port, 8080);
}
