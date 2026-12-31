//! The rules of a Lembaga. Each read and write of Tenant data runs in `begin_tenant`; the own lists run
//! in `begin_account` (ADR 0019, ADR 0022).

mod closing;
mod invitations;
mod members;
mod own_invitations;
mod retention;

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    dto::{
        ActiveTenantDto, CreateTenantRequest, MyTenantDto, MyTenantList, TenantDto, TenantKind,
        TenantStatus, UpdateTenantRequest,
    },
    error::TenantError,
    model::{NewTenant, OwnTenantRow, TenantRow},
    regions, repository,
    roles::{PortalRole, permissions_of, roles_of},
};
use crate::{
    modules::portal::auth::{PortalAuthService, PortalSession},
    permission::{Actor, Permission},
};
use platform::{
    audit::{self, AuditEntry},
    db,
    idempotency::{self, Claim, Scope},
};

/// Lembaga of one answer (S22).
const MAX_OWN: i64 = 100;
/// Seats of an account as Pemilik (BR2).
const OWNER_SLOTS: std::ops::RangeInclusive<i16> = 1..=3;
/// A seat can be taken between the read and the insert; try again this often.
const SEAT_TRIES: u8 = 3;
const SEAT_KEY: &str = "portal_members_seat_uq";
const CREATE: &str = "portal_tenants.create";

/// The caller as a member of the active Lembaga, with the keys of its roles (S01).
#[derive(Debug, Clone)]
pub(super) struct Member {
    pub tenant_id: Uuid,
    pub actor: Actor,
    pub roles: Vec<PortalRole>,
}

impl Member {
    fn new(tenant_id: Uuid, account_id: Uuid, roles: Vec<PortalRole>) -> Self {
        Self {
            tenant_id,
            actor: Actor::new(account_id, permissions_of(&roles), false),
            roles,
        }
    }
}

#[derive(Clone)]
pub(crate) struct PortalTenantsService {
    db: PgPool,
    auth: PortalAuthService,
}

impl PortalTenantsService {
    pub(crate) fn new(db: PgPool, auth: PortalAuthService) -> Self {
        Self { db, auth }
    }

    /// Creates a Lembaga with the caller as its Pemilik and makes it active (BR1, BR2, BR15).
    ///
    /// Errors: `OwnerLimit` with 3 seats taken; `KeyReused` and `KeyInProgress` for the key (S11).
    pub(super) async fn create(
        &self,
        session: &PortalSession,
        key: Uuid,
        input: CreateTenantRequest,
    ) -> Result<TenantDto, TenantError> {
        let account_id = session.account_id();
        let scope = Scope {
            actor_id: account_id,
            key,
        };
        let hash = idempotency::request_hash(CREATE, &input)?;
        for _ in 0..SEAT_TRIES {
            let taken = self.taken_slots(session).await?;
            let slot = OWNER_SLOTS.into_iter().find(|slot| !taken.contains(slot));
            let tenant_id = Uuid::now_v7();
            let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
            match idempotency::claim(&mut tx, &scope, &hash).await? {
                Claim::New => {}
                Claim::Replay { body, .. } => return Ok(serde_json::from_value(body)?),
                Claim::Reused => return Err(TenantError::KeyReused),
                Claim::InProgress => return Err(TenantError::KeyInProgress),
            }
            // Dropping the transaction frees the key for a later try.
            let slot = slot.ok_or(TenantError::OwnerLimit)?;
            let row = repository::insert_tenant(
                &mut *tx,
                &NewTenant {
                    id: tenant_id,
                    name: input.name.trim(),
                    kind: input.kind.code(),
                    city_code: &input.city_code,
                },
            )
            .await?;
            match repository::insert_owner(&mut *tx, tenant_id, account_id, slot).await {
                Err(error) if is_seat_taken(&error) => continue,
                other => other?,
            }
            self.auth
                .set_active_tenant(&mut tx, session, tenant_id)
                .await?;
            let actor = Actor::new(account_id, [], false);
            let entry = AuditEntry::new(&actor, CREATE, tenant_id)
                .for_tenant(tenant_id)
                .with_payload(serde_json::json!({ "roles": [PortalRole::Owner.code()] }));
            audit::record(&mut *tx, entry).await?;
            let dto = tenant_dto(row, vec![PortalRole::Owner]);
            idempotency::complete(&mut tx, &scope, 201, &serde_json::to_value(&dto)?).await?;
            tx.commit().await?;
            return Ok(dto);
        }
        Err(TenantError::OwnerLimit)
    }

    async fn taken_slots(&self, session: &PortalSession) -> Result<Vec<i16>, TenantError> {
        let account_id = session.account_id();
        let mut tx = db::begin_account(&self.db, account_id, session.email()).await?;
        let taken = repository::taken_owner_slots(&mut *tx, account_id).await?;
        tx.commit().await?;
        Ok(taken)
    }

    /// The Lembaga of the caller, and the active one with the own keys.
    pub(super) async fn list_own(
        &self,
        session: &PortalSession,
    ) -> Result<MyTenantList, TenantError> {
        let account_id = session.account_id();
        let active_id = session.active_tenant_id();
        let mut tx = db::begin_account(&self.db, account_id, session.email()).await?;
        let mut rows = repository::list_own(&mut *tx, account_id, active_id, MAX_OWN).await?;
        tx.commit().await?;

        let active = rows
            .iter()
            .find(|row| Some(row.id) == active_id && row.delete_after.is_none())
            .map(|row| {
                let roles = roles_of(&row.roles);
                ActiveTenantDto {
                    id: row.id,
                    permissions: permissions_of(&roles),
                    roles,
                }
            });
        rows.sort_by_cached_key(|row| (row.name.to_lowercase(), row.id));
        Ok(MyTenantList {
            items: rows.into_iter().map(my_tenant_dto).collect(),
            active,
        })
    }

    /// Makes a Lembaga of the caller the active one.
    ///
    /// Errors: `NotAMember` for a Lembaga without an own membership, or a closed one.
    pub(super) async fn switch(
        &self,
        session: &PortalSession,
        tenant_id: Uuid,
    ) -> Result<(), TenantError> {
        let account_id = session.account_id();
        // No lock: a removal or a close that wins later turns the next request into `not_a_member`.
        let mut read = db::begin_account(&self.db, account_id, session.email()).await?;
        let found = repository::find_roles(&mut *read, tenant_id, account_id).await?;
        read.commit().await?;
        found.ok_or(TenantError::NotAMember)?;

        let mut tx = self.db.begin().await?;
        match self
            .auth
            .set_active_tenant(&mut tx, session, tenant_id)
            .await
        {
            // The deletion job removed the Lembaga meanwhile.
            Err(error) if db::is_foreign_key_violation(&error) => {
                return Err(TenantError::NotAMember);
            }
            other => other?,
        }
        let actor = Actor::new(account_id, [], false);
        let entry =
            AuditEntry::new(&actor, "portal_tenants.switch", tenant_id).for_tenant(tenant_id);
        audit::record(&mut *tx, entry).await?;
        tx.commit().await?;
        Ok(())
    }

    /// The membership of a tenant route. Errors: `NotAMember`.
    pub(super) async fn member(
        &self,
        tenant_id: Uuid,
        account_id: Uuid,
    ) -> Result<Member, TenantError> {
        let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
        let roles = repository::find_roles(&mut *tx, tenant_id, account_id).await?;
        tx.commit().await?;
        let roles = roles.ok_or(TenantError::NotAMember)?;
        Ok(Member::new(tenant_id, account_id, roles_of(&roles)))
    }

    /// The profile and the own roles. Errors: `NotAMember` when it closed meanwhile.
    pub(super) async fn profile(&self, member: &Member) -> Result<TenantDto, TenantError> {
        let mut tx = db::begin_tenant(&self.db, member.tenant_id).await?;
        let row = repository::find_tenant(&mut *tx, member.tenant_id).await?;
        tx.commit().await?;
        let row = row.ok_or(TenantError::NotAMember)?;
        Ok(tenant_dto(row, member.roles.clone()))
    }

    /// Edits name, kind, and city (BR19).
    ///
    /// Errors: `NotAMember` and `Forbidden` when the right was lost while waiting; `UnknownCity` for a
    /// new code outside the list; `StaleVersion` for an old `version` (BR24).
    pub(super) async fn update(
        &self,
        member: &Member,
        input: UpdateTenantRequest,
    ) -> Result<TenantDto, TenantError> {
        let tenant_id = member.tenant_id;
        let account_id = member.actor.user_id();
        let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
        let fresh = lock_for_write(&mut tx, tenant_id, account_id).await?;
        require(&fresh, Permission::TenantsWrite)?;
        let before = repository::find_tenant(&mut *tx, tenant_id)
            .await?
            .ok_or(TenantError::NotAMember)?;
        if input.city_code != before.city_code && regions::name_of(&input.city_code).is_none() {
            return Err(TenantError::UnknownCity);
        }
        let new = NewTenant {
            id: tenant_id,
            name: input.name.trim(),
            kind: input.kind.code(),
            city_code: &input.city_code,
        };
        let row = repository::update_tenant(&mut *tx, &new, input.version)
            .await?
            .ok_or(TenantError::StaleVersion)?;
        // No name in the audit row (BR23).
        let payload = serde_json::json!({
            "name_changed": before.name != row.name,
            "before": { "kind": before.kind, "city_code": before.city_code },
            "after": { "kind": row.kind, "city_code": row.city_code },
        });
        let entry = AuditEntry::new(&fresh.actor, "portal_tenants.update", tenant_id)
            .for_tenant(tenant_id)
            .with_payload(payload);
        audit::record(&mut *tx, entry).await?;
        tx.commit().await?;
        Ok(tenant_dto(row, fresh.roles))
    }
}

/// The start of every write (N3): lock the Lembaga, then read its state and the own membership again. A
/// check before the lock is not enough (AB10, AB15).
async fn lock_for_write(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    account_id: Uuid,
) -> Result<Member, TenantError> {
    if !repository::lock_open_tenant(conn, tenant_id).await? {
        return Err(TenantError::NotAMember);
    }
    let roles = repository::find_roles(&mut *conn, tenant_id, account_id)
        .await?
        .ok_or(TenantError::NotAMember)?;
    Ok(Member::new(tenant_id, account_id, roles_of(&roles)))
}

fn require(member: &Member, permission: Permission) -> Result<(), TenantError> {
    if member.actor.has(permission) {
        Ok(())
    } else {
        Err(TenantError::Forbidden)
    }
}

fn is_seat_taken(error: &sqlx::Error) -> bool {
    db::is_unique_violation(error)
        && error
            .as_database_error()
            .and_then(sqlx::error::DatabaseError::constraint)
            == Some(SEAT_KEY)
}

fn city_name(code: &str) -> String {
    // A code that a later decree removed stays valid for its Lembaga; it shows as itself.
    regions::name_of(code).unwrap_or(code).to_owned()
}

fn tenant_dto(row: TenantRow, roles: Vec<PortalRole>) -> TenantDto {
    TenantDto {
        id: row.id,
        city: city_name(&row.city_code),
        kind: TenantKind::from_code(&row.kind),
        name: row.name,
        city_code: row.city_code,
        created_at: row.created_at,
        version: row.version,
        status: TenantStatus::Open,
        roles,
    }
}

fn my_tenant_dto(row: OwnTenantRow) -> MyTenantDto {
    MyTenantDto {
        id: row.id,
        city: city_name(&row.city_code),
        kind: TenantKind::from_code(&row.kind),
        roles: roles_of(&row.roles),
        status: if row.delete_after.is_some() {
            TenantStatus::Closed
        } else {
            TenantStatus::Open
        },
        name: row.name,
        city_code: row.city_code,
        delete_after: row.delete_after,
    }
}
