use secrecy::ExposeSecret;
use std::collections::HashMap;
use zero2prod::configuration::{AppEnv, Config, ConfigError};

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
        ("DATABASE_HOST", "localhost"),
        ("DATABASE_PORT", "5432"),
        ("DATABASE_USERNAME", "super_user"),
        ("DATABASE_PASSWORD", "super_password"),
        ("DATABASE_NAME", "newsletter"),
        ("PORT", "3000"),
        ("APP_ENV", "production"),
        ("ADDRESS", "0.0.0.0"),
    ];

    let config = config_from(&vars).unwrap();

    assert_eq!(
        config
            .database
            .database_name,
        "newsletter"
    );
    assert_eq!(
        config
            .database
            .port,
        5432
    );
    assert_eq!(
        config
            .database
            .host,
        "localhost"
    );
    assert_eq!(
        config
            .database
            .username,
        "super_user"
    );
    assert_eq!(
        config
            .database
            .password
            .expose_secret(),
        "super_password"
    );
    assert_eq!(
        config
            .application
            .port,
        3000
    );
    assert_eq!(
        config
            .application
            .env,
        AppEnv::Production
    );
    assert_eq!(
        config
            .application
            .host,
        "0.0.0.0"
    );
}

#[test]
fn check_invalid_env_mode() {
    let vars = [
        ("DATABASE_HOST", "localhost"),
        ("DATABASE_PORT", "5432"),
        ("DATABASE_USERNAME", "super_user"),
        ("DATABASE_PASSWORD", "super_password"),
        ("DATABASE_NAME", "newsletter"),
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
fn check_missing_db_host() {
    let vars = [
        ("DATABASE_PORT", "5432"),
        ("DATABASE_USERNAME", "super_user"),
        ("DATABASE_PASSWORD", "super_password"),
        ("DATABASE_NAME", "newsletter"),
        ("PORT", "3000"),
        ("APP_ENV", "production"),
        ("ADDRESS", "0.0.0.0"),
    ];

    let config_err = config_from(&vars).unwrap_err();

    assert_eq!(config_err, ConfigError::Missing("DATABASE_HOST"));
}

#[test]
fn check_default_port() {
    let vars = [
        ("DATABASE_HOST", "localhost"),
        ("DATABASE_PORT", "5432"),
        ("DATABASE_USERNAME", "super_user"),
        ("DATABASE_PASSWORD", "super_password"),
        ("DATABASE_NAME", "newsletter"),
        ("APP_ENV", "production"),
        ("ADDRESS", "0.0.0.0"),
    ];

    let config = config_from(&vars).unwrap();

    assert_eq!(
        config
            .application
            .port,
        8080
    );
}
