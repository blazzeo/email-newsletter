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
#[tracing::instrument(name = "Add new subscriber", skip(pg_connection))]
pub async fn subscribe(
    form: actix_web::web::Form<FormData>,
    pg_connection: web::Data<PgPool>,
) -> HttpResponse {
    match insert_subscriber(&pg_connection, &form.name, &form.email).await {
        Ok(_) => HttpResponse::Ok(),
        Err(_) => HttpResponse::InternalServerError(),
    }
    .finish()
}

#[tracing::instrument(name = "Insert new subscriber in DB", skip(pool))]
async fn insert_subscriber(
    pool: &PgPool,
    name: &str,
    email: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
            INSERT INTO subscriptions (id, email, name, subscribed_at)
            VALUES ($1, $2, $3, $4)
        "#,
        Uuid::new_v4(),
        email,
        name,
        Utc::now()
    )
    .execute(pool)
    .await
    .map_err(|e| {
        tracing::error!("Error during insertion: {}", e);
        e
    })?;

    Ok(())
}
