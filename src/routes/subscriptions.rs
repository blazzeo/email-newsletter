use actix_web::{HttpRequest, HttpResponse, web};
use chrono::Utc;
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct FormData {
    name: String,
    email: String,
}

//  POST    /subscriptions
pub async fn subscribe_user(
    req: HttpRequest,
    form: actix_web::web::Form<FormData>,
    pg_connection: web::Data<PgPool>,
) -> HttpResponse {
    match sqlx::query!(
        r#"
            INSERT INTO subscriptions (id, email, name, subscribed_at)
            VALUES ($1, $2, $3, $4)
        "#,
        Uuid::new_v4(),
        form.email,
        form.name,
        Utc::now()
    )
    .execute(pg_connection.get_ref())
    .await
    {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => {
            tracing::error!(
                "req-id: {};\tError during insertion: {}",
                req.headers()
                    .get("x-request-id")
                    .unwrap()
                    .to_str()
                    .unwrap(),
                e
            );
            HttpResponse::InternalServerError().finish()
        }
    }
}
