//! Writes `apps/core-api/openapi.json`. Needs no database and no running server.

use anyhow::Context;

#[expect(
    clippy::disallowed_methods,
    reason = "a command without an async runtime"
)]
fn main() -> anyhow::Result<()> {
    let (_, openapi) = core_api::router();
    let json = openapi.to_pretty_json().context("serialize OpenAPI")?;
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/openapi.json");
    std::fs::write(path, json + "\n").with_context(|| format!("write {path}"))?;
    Ok(())
}
