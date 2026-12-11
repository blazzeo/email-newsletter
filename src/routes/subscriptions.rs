use actix_web::{HttpResponse, web};
use chrono::Utc;
use once_cell::sync::Lazy;
use regex::Regex;
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::startup::AppData;

static NAME_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[\w\s\-]+$").unwrap());
static EMAIL_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b").unwrap());

#[derive(Deserialize, Debug)]
pub struct SubscribeFormData {
    name: String,
    email: String,
}

//  POST    /subscriptions
#[tracing::instrument(name = "Add new subscriber", skip(app_data))]
pub async fn subscribe(
    form: actix_web::web::Form<SubscribeFormData>,
    app_data: web::Data<AppData>,
) -> HttpResponse {
    if !NAME_RE.is_match(&form.name) {
        return HttpResponse::BadRequest().finish();
    }
    if !EMAIL_RE.is_match(&form.email) {
        return HttpResponse::BadRequest().finish();
    }

    match insert_subscriber(&app_data.pg_pool, &form.name, &form.email).await {
        Ok(_) => HttpResponse::Created(),
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            tracing::info!("Duplicate subscriber (email already exists)");
            HttpResponse::Conflict() // 409
        }
        Err(e) => {
            tracing::error!("Unexpected DB error: {e:?}");
            HttpResponse::InternalServerError()
        }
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
