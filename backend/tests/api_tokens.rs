mod common;

use axum::http::{StatusCode, header};
use common::{bearer_request, login, request, request_with_headers, test_app};
use serde_json::{Value, json};

const HOUR: i64 = 3600;
const START: i64 = 2_000_000 * HOUR;

async fn create_token(app: &axum::Router, cookie: &str, body: Value) -> (String, Value) {
    let headers = [(header::COOKIE, cookie.to_string())];
    let (status, created, response_headers) =
        request_with_headers(app, "POST", "/api/v1/tokens", &headers, Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    assert_eq!(response_headers[header::CACHE_CONTROL], "no-store");
    let secret = created["secret"].as_str().unwrap().to_string();
    (secret, created["token"].clone())
}

async fn create_resource(app: &axum::Router, admin: &str, kind: &str, name: &str) -> String {
    let (uri, body) = match kind {
        "tofino" => ("/api/v1/admin/tofinos", json!({"name": name, "version": 2})),
        _ => (
            "/api/v1/admin/servers",
            json!({"name": name, "reservable": true}),
        ),
    };
    let (status, created) = request(app, "POST", uri, Some(admin), Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    created["id"].as_str().unwrap().to_string()
}

fn by_name<'a>(availability: &'a Value, name: &str) -> &'a Value {
    availability["resources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|resource| resource["name"] == name)
        .unwrap_or_else(|| panic!("{name} missing from {availability}"))
}

#[tokio::test]
async fn token_round_trip_books_and_releases_as_its_owner() {
    let (_state, app) = test_app().await;
    let admin = login(&app, "admin", true).await;
    let alice = login(&app, "alice", false).await;
    create_resource(&app, &admin, "tofino", "tofino-1").await;

    let (secret, token) = create_token(
        &app,
        &alice,
        json!({"name": " eval runner ", "expires_in_days": 30}),
    )
    .await;
    assert!(secret.starts_with("rsvp_"));
    assert_eq!(token["name"], "eval runner");
    assert!(secret.starts_with(token["prefix"].as_str().unwrap()));
    assert!(token["expires_at"].as_i64().unwrap() > token["created_at"].as_i64().unwrap());
    assert!(token["last_used_at"].is_null());

    // whoami
    let (status, me) = bearer_request(&app, "GET", "/api/v1/auth/me", &secret, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["user"]["display_name"], "alice");
    assert_eq!(me["user"]["is_admin"], false);

    let (status, booking) = bearer_request(
        &app,
        "POST",
        "/api/v1/bookings",
        &secret,
        Some(json!({"resource": "tofino-1", "start_ts": START, "end_ts": START + 2 * HOUR, "comment": "eval"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{booking}");
    assert_eq!(booking["resource_name"], "tofino-1");
    assert_eq!(booking["user_display_name"], "alice");
    let booking_id = booking["id"].as_str().unwrap().to_string();

    let (status, fetched) = bearer_request(
        &app,
        "GET",
        &format!("/api/v1/bookings/{booking_id}"),
        &secret,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched["comment"], "eval");

    let (status, mine) = bearer_request(
        &app,
        "GET",
        "/api/v1/bookings?mine=true&resource=tofino-1",
        &secret,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(mine["bookings"].as_array().unwrap().len(), 1);

    let (status, _) = bearer_request(
        &app,
        "DELETE",
        &format!("/api/v1/bookings/{booking_id}"),
        &secret,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // The listing never exposes the secret and records usage.
    let (status, list) = request(&app, "GET", "/api/v1/tokens", Some(&alice), None).await;
    assert_eq!(status, StatusCode::OK);
    let tokens = list["tokens"].as_array().unwrap();
    assert_eq!(tokens.len(), 1);
    assert!(tokens[0].get("secret").is_none());
    assert!(!list.to_string().contains(&secret));
    assert!(tokens[0]["last_used_at"].is_i64());

    // Tokens are per user.
    let (_, other) = request(&app, "GET", "/api/v1/tokens", Some(&admin), None).await;
    assert!(other["tokens"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn tokens_never_carry_admin_rights_or_manage_tokens() {
    let (_state, app) = test_app().await;
    let admin = login(&app, "admin", true).await;
    let bob = login(&app, "bob", false).await;
    let tofino_id = create_resource(&app, &admin, "tofino", "tofino-1").await;
    let (secret, token) = create_token(&app, &admin, json!({"name": "admin token"})).await;
    assert!(token["expires_at"].is_null());

    let (_, me) = bearer_request(&app, "GET", "/api/v1/auth/me", &secret, None).await;
    assert_eq!(me["user"]["is_admin"], false);

    for (method, uri) in [
        ("GET", "/api/v1/admin/settings"),
        ("GET", "/api/v1/admin/caldav/calendars"),
        ("POST", "/api/v1/admin/servers"),
    ] {
        let (status, _) = bearer_request(&app, method, uri, &secret, Some(json!({}))).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {uri}");
    }

    // Token management requires a browser session.
    let token_id = token["id"].as_str().unwrap();
    for (method, uri, body) in [
        ("GET", "/api/v1/tokens".to_string(), None),
        (
            "POST",
            "/api/v1/tokens".to_string(),
            Some(json!({"name": "x"})),
        ),
        ("DELETE", format!("/api/v1/tokens/{token_id}"), None),
    ] {
        let (status, _) = bearer_request(&app, method, &uri, &secret, body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {uri}");
    }

    // An admin's token cannot delete someone else's booking.
    let (_, booking) = request(
        &app,
        "POST",
        "/api/v1/bookings",
        Some(&bob),
        Some(json!({"tofino_id": tofino_id, "start_ts": START, "end_ts": START + HOUR})),
    )
    .await;
    let (status, _) = bearer_request(
        &app,
        "DELETE",
        &format!("/api/v1/bookings/{}", booking["id"].as_str().unwrap()),
        &secret,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn invalid_revoked_and_expired_tokens_are_rejected() {
    let (state, app) = test_app().await;
    let alice = login(&app, "alice", false).await;
    let (secret, token) = create_token(&app, &alice, json!({"name": "ci"})).await;

    let (status, _) = bearer_request(&app, "GET", "/api/v1/bookings", &secret, None).await;
    assert_eq!(status, StatusCode::OK);

    for value in [
        "Bearer rsvp_not-a-real-token".to_string(),
        "Bearer garbage".to_string(),
        "Bearer ".to_string(),
        format!("Basic {secret}"),
    ] {
        let headers = [(header::AUTHORIZATION, value.clone())];
        let (status, _, _) =
            request_with_headers(&app, "GET", "/api/v1/bookings", &headers, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{value}");
    }

    // A bad bearer token does not fall back to a valid session cookie.
    let headers = [
        (header::AUTHORIZATION, "Bearer rsvp_wrong".to_string()),
        (header::COOKIE, alice.clone()),
    ];
    let (status, _, _) =
        request_with_headers(&app, "GET", "/api/v1/bookings", &headers, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // /auth/me reports "not signed in" rather than failing.
    let (status, me, _) =
        request_with_headers(&app, "GET", "/api/v1/auth/me", &headers, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(me["user"].is_null());

    // Expired.
    sqlx::query("UPDATE api_tokens SET expires_at = 1 WHERE id = ?")
        .bind(token["id"].as_str().unwrap())
        .execute(&state.db)
        .await
        .unwrap();
    let (status, _) = bearer_request(&app, "GET", "/api/v1/bookings", &secret, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Revoked.
    let (secret, token) = create_token(&app, &alice, json!({"name": "ci 2"})).await;
    let uri = format!("/api/v1/tokens/{}", token["id"].as_str().unwrap());
    let other = login(&app, "mallory", false).await;
    let (status, _) = request(&app, "DELETE", &uri, Some(&other), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = request(&app, "DELETE", &uri, Some(&alice), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = bearer_request(&app, "GET", "/api/v1/bookings", &secret, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn token_creation_validates_name_and_lifetime() {
    let (_state, app) = test_app().await;
    let alice = login(&app, "alice", false).await;
    for body in [
        json!({"name": "  "}),
        json!({"name": "x".repeat(101)}),
        json!({"name": "ok", "expires_in_days": 0}),
        json!({"name": "ok", "expires_in_days": 3651}),
    ] {
        let (status, _) = request(
            &app,
            "POST",
            "/api/v1/tokens",
            Some(&alice),
            Some(body.clone()),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    }
    let (status, _) = request(
        &app,
        "POST",
        "/api/v1/tokens",
        None,
        Some(json!({"name": "ok"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn availability_lists_bookable_resources_with_conflicts() {
    let (_state, app) = test_app().await;
    let admin = login(&app, "admin", true).await;
    let alice = login(&app, "alice", false).await;
    let busy = create_resource(&app, &admin, "tofino", "tofino-busy").await;
    create_resource(&app, &admin, "tofino", "tofino-free").await;
    let inactive = create_resource(&app, &admin, "tofino", "tofino-off").await;
    create_resource(&app, &admin, "server", "compute-1").await;
    let (status, _) = request(
        &app,
        "POST",
        "/api/v1/admin/servers",
        Some(&admin),
        Some(json!({"name": "not-bookable"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = request(
        &app,
        "PATCH",
        &format!("/api/v1/admin/tofinos/{inactive}"),
        Some(&admin),
        Some(json!({"active": false})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = request(
        &app,
        "POST",
        "/api/v1/bookings",
        Some(&alice),
        Some(json!({"tofino_id": busy, "start_ts": START, "end_ts": START + 2 * HOUR})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (secret, _) = create_token(&app, &alice, json!({"name": "eval"})).await;

    let uri = format!("/api/v1/availability?from={START}&to={}", START + HOUR);
    let (status, body) = bearer_request(&app, "GET", &uri, &secret, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let names: Vec<&str> = body["resources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|resource| resource["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["tofino-busy", "tofino-free", "compute-1"]);
    let busy_entry = by_name(&body, "tofino-busy");
    assert_eq!(busy_entry["free"], false);
    assert_eq!(busy_entry["resource_type"], "tofino");
    assert_eq!(busy_entry["conflicts"][0]["user_display_name"], "alice");
    assert_eq!(by_name(&body, "tofino-free")["free"], true);
    assert_eq!(by_name(&body, "compute-1")["resource_type"], "server");

    // Back-to-back windows are free.
    let uri = format!(
        "/api/v1/availability?from={}&to={}&resource=tofino-busy",
        START + 2 * HOUR,
        START + 3 * HOUR
    );
    let (_, body) = bearer_request(&app, "GET", &uri, &secret, None).await;
    assert_eq!(body["resources"].as_array().unwrap().len(), 1);
    assert_eq!(body["resources"][0]["free"], true);

    for uri in [
        format!("/api/v1/availability?from={START}&to={START}"),
        format!(
            "/api/v1/availability?from={START}&to={}",
            START + 400 * 24 * HOUR
        ),
    ] {
        let (status, _) = bearer_request(&app, "GET", &uri, &secret, None).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
    }
    for name in ["nope", "tofino-off", "not-bookable"] {
        let uri = format!(
            "/api/v1/availability?from={START}&to={}&resource={name}",
            START + HOUR
        );
        let (status, body) = bearer_request(&app, "GET", &uri, &secret, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{name}");
        assert!(body["error"].as_str().unwrap().contains(name));
    }
}

#[tokio::test]
async fn bookings_can_target_resources_by_name() {
    let (_state, app) = test_app().await;
    let admin = login(&app, "admin", true).await;
    let alice = login(&app, "alice", false).await;
    create_resource(&app, &admin, "server", "compute-1").await;
    create_resource(&app, &admin, "tofino", "twin").await;
    let twin_server = create_resource(&app, &admin, "server", "twin").await;
    let slot = |offset: i64| json!({"start_ts": START + offset * HOUR, "end_ts": START + (offset + 1) * HOUR});

    let mut body = slot(0);
    body["resource"] = json!("compute-1");
    let (status, booking) = request(
        &app,
        "POST",
        "/api/v1/bookings",
        Some(&alice),
        Some(body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(booking["resource_type"], "server");
    let (status, _) = request(&app, "POST", "/api/v1/bookings", Some(&alice), Some(body)).await;
    assert_eq!(status, StatusCode::CONFLICT);

    let mut body = slot(1);
    body["resource"] = json!("twin");
    let (status, error) = request(&app, "POST", "/api/v1/bookings", Some(&alice), Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(error["error"].as_str().unwrap().contains("server_id"));

    let mut body = slot(1);
    body["resource"] = json!("missing");
    let (status, _) = request(&app, "POST", "/api/v1/bookings", Some(&alice), Some(body)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let mut body = slot(1);
    body["resource"] = json!("twin");
    body["server_id"] = json!(twin_server);
    let (status, _) = request(&app, "POST", "/api/v1/bookings", Some(&alice), Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let mut body = slot(1);
    body["server_id"] = json!(twin_server);
    let (status, _) = request(&app, "POST", "/api/v1/bookings", Some(&alice), Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);

    let (_, listed) = request(
        &app,
        "GET",
        "/api/v1/bookings?resource=compute-1",
        Some(&alice),
        None,
    )
    .await;
    assert_eq!(listed["bookings"].as_array().unwrap().len(), 1);
    assert_eq!(listed["bookings"][0]["resource_name"], "compute-1");
}
