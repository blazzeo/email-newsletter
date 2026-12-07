use actix_web::HttpResponse;

//  GET     /health
pub async fn check_health() -> HttpResponse {
    HttpResponse::Ok().finish()
}
