use crate::routes;
use actix_tower::middleware::{RateLimit, RequestId, Timeout, TracingMiddleware};
use actix_web::{App, HttpServer, dev::Server, web};
use sqlx::PgPool;
use std::{net::TcpListener, time::Duration};

pub struct AppData {
    pub pg_pool: PgPool,
}

pub fn run(
    listener: TcpListener,
    pg_pool: PgPool,
) -> Result<Server, std::io::Error> {
    let app_data = actix_web::web::Data::new(AppData {
        pg_pool: pg_pool.clone(),
    });

    let server = HttpServer::new(move || {
        App::new()
            .wrap(TracingMiddleware::default())
            .wrap(RequestId::new())
            .wrap(Timeout::new(Duration::from_secs(15)))
            .route("/health", actix_web::web::get().to(routes::check_health))
            .service(
                web::scope("")
                    .wrap(RateLimit::new(5, Duration::from_secs(60)))
                    .route(
                        "/subscriptions",
                        actix_web::web::post().to(routes::subscribe),
                    ),
            )
            .app_data(app_data.clone())
    })
    .listen(listener)?
    .run();

    Ok(server)
}
