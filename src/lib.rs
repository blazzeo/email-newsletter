use std::net::TcpListener;

use actix_tower::middleware::{RequestId, TracingMiddleware};
use actix_web::dev::Server;
use actix_web::{App, HttpResponse, HttpServer};

pub mod config;
pub mod telemetry;

async fn check_health() -> HttpResponse {
    HttpResponse::Ok().finish()
}

pub fn run(listener: TcpListener) -> Result<Server, std::io::Error> {
    let server = HttpServer::new(|| {
        App::new()
            .wrap(TracingMiddleware::default())
            .wrap(RequestId::new())
            .route("/health", actix_web::web::get().to(check_health))
    })
    .listen(listener)?
    .run();

    Ok(server)
}
