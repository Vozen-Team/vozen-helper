//! Request budgets for the dashboard API, per signed-in Discord user and per
//! client address, so one user or address cannot spend the bot token's
//! Discord rate limits for every server.
//!
//! - Every request costs 1 from the general budget.
//! - A smaller budget counts Discord work: writes (POST/PUT/PATCH/DELETE)
//!   cost 1, `/api/guilds` costs 1, and the reads that look up member names
//!   (leaderboard, shop orders, activity feed: up to 100 lookups) cost 10.
//!   Other reads cost 0 there; they reach Discord only through the cached
//!   server-access check.
//! - The user is the signed session's Discord user (switching server issues a
//!   new session, so the session id would reset the budget).
//! - Health checks and signed provider callbacks (Stripe, Twitch) are not
//!   counted; OAuth has its own limits (`oauth_limits.rs`).
//! - The address is `cf-connecting-ip`, which Caddy sets only after checking
//!   the Cloudflare peer. Signed-in requests without it are limited per user
//!   only, so a proxy that drops the header cannot throttle everyone at
//!   once; requests with neither share one budget.
use super::*;
use axum::{extract::Request, middleware::Next};
use std::{collections::HashMap, net::IpAddr, sync::Mutex, time::Instant};

const WINDOW_SECONDS: u64 = 60;
const SESSION_REQUESTS: u32 = 180;
const SESSION_DISCORD: u32 = 40;
const ADDRESS_REQUESTS: u32 = 600;
const ADDRESS_DISCORD: u32 = 120;
/// Bound memory: past this many keys in one window, new keys are refused.
const MAX_KEYS: usize = 20_000;

#[derive(Default, Clone, Copy)]
struct Spent {
    requests: u32,
    discord: u32,
}

#[derive(Default)]
struct Window {
    started: Option<Instant>,
    sessions: HashMap<String, Spent>,
    addresses: HashMap<IpAddr, Spent>,
}

#[derive(Default)]
pub struct ApiLimits(Mutex<Window>);

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    Allowed,
    Limited { retry_after: u64 },
}

/// Discord work a request triggers, in budget units.
fn discord_cost(method: &http::Method, path: &str) -> u32 {
    if matches!(
        path,
        "/api/leaderboard" | "/api/economy/shop" | "/api/activity/feed"
    ) {
        return 10;
    }
    if path == "/api/guilds" {
        return 1;
    }
    match *method {
        http::Method::GET | http::Method::HEAD | http::Method::OPTIONS => 0,
        _ => 1,
    }
}

fn exempt(path: &str) -> bool {
    matches!(
        path,
        "/health"
            | "/api/v1/health"
            | "/api/providers/stripe/webhook"
            | "/api/providers/twitch/eventsub"
            | "/twitch/eventsub"
            | "/api/oauth/start"
            | "/api/oauth/callback"
            | "/api/install/start"
    )
}

impl ApiLimits {
    pub(super) fn check_at(
        &self,
        session: Option<&str>,
        address: Option<IpAddr>,
        method: &http::Method,
        path: &str,
        now: Instant,
    ) -> Verdict {
        if exempt(path) || *method == http::Method::OPTIONS {
            return Verdict::Allowed;
        }
        let discord = discord_cost(method, path);
        // Neither a signed user nor a trusted address: one shared budget.
        let address = address.or_else(|| session.is_none().then_some(IpAddr::from([0, 0, 0, 0])));
        let mut window = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let started = *window.started.get_or_insert(now);
        let elapsed = now.saturating_duration_since(started).as_secs();
        if elapsed >= WINDOW_SECONDS {
            *window = Window {
                started: Some(now),
                ..Window::default()
            };
        }
        let retry_after = WINDOW_SECONDS
            .saturating_sub(elapsed.min(WINDOW_SECONDS))
            .max(1);
        let limited = Verdict::Limited { retry_after };
        let over = |spent: Spent, requests: u32, discord_budget: u32| {
            spent.requests + 1 > requests || spent.discord + discord > discord_budget
        };
        if let Some(session) = session {
            if !window.sessions.contains_key(session) && window.sessions.len() >= MAX_KEYS {
                return limited;
            }
            let spent = window.sessions.get(session).copied().unwrap_or_default();
            if over(spent, SESSION_REQUESTS, SESSION_DISCORD) {
                return limited;
            }
        }
        if let Some(address) = address {
            if !window.addresses.contains_key(&address) && window.addresses.len() >= MAX_KEYS {
                return limited;
            }
            let spent = window.addresses.get(&address).copied().unwrap_or_default();
            if over(spent, ADDRESS_REQUESTS, ADDRESS_DISCORD) {
                return limited;
            }
        }
        if let Some(session) = session {
            let spent = window.sessions.entry(session.to_owned()).or_default();
            spent.requests += 1;
            spent.discord += discord;
        }
        if let Some(address) = address {
            let spent = window.addresses.entry(address).or_default();
            spent.requests += 1;
            spent.discord += discord;
        }
        Verdict::Allowed
    }
}

fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .or_else(|| {
            headers
                .get(header::COOKIE)
                .and_then(|v| v.to_str().ok())
                .and_then(|value| {
                    value
                        .split(';')
                        .find_map(|item| item.trim().strip_prefix("vh_session="))
                })
        })
}

/// Axum middleware: refuses over-budget requests with 429 and Retry-After.
pub(super) async fn enforce(
    State(state): State<Arc<ApiState>>,
    request: Request,
    next: Next,
) -> Response {
    let headers = request.headers();
    // Signature check only (no database): an unsigned token has no session
    // budget and is rejected later by the handler anyway.
    let session = session_token(headers)
        .and_then(|token| verify_session(token, &state.session_secret))
        .map(|claims| claims.user_id);
    let address = headers
        .get("cf-connecting-ip")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<IpAddr>().ok());
    let verdict = state.api_limits.check_at(
        session.as_deref(),
        address,
        request.method(),
        request.uri().path(),
        Instant::now(),
    );
    match verdict {
        Verdict::Allowed => next.run(request).await,
        Verdict::Limited { retry_after } => {
            let mut response =
                client_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited").into_response();
            if let Ok(value) = HeaderValue::from_str(&retry_after.to_string()) {
                response.headers_mut().insert(header::RETRY_AFTER, value);
            }
            response
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::Request as HttpRequest;
    use tower::ServiceExt;

    const IP: &str = "203.0.113.7";

    fn ip(value: &str) -> Option<IpAddr> {
        value.parse().ok()
    }

    #[test]
    fn a_session_is_limited_and_recovers_after_the_window() {
        let limits = ApiLimits::default();
        let now = Instant::now();
        for _ in 0..SESSION_REQUESTS {
            assert_eq!(
                limits.check_at(Some("s"), None, &http::Method::GET, "/api/me", now),
                Verdict::Allowed
            );
        }
        assert!(matches!(
            limits.check_at(Some("s"), None, &http::Method::GET, "/api/me", now),
            Verdict::Limited { retry_after: 60 }
        ));
        // Another session is unaffected.
        assert_eq!(
            limits.check_at(Some("t"), None, &http::Method::GET, "/api/me", now),
            Verdict::Allowed
        );
        let later = now + std::time::Duration::from_secs(WINDOW_SECONDS);
        assert_eq!(
            limits.check_at(Some("s"), None, &http::Method::GET, "/api/me", later),
            Verdict::Allowed
        );
    }

    #[test]
    fn discord_bound_requests_have_a_smaller_budget_and_fan_out_costs_more() {
        let limits = ApiLimits::default();
        let now = Instant::now();
        for _ in 0..SESSION_DISCORD / 10 {
            assert_eq!(
                limits.check_at(Some("s"), None, &http::Method::GET, "/api/leaderboard", now),
                Verdict::Allowed
            );
        }
        assert!(matches!(
            limits.check_at(Some("s"), None, &http::Method::GET, "/api/leaderboard", now),
            Verdict::Limited { .. }
        ));
        assert!(matches!(
            limits.check_at(
                Some("s"),
                None,
                &http::Method::PUT,
                "/api/config/features",
                now
            ),
            Verdict::Limited { .. }
        ));
        // Reads that do not reach Discord still pass.
        assert_eq!(
            limits.check_at(Some("s"), None, &http::Method::GET, "/api/me", now),
            Verdict::Allowed
        );
    }

    #[test]
    fn an_address_is_limited_across_sessions() {
        let limits = ApiLimits::default();
        let now = Instant::now();
        for index in 0..ADDRESS_REQUESTS {
            let session = format!("s{}", index % 10);
            assert_eq!(
                limits.check_at(Some(&session), ip(IP), &http::Method::GET, "/api/me", now),
                Verdict::Allowed
            );
        }
        assert!(matches!(
            limits.check_at(Some("fresh"), ip(IP), &http::Method::GET, "/api/me", now),
            Verdict::Limited { .. }
        ));
        assert_eq!(
            limits.check_at(
                Some("fresh"),
                ip("203.0.113.8"),
                &http::Method::GET,
                "/api/me",
                now
            ),
            Verdict::Allowed
        );
    }

    #[test]
    fn member_name_lookups_cost_more_and_anonymous_requests_share_a_budget() {
        let limits = ApiLimits::default();
        let now = Instant::now();
        for _ in 0..SESSION_DISCORD / 10 {
            assert_eq!(
                limits.check_at(
                    Some("u"),
                    None,
                    &http::Method::GET,
                    "/api/activity/feed",
                    now
                ),
                Verdict::Allowed
            );
        }
        assert!(matches!(
            limits.check_at(
                Some("u"),
                None,
                &http::Method::GET,
                "/api/economy/shop",
                now
            ),
            Verdict::Limited { .. }
        ));
        for _ in 0..ADDRESS_REQUESTS {
            assert_eq!(
                limits.check_at(None, None, &http::Method::GET, "/api/me", now),
                Verdict::Allowed
            );
        }
        assert!(matches!(
            limits.check_at(None, None, &http::Method::GET, "/api/me", now),
            Verdict::Limited { .. }
        ));
        // A signed-in user without an address is not in the shared budget.
        assert_eq!(
            limits.check_at(Some("v"), None, &http::Method::GET, "/api/me", now),
            Verdict::Allowed
        );
    }

    #[test]
    fn health_and_signed_callbacks_are_never_counted() {
        let limits = ApiLimits::default();
        let now = Instant::now();
        for _ in 0..(ADDRESS_REQUESTS * 2) {
            for (method, path) in [
                (http::Method::GET, "/health"),
                (http::Method::POST, "/api/providers/stripe/webhook"),
                (http::Method::POST, "/twitch/eventsub"),
            ] {
                assert_eq!(
                    limits.check_at(None, ip(IP), &method, path, now),
                    Verdict::Allowed
                );
            }
        }
    }

    #[tokio::test]
    async fn the_router_answers_429_with_retry_after_and_cors_headers() {
        let store = Store::open(":memory:").unwrap();
        let mut state = super::super::tests::state(store);
        state.allowed_origin = Some("https://vozen.org".into());
        let app = router(state);
        let request = || {
            HttpRequest::get("/api/me")
                .header("cf-connecting-ip", IP)
                .header(header::ORIGIN, "https://vozen.org")
                .body(axum::body::Body::empty())
                .unwrap()
        };
        for _ in 0..ADDRESS_REQUESTS {
            let response = app.clone().oneshot(request()).await.unwrap();
            assert_ne!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        }
        let response = app.clone().oneshot(request()).await.unwrap();
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(response.headers().contains_key(header::RETRY_AFTER));
        assert_eq!(
            response.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
            "https://vozen.org"
        );
    }
}
