# RBAC — backend

Files: `apps/core-api/src/permission.rs` (registry), then the module that owns the data of the choice.

## Add a key

1. Add the variant to `Permission`, with its key in **both** `#[serde(rename = "...")]` and `key()`.
2. Add it to the list of its identity (`Permission::ADMIN`), and to `prerequisite()`.
3. Add it to `references()`. The match has no wildcard arm, so the compiler asks for an answer.
4. Update the registry tests. They list every key.
5. A key works when a Role holds it. Give it an Indonesian label in the permission editor.
6. Regenerate `openapi.json`.
7. After a key set gets smaller, test each check over stored keys with a key outside the set.

## References in the registry

```rust
/// A choice that a form of another module needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reference {
    Role,
}

impl Permission {
    /// The choices that the task of this key needs. No wildcard arm: a new key must answer.
    pub const fn references(self) -> &'static [Reference] {
        match self {
            Self::AdminAccountsRead | Self::AdminAccountsWrite => &[Reference::Role],
            Self::AdminOrgRead | Self::AdminOrgWrite => &[],
        }
    }
}

impl Reference {
    /// The read key of the module that owns the data. Its holder may use the choice too.
    pub const fn owner(self) -> Permission {
        match self {
            Self::Role => Permission::AdminOrgRead,
        }
    }
}
```

`require_reference(&actor, reference)` lives beside it. It passes when `actor.has(reference.owner())`, or when
one key of the identity that the actor holds lists the reference. Otherwise it is `AppError::Forbidden`. A
read key lists a reference when the list of A has a filter by B.

## Options endpoint

`GET <base of B>/options`, in the module that owns B. One per reference.

```rust
#[utoipa::path(
    get, path = "/roles/options",
    params(OptionQuery),
    extensions(("x-reference" = json!("role"))),
    responses(
        (status = 200, body = OptionList),
        (status = 401, body = ErrorBody), (status = 403, body = ErrorBody), (status = 422, body = ErrorBody),
    ),
    security(("bearer" = [])),
)]
pub(super) async fn role_options(
    actor: Actor,
    State(svc): State<AdminAccountService>,
    ValidatedQuery(query): ValidatedQuery<OptionQuery>,
) -> Result<Json<OptionList>, AppError> {
    require_reference(&actor, Reference::Role)?; // first statement
    Ok(Json(svc.role_options(&actor, query).await?))
}
```

- `OptionQuery`: `q` for the search, or `ids` (at most 20) for the label of a choice in the URL. Not both.
- `OptionDto { id, label, hint }`, `OptionList { items }`, and `OptionQuery` are in `platform::options`. `ids` is one text with commas.
- `q` gives active rows in the scope of the caller, sorted by label, at most 20, no cursor. More rows means:
  type more.
- `ids` has the same filter: active and in scope. An inactive or unknown id is left out of the answer (BR2). The
  label of a stored choice comes from the record itself, through its join.
- The search follows D10. The endpoint has a rate limit: 300 requests per minute and Account (S15).

## Gate an endpoint

- [ ] `actor: Actor` is the first argument, and `actor.require(Permission::X)?` the first statement (S01).
- [ ] `x-permission` holds the same key (H08). A self-service operation holds `"authenticated"`, a public one `"public"`.
- [ ] Sub-routes (`/import`, `/export`, `/{id}/status`) have their own check.
- [ ] The save checks each foreign id: scope first (404), then active (409 `inactive`), in the transaction.
- [ ] An actor grants only keys that it holds (S14).
