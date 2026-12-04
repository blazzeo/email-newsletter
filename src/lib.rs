use std::net::TcpListener;

use actix_web::dev::Server;
use actix_web::{App, HttpResponse, HttpServer};

pub mod config;

async fn check_health() -> HttpResponse {
    HttpResponse::Ok().finish()
}

pub fn run(listener: TcpListener) -> Result<Server, std::io::Error> {
    let server =
        HttpServer::new(|| App::new().route("/health", actix_web::web::get().to(check_health)))
            .listen(listener)?
            .run();

    Ok(server)
}
