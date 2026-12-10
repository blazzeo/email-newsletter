use crate::routes;
use actix_tower::middleware::{RateLimit, RequestId, TracingMiddleware};
use actix_web::dev::Server;
use actix_web::{App, HttpServer};
use sqlx::PgPool;
use std::net::TcpListener;

pub fn run(
    listener: TcpListener,
    pg_pool: PgPool,
) -> Result<Server, std::io::Error> {
    let database_pool = actix_web::web::Data::new(pg_pool);

    let server = HttpServer::new(move || {
        App::new()
            .wrap(TracingMiddleware::default())
            .wrap(RequestId::new())
            .wrap(RateLimit::new(5, std::time::Duration::from_secs(60)))
            .route("/health", actix_web::web::get().to(routes::check_health))
            .route(
                "/subscriptions",
                actix_web::web::post().to(routes::subscribe),
            )
            .app_data(database_pool.clone())
    })
    .listen(listener)?
    .run();

    Ok(server)
}
