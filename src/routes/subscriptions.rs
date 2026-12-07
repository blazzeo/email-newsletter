use actix_web::{HttpResponse, HttpResponseBuilder, http::StatusCode};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct FormData {
    name: String,
    email: String,
}

//  POST    /subscriptions
pub async fn subscribe_user(form: actix_web::web::Form<FormData>) -> HttpResponse {
    let name = form
        .name
        .clone();
    let email = form
        .email
        .clone();

    HttpResponseBuilder::new(StatusCode::OK).json((name, email))
}
