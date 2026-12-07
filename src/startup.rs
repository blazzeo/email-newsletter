use std::net::TcpListener;

use actix_tower::middleware::{RequestId, TracingMiddleware};
use actix_web::dev::Server;
use actix_web::{App, HttpServer};
use sqlx::PgPool;

use crate::routes;

pub fn run(
    listener: TcpListener,
    pg_pool: PgPool,
) -> Result<Server, std::io::Error> {
    let database_connection = actix_web::web::Data::new(pg_pool);

    let server = HttpServer::new(move || {
        App::new()
            .wrap(TracingMiddleware::default())
            .wrap(RequestId::new())
            .route("/health", actix_web::web::get().to(routes::check_health))
            .route(
                "/subscriptions",
                actix_web::web::post().to(routes::subscribe_user),
            )
            .app_data(database_connection.clone())
    })
    .listen(listener)?
    .run();

    Ok(server)
}
