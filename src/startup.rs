use std::net::TcpListener;

use actix_tower::middleware::{RequestId, TracingMiddleware};
use actix_web::dev::Server;
use actix_web::{App, HttpServer};

use crate::routes;

pub fn run(listener: TcpListener) -> Result<Server, std::io::Error> {
    let server = HttpServer::new(|| {
        App::new()
            .wrap(TracingMiddleware::default())
            .wrap(RequestId::new())
            .route("/health", actix_web::web::get().to(routes::check_health))
            .route(
                "/subscriptions",
                actix_web::web::post().to(routes::subscribe_user),
            )
    })
    .listen(listener)?
    .run();

    Ok(server)
}
