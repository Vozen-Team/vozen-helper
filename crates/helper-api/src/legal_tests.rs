//! Regression tests for the 2026-12 legal fixes in the API.
use super::*;
use axum::{body::Body, http::Request};
use tower::ServiceExt;

const WEBHOOK_SECRET: &str = "whsec_test_0123456789abcdef";

fn stripe_signature(payload: &[u8], timestamp: i64) -> String {
    let mut mac = HmacSha256::new_from_slice(WEBHOOK_SECRET.as_bytes()).unwrap();
    mac.update(timestamp.to_string().as_bytes());
    mac.update(b".");
    mac.update(payload);
    format!(
        "t={timestamp},v1={}",
        hex::encode(mac.finalize().into_bytes())
    )
}

#[tokio::test]
async fn stripe_webhook_keeps_no_customer_details() {
    let store = Store::open(":memory:").unwrap();
    let mut state = super::tests::state(store.clone());
    state.stripe = StripeConnectClient::new("sk_test_0123456789abcdef", WEBHOOK_SECRET);
    assert!(state.stripe.is_some());
    let body = serde_json::json!({
        "id": "evt_legal_1",
        "type": "checkout.session.completed",
        "data": {"object": {
            "customer_details": {"email": "buyer@example.com", "name": "Buyer Name",
                "address": {"line1": "Rua 1", "country": "PT"}},
            "customer_email": "buyer@example.com",
            "metadata": {"guild_id": "100000000000000001", "member_id": "100000000000000002",
                "role_id": "100000000000000003"}
        }}
    })
    .to_string();
    let response = router(state)
        .oneshot(
            Request::post("/api/providers/stripe/webhook")
                .header(
                    "stripe-signature",
                    stripe_signature(body.as_bytes(), Utc::now().timestamp()),
                )
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let stored = store
        .provider_event_payload("stripe", "evt_legal_1")
        .unwrap()
        .expect("event id kept for deduplication");
    assert_eq!(stored, "{}");
    assert!(!stored.contains("buyer@example.com"));
}
