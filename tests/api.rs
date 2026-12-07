use std::net::TcpListener;

#[tokio::test]
async fn check_health() {
    let addr = spawn_app();
    let client = reqwest::Client::new();
    let response = client
        .get(format!("{addr}/health"))
        .send()
        .await
        .unwrap();
    assert!(
        response
            .status()
            .is_success()
    );
    assert_eq!(response.content_length(), Some(0));
}

#[tokio::test]
async fn response_have_request_id() {
    let addr = spawn_app();
    let client = reqwest::Client::new();
    let response = client
        .get(format!("{addr}/health"))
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
}

#[tokio::test]
async fn subscribe_returns_a_200_for_valid_form() {
    let addr = spawn_app();
    let client = reqwest::Client::new();
    let body = "name=Ivan%20Braganets&email=blazzuka%40gmail.com";
    let response = client
        .post(format!("{addr}/subscriptions"))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .expect("Failed to execute request.");

    dbg!(&response);

    assert!(
        response
            .status()
            .is_success()
    );
}

#[tokio::test]
async fn subscribe_returns_a_400_when_data_missing() {
    let addr = spawn_app();
    let client = reqwest::Client::new();

    let test_cases = ["email=blazzuka%40gmail.com", "name=Ivan%20Braganets", ""];

    for invalid_body in test_cases {
        let response = client
            .post(format!("{addr}/subscriptions"))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(invalid_body)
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
}

fn spawn_app() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("Can't bind listener");
    let port = listener
        .local_addr()
        .unwrap()
        .port();
    let server = zero2prod::startup::run(listener).expect("Failed to start server");
    tokio::spawn(server);
    format!("http://127.0.0.1:{port}")
}
