use crate::configuration::DatabaseConfig;
use secrecy::ExposeSecret;
use sqlx::{
    self, PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};

pub fn init(config: DatabaseConfig) -> PgPool {
    let connection_options = PgConnectOptions::new()
        .host(&config.host)
        .port(config.port)
        .database(&config.database_name)
        .username(&config.username)
        .password(
            &config
                .password
                .expose_secret(),
        );

    PgPoolOptions::new().connect_lazy_with(connection_options)
}
