use actix_web::{App, test, web};

// Since we cannot easily mock the pool and storage for full integration tests without a test DB,
// we will verify the DTO validation logic by unit usage or by hitting endpoints if we mock dependencies.
// However, ValidatedJson extractor is unit-testable if we can construct a request.

// Testing the Validation Extractor Logic via a dummy handler
#[derive(Debug, serde::Serialize, serde::Deserialize, validator::Validate)]
struct TestPayload {
    #[validate(length(min = 3))]
    name: String,
}

async fn test_handler(
    req: backend::common::validation::ValidatedJson<TestPayload>,
) -> actix_web::HttpResponse {
    actix_web::HttpResponse::Ok().json(req.0)
}

#[actix_web::test]
async fn test_validation_extractor_success() {
    let app = test::init_service(App::new().route("/", web::post().to(test_handler))).await;

    let payload = TestPayload {
        name: "valid".to_string(),
    };
    let req = test::TestRequest::post()
        .uri("/")
        .set_json(&payload)
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
}

#[actix_web::test]
async fn test_validation_extractor_failure() {
    let app = test::init_service(App::new().route("/", web::post().to(test_handler))).await;

    let payload = TestPayload {
        name: "no".to_string(),
    };
    let req = test::TestRequest::post()
        .uri("/")
        .set_json(&payload)
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), actix_web::http::StatusCode::BAD_REQUEST);

    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["error"]["code"], "validation_error");
    assert!(!body["error"]["fields"].as_array().unwrap().is_empty());
}

// Check Sanitize
use backend::common::sanitize::Sanitize;

#[actix_web::test]
async fn test_sanitization() {
    let mut s = "  <script>alert('xss')</script> Hello  ".to_string();
    s.sanitize();
    // ammonia cleans HTML tags. It does NOT trim by default unless we implemented it.
    // Our implementation uses `clean(self)`.
    // ammonia::clean("...") returns the cleaned HTML body.
    // "<script>...</script>" -> "" (empty string if it removes script tags entirely).
    // Let's verify what ammonia does. usually removes dangerous tags.
    assert!(!s.contains("<script>"));
    assert!(s.contains("Hello"));
}
