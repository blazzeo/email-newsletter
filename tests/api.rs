use actix_web::dev::ServerHandle;
use reqwest::StatusCode;
use sqlx::PgPool;
use std::net::TcpListener;

struct TestApp {
    address: String,
    pg_pool: PgPool,
    server_handler: ServerHandle,
}

impl TestApp {
    pub async fn stop(self) {
        self.server_handler
            .stop(true)
            .await
    }
}

#[sqlx::test]
async fn check_health(pg_pool: PgPool) {
    let app = spawn_app(pg_pool).await;

    let client = reqwest::Client::new();
    let response = client
        .get(format!("{}/health", app.address))
        .send()
        .await
        .unwrap();
    assert!(
        response
            .status()
            .is_success()
    );
    assert_eq!(response.content_length(), Some(0));

    app.stop()
        .await;
}

#[sqlx::test]
async fn response_have_request_id(pg_pool: PgPool) {
    let app = spawn_app(pg_pool).await;

    let client = reqwest::Client::new();
    let response = client
        .get(format!("{}/health", app.address))
        .send()
        .await
        .unwrap();
    assert!(
        response
            .status()
            .is_success()
    );
    assert!(
        response
            .headers()
            .get("x-request-id")
            .is_some()
    );

    app.stop()
        .await;
}

#[sqlx::test]
async fn subscribe_returns_201_for_valid_form(pg_pool: PgPool) {
    let app = spawn_app(pg_pool).await;

    let client = reqwest::Client::new();
    let body = "name=Test%20User&email=john%40example.com";
    let response = client
        .post(format!("{}/subscriptions", app.address))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .expect("Failed to execute request.");

    assert!(
        response
            .status()
            .is_success(),
        "expected 2xx, got {} — body was sent as: {}",
        response.status(),
        body
    );

    let saved = sqlx::query!(
        "SELECT email, name FROM subscriptions WHERE name = $1",
        "Test User"
    )
    .fetch_one(&app.pg_pool)
    .await
    .expect("Failed to fetch saved record");

    assert_eq!(saved.name, "Test User");
    assert_eq!(saved.email, "john@example.com");

    app.stop()
        .await;
}

#[sqlx::test]
async fn subscribe_returns_400_when_data_missing(pg_pool: PgPool) {
    let app = spawn_app(pg_pool).await;

    let test_cases = ["email=blazzuka%40gmail.com", "name=Ivan%20Braganets", ""];
    let client = reqwest::Client::new();

    for invalid_body in test_cases {
        let response = client
            .post(format!("{}/subscriptions", app.address))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(invalid_body)
            .send()
            .await
            .expect("Failed to execute request.");

        assert_eq!(
            response
                .status()
                .as_u16(),
            StatusCode::BAD_REQUEST
        );
    }

    app.stop()
        .await;
}

#[sqlx::test]
async fn subscribe_returns_400_when_data_invalid(pg_pool: PgPool) {
    let app = spawn_app(pg_pool).await;

    let invalid_test_cases = [
        "name=&email=test%40example.com",
        "name=john&email=%40example.com",
        "name=john&email= %40example.com",
        "name=john&email=test%40example",
    ];
    let client = reqwest::Client::new();

    for body in invalid_test_cases {
        let response = client
            .post(format!("{}/subscriptions", app.address))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(body)
            .send()
            .await
            .expect("Failed to execute request.");

        assert_eq!(
            400,
            response
                .status()
                .as_u16()
        );
    }

    app.stop()
        .await;
}

#[sqlx::test]
async fn subscribe_returns_409_for_duplicate_form(pg_pool: PgPool) {
    let app = spawn_app(pg_pool).await;

    let client = reqwest::Client::new();
    let body = "name=Test%20User&email=john%40example.com";

    let response = client
        .post(format!("{}/subscriptions", app.address))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .expect("Failed to execute request.");

    assert!(
        response
            .status()
            .is_success(),
        "expected 2xx, got {} — body was sent as: {}",
        response.status(),
        body
    );

    let saved = sqlx::query!(
        "SELECT email, name FROM subscriptions WHERE name = $1",
        "Test User"
    )
    .fetch_one(&app.pg_pool)
    .await
    .expect("Failed to fetch saved record");

    assert_eq!(saved.name, "Test User");
    assert_eq!(saved.email, "john@example.com");

    let response = client
        .post(format!("{}/subscriptions", app.address))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .expect("Failed to execute request.");

    assert_eq!(
        response.status(),
        StatusCode::CONFLICT,
        "expected 409, got {} — body was sent as: {}",
        response.status(),
        body
    );

    app.stop()
        .await;
}

#[sqlx::test]
async fn check_rate_limiter_blocks_6_requests(pg_pool: PgPool) {
    let app = spawn_app(pg_pool).await;
    let client = reqwest::Client::new();

    for req_id in 0..=5 {
        let body = "name=Test%20User&email=john%40example.com";

        let response = client
            .post(format!("{}/subscriptions", app.address))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(body)
            .send()
            .await
            .expect("Failed to execute request.");

        dbg!(response.status());

        match req_id {
            0 => assert_eq!(
                response.status(),
                StatusCode::CREATED,
                "Expected CREATED got {}",
                response.status()
            ),
            1..=4 => assert_eq!(
                response.status(),
                StatusCode::CONFLICT,
                "Expected CONFLICT got {}",
                response.status()
            ),
            5 => assert_eq!(
                response.status(),
                StatusCode::TOO_MANY_REQUESTS,
                "Expected CONFLICT got {}",
                response.status()
            ),
            _ => panic!("UB"),
        }
    }

    app.stop()
        .await;
}

async fn spawn_app(pg_pool: PgPool) -> TestApp {
    let listener = TcpListener::bind("127.0.0.1:0").expect("Can't bind listener");
    let port = listener
        .local_addr()
        .unwrap()
        .port();

    let server =
        zero2prod::startup::run(listener, pg_pool.clone()).expect("Failed to start server");

    let server_handler = server.handle();

    tokio::spawn(server);

    TestApp {
        address: format!("http://127.0.0.1:{port}"),
        pg_pool,
        server_handler,
    }
}
