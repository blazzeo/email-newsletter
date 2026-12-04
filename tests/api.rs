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

fn spawn_app() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("Can't bind listener");
    let port = listener
        .local_addr()
        .unwrap()
        .port();
    let server = zero2prod::run(listener).expect("Failed to start server");
    tokio::spawn(server);
    format!("http://127.0.0.1:{port}")
}
