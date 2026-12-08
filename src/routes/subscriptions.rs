use actix_web::{HttpResponse, web};
use chrono::Utc;
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Deserialize, Debug)]
pub struct FormData {
    name: String,
    email: String,
}

//  POST    /subscriptions
#[tracing::instrument(skip(pg_connection))]
pub async fn subscribe_user(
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
            tracing::error!("Error during insertion: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}
