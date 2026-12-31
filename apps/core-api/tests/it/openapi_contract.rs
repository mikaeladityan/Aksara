//! Guards the OpenAPI document: `utoipa` keys schemas and operations by name, so a repeated name
//! silently replaces the first one.

// clippy's allow-unwrap-in-tests covers #[test] fns, not these helpers.
#![expect(
    clippy::expect_used,
    reason = "test helpers: a malformed document must abort the test"
)]

use std::collections::HashSet;

use serde_json::Value;

fn document() -> Value {
    let (_, openapi) = core_api::router();
    serde_json::to_value(openapi).expect("serialize OpenAPI")
}

#[test]
fn operation_ids_are_unique() {
    let doc = document();
    let mut seen = HashSet::new();
    for (path, item) in doc["paths"].as_object().expect("paths") {
        for (method, operation) in item.as_object().expect("path item") {
            if let Some(id) = operation["operationId"].as_str() {
                assert!(
                    seen.insert(id.to_owned()),
                    "duplicate operationId {id} at {method} {path}"
                );
            }
        }
    }
}

/// The routes that need no session. A new public route is a decision: add it here on purpose.
const PUBLIC: &[&str] = &[
    "/admin/auth/login",
    "/admin/auth/mfa",
    "/health",
    "/health/ready",
    "/portal/auth/google/finish",
    "/portal/auth/google/link",
    "/portal/auth/google/start",
    "/portal/auth/login",
    "/portal/auth/password-resets",
    "/portal/auth/password-resets/confirm",
    "/portal/auth/password-resets/open",
    "/portal/auth/registrations",
    "/portal/auth/registrations/confirm",
    "/portal/auth/registrations/open",
];

#[test]
fn every_route_outside_the_public_list_needs_a_bearer_token() {
    let doc = document();
    for (path, item) in doc["paths"].as_object().expect("paths") {
        for (method, operation) in item.as_object().expect("path item") {
            assert_eq!(
                operation["security"].is_null(),
                PUBLIC.contains(&path.as_str()),
                "{method} {path}"
            );
        }
    }
}

/// H08, FS12: the frontend reads the gate of every operation from here, so none may be missing.
#[test]
fn every_operation_documents_one_gate() {
    let doc = document();
    for (path, item) in doc["paths"].as_object().expect("paths") {
        for (method, operation) in item.as_object().expect("path item") {
            let permission = operation["x-permission"].as_str();
            let reference = operation["x-reference"].as_str();
            assert!(
                permission.is_some() != reference.is_some(),
                "{method} {path}: {permission:?} {reference:?}"
            );
            assert_eq!(
                permission == Some("public"),
                PUBLIC.contains(&path.as_str()),
                "{method} {path}"
            );
        }
    }
}
