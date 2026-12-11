use secrecy::ExposeSecret;
use zero2prod::configuration::{AppEnv, Config};

#[test]
fn check_valid_env_config() {
    temp_env::with_vars(
        [
            ("APPLICATION__PORT", Some("8080")),
            ("APPLICATION__HOST", Some("localhost")),
            ("APPLICATION__ENV", Some("Production")),
            ("DATABASE__HOST", Some("localhost")),
            ("DATABASE__PORT", Some("5432")),
            ("DATABASE__USERNAME", Some("super_user")),
            ("DATABASE__PASSWORD", Some("super_password")),
            ("DATABASE__NAME", Some("newsletter")),
            ("REDIS__HOST", Some("localhost")),
            ("REDIS__PORT", Some("6379")),
            ("REDIS__PASSWORD", Some("some_password")),
        ],
        || {
            let settings = config::Config::builder()
                .add_source(config::Environment::default().separator("__"))
                .build()
                .expect("Failed to create config");

            let config = Config::from_settings(settings);

            dbg!(&config);

            let config = config.unwrap();

            assert_eq!(
                config
                    .database
                    .name,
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
                8080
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
                "localhost"
            );
        },
    );
}

#[test]
fn check_invalid_env_mode() {
    temp_env::with_vars(
        [
            ("APPLICATION__PORT", Some("8080")),
            ("APPLICATION__HOST", Some("localhost")),
            ("APPLICATION__ENV", Some("Prod")),
            ("DATABASE__HOST", Some("localhost")),
            ("DATABASE__PORT", Some("5432")),
            ("DATABASE__USERNAME", Some("super_user")),
            ("DATABASE__PASSWORD", Some("super_password")),
            ("DATABASE__NAME", Some("newsletter")),
            ("REDIS__HOST", Some("localhost")),
            ("REDIS__PORT", Some("6379")),
            ("REDIS__PASSWORD", Some("some_password")),
        ],
        || {
            let settings = config::Config::builder()
                .add_source(config::Environment::default().separator("__"))
                .build()
                .expect("Failed to create config");

            let config = Config::from_settings(settings);

            assert!(config.is_err());
        },
    );
}

#[test]
fn check_missing_db_host() {
    temp_env::with_vars(
        [
            ("APPLICATION__PORT", Some("8080")),
            ("APPLICATION__HOST", Some("localhost")),
            ("APPLICATION__ENV", Some("Production")),
            ("DATABASE__PORT", Some("5432")),
            ("DATABASE__USERNAME", Some("super_user")),
            ("DATABASE__PASSWORD", Some("super_password")),
            ("DATABASE__NAME", Some("newsletter")),
            ("REDIS__HOST", Some("localhost")),
            ("REDIS__PORT", Some("6379")),
            ("REDIS__PASSWORD", Some("some_password")),
        ],
        || {
            let settings = config::Config::builder()
                .add_source(config::Environment::default().separator("__"))
                .build()
                .expect("Failed to create config");

            let config_err = Config::from_settings(settings);

            dbg!(&config_err);

            assert!(config_err.is_err());
        },
    );
}

#[test]
fn check_default_port() {
    temp_env::with_vars(
        [
            ("APPLICATION__HOST", Some("localhost")),
            ("APPLICATION__ENV", Some("Production")),
            ("DATABASE__HOST", Some("localhost")),
            ("DATABASE__PORT", Some("5432")),
            ("DATABASE__USERNAME", Some("super_user")),
            ("DATABASE__PASSWORD", Some("super_password")),
            ("DATABASE__NAME", Some("newsletter")),
            ("REDIS__HOST", Some("localhost")),
            ("REDIS__PORT", Some("6379")),
            ("REDIS__PASSWORD", Some("some_password")),
        ],
        || {
            let settings = config::Config::builder()
                .add_source(config::Environment::default().separator("__"))
                .build()
                .expect("Failed to create config");

            let config = Config::from_settings(settings);

            dbg!(&config);

            let config = config.unwrap();

            assert_eq!(
                config
                    .application
                    .port,
                8080
            );
        },
    );
}
