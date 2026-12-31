//! The invitations of a Lembaga, as its Pemilik and Admin Lembaga see them (BR7 to BR10, BR12). Every
//! write starts with the lock of the Lembaga and reads the rights again (N3).

use std::net::IpAddr;

use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    super::{
        dto::{InvitationRequest, TenantInvitationDto, TenantInvitationListQuery},
        error::TenantError,
        jobs::{INVITATION_MAIL_QUEUE, InvitationMailJob},
        model::{InvitationPage, InvitationRow, InvitationSort, NewInvitation},
        repository,
        roles::{PortalRole, roles_of},
    },
    Member, PortalTenantsService, lock_for_write,
    members::require_reach,
    require,
};
use crate::permission::Permission;
use platform::{
    audit::{self, AuditEntry},
    db,
    idempotency::{self, Claim, Scope},
    outbox,
    pagination::{Cursor, CursorPage, Sort, SortDir, limit},
};

/// Invitation mails of one Lembaga in 24 hours (BR8).
const DAILY_SENDS: i64 = 20;
const INVITE: &str = "portal_tenants.invite";
const RESEND: &str = "portal_tenants.resend";
const DEFAULT_SORT: Sort<InvitationSort> = Sort {
    key: InvitationSort::ExpiresAt,
    dir: SortDir::Asc,
};

impl PortalTenantsService {
    /// Errors: `Page` for an unknown sort or a bad cursor.
    pub(in crate::modules::portal::tenants) async fn list_invitations(
        &self,
        member: &Member,
        query: TenantInvitationListQuery,
    ) -> Result<CursorPage<TenantInvitationDto>, TenantError> {
        let sort = Sort::parse(query.sort.as_deref(), DEFAULT_SORT)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(|raw| Cursor::decode(raw, sort))
            .transpose()?;
        let size = limit(query.limit);
        let mut tx = db::begin_list_read(&self.db).await?;
        repository::set_list_tenant(&mut tx, member.tenant_id).await?;
        let part = InvitationPage {
            sort,
            cursor: cursor.as_ref(),
            limit: size,
        };
        let rows = repository::list_invitations(&mut tx, member.tenant_id, part).await?;
        tx.commit().await?;
        let page = CursorPage::from_rows(rows, size, sort, |row| {
            (
                platform::pagination::SortValue::Time(row.expires_at),
                row.id,
            )
        })?;
        Ok(page.map(invitation_dto))
    }

    /// Invites one email.
    ///
    /// Errors: `Limit` per client address; `Forbidden` for a high role without `members:admin` (BR5);
    /// `AlreadyMember`, `AlreadyInvited` (BR9); `InvitationLimit` (BR8); the key errors (S11).
    pub(in crate::modules::portal::tenants) async fn invite(
        &self,
        member: &Member,
        key: Uuid,
        ip: Option<IpAddr>,
        input: InvitationRequest,
    ) -> Result<TenantInvitationDto, TenantError> {
        let scope = Scope {
            actor_id: member.actor.user_id(),
            key,
        };
        self.limit_new_mail_request(&scope, ip).await?;
        let tenant_id = member.tenant_id;
        let email = input.email.trim().to_lowercase();
        let roles: Vec<String> = input
            .roles
            .iter()
            .map(|role| role.code().to_owned())
            .collect();
        let hash = idempotency::request_hash(INVITE, &(tenant_id, &email, &roles))?;

        let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
        match idempotency::claim(&mut tx, &scope, &hash).await? {
            Claim::New => {}
            Claim::Replay { body, .. } => return Ok(serde_json::from_value(body)?),
            Claim::Reused => return Err(TenantError::KeyReused),
            Claim::InProgress => return Err(TenantError::KeyInProgress),
        }
        let fresh = lock_for_write(&mut tx, tenant_id, member.actor.user_id()).await?;
        require(&fresh, Permission::MembersWrite)?;
        require_reach(&fresh, &[], &input.roles)?;
        repository::expire_invitation_of(&mut *tx, tenant_id, &email).await?;
        if repository::has_member_with_email(&mut *tx, tenant_id, &email).await? {
            return Err(TenantError::AlreadyMember);
        }
        if repository::has_open_invitation(&mut *tx, tenant_id, &email).await? {
            return Err(TenantError::AlreadyInvited);
        }
        require_send_left(&mut tx, tenant_id).await?;
        let new = NewInvitation {
            id: Uuid::now_v7(),
            email: &email,
            roles: &roles,
            invited_by: fresh.actor.user_id(),
        };
        let row = repository::insert_invitation(&mut *tx, tenant_id, new).await?;
        self.send_mail(&mut tx, tenant_id, row.id, &email).await?;
        let entry = AuditEntry::new(&fresh.actor, INVITE, row.id)
            .for_tenant(tenant_id)
            .with_payload(serde_json::json!({ "roles": roles }));
        audit::record(&mut *tx, entry).await?;
        let dto = invitation_dto(row);
        idempotency::complete(&mut tx, &scope, 201, &serde_json::to_value(&dto)?).await?;
        tx.commit().await?;
        Ok(dto)
    }

    /// Seven new days and a new mail.
    ///
    /// Errors: `Limit`; `InvitationNotFound`; `Forbidden` (BR5); `InvitationEnded`; `InvitationLimit`;
    /// the key errors.
    pub(in crate::modules::portal::tenants) async fn resend(
        &self,
        member: &Member,
        key: Uuid,
        ip: Option<IpAddr>,
        id: Uuid,
    ) -> Result<(), TenantError> {
        let scope = Scope {
            actor_id: member.actor.user_id(),
            key,
        };
        self.limit_new_mail_request(&scope, ip).await?;
        let tenant_id = member.tenant_id;
        let hash = idempotency::request_hash(RESEND, &(tenant_id, id))?;

        let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
        match idempotency::claim(&mut tx, &scope, &hash).await? {
            Claim::New => {}
            Claim::Replay { .. } => return Ok(()),
            Claim::Reused => return Err(TenantError::KeyReused),
            Claim::InProgress => return Err(TenantError::KeyInProgress),
        }
        let fresh = lock_for_write(&mut tx, tenant_id, member.actor.user_id()).await?;
        require(&fresh, Permission::MembersWrite)?;
        let found = repository::find_invitation(&mut *tx, tenant_id, id)
            .await?
            .ok_or(TenantError::InvitationNotFound)?;
        require_reach(&fresh, &roles_of(&found.roles), &[])?;
        if !found.live {
            return Err(TenantError::InvitationEnded);
        }
        require_send_left(&mut tx, tenant_id).await?;
        if !repository::renew_invitation(&mut *tx, tenant_id, id).await? {
            return Err(TenantError::InvitationEnded);
        }
        self.send_mail(&mut tx, tenant_id, id, &found.email).await?;
        let entry = AuditEntry::new(&fresh.actor, RESEND, id).for_tenant(tenant_id);
        audit::record(&mut *tx, entry).await?;
        idempotency::complete(&mut tx, &scope, 204, &serde_json::json!({})).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Takes an invitation back.
    ///
    /// Errors: `InvitationNotFound`; `Forbidden` (BR5); `InvitationEnded`.
    pub(in crate::modules::portal::tenants) async fn withdraw(
        &self,
        member: &Member,
        id: Uuid,
    ) -> Result<(), TenantError> {
        let tenant_id = member.tenant_id;
        let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
        let fresh = lock_for_write(&mut tx, tenant_id, member.actor.user_id()).await?;
        require(&fresh, Permission::MembersWrite)?;
        let found = repository::find_invitation(&mut *tx, tenant_id, id)
            .await?
            .ok_or(TenantError::InvitationNotFound)?;
        let roles: Vec<PortalRole> = roles_of(&found.roles);
        require_reach(&fresh, &roles, &[])?;
        repository::end_invitation(&mut *tx, tenant_id, id, "withdrawn")
            .await?
            .ok_or(TenantError::InvitationEnded)?;
        let entry =
            AuditEntry::new(&fresh.actor, "portal_tenants.withdraw", id).for_tenant(tenant_id);
        audit::record(&mut *tx, entry).await?;
        tx.commit().await?;
        Ok(())
    }

    /// The limit per client address (S15). A known key sends nothing more, so its replay is not counted
    /// (S11).
    async fn limit_new_mail_request(
        &self,
        scope: &Scope,
        ip: Option<IpAddr>,
    ) -> Result<(), TenantError> {
        if !idempotency::is_known(&self.db, scope).await? {
            self.auth.limit_mail_request(ip).await?;
        }
        Ok(())
    }

    /// Counts the send for BR8 and queues the mail. A full slot of the address changes no answer and
    /// queues nothing (AB13, N6); the send still counts, so the answer tells nothing.
    async fn send_mail(
        &self,
        conn: &mut PgConnection,
        tenant_id: Uuid,
        invitation_id: Uuid,
        email: &str,
    ) -> Result<(), TenantError> {
        repository::insert_send(&mut *conn, tenant_id).await?;
        if self.auth.take_invitation_mail_slot(conn, email).await? {
            let job = InvitationMailJob {
                tenant_id,
                invitation_id,
                mail_id: Uuid::now_v7(),
                tries: 0,
            };
            outbox::enqueue(conn, INVITATION_MAIL_QUEUE, &job).await?;
        }
        Ok(())
    }
}

/// BR8, after the lock of the Lembaga.
async fn require_send_left(conn: &mut PgConnection, tenant_id: Uuid) -> Result<(), TenantError> {
    match repository::send_wait_secs(conn, tenant_id, DAILY_SENDS).await? {
        Some(wait) => Err(TenantError::InvitationLimit {
            retry_after_secs: wait.unsigned_abs(),
        }),
        None => Ok(()),
    }
}

fn invitation_dto(row: InvitationRow) -> TenantInvitationDto {
    TenantInvitationDto {
        id: row.id,
        roles: roles_of(&row.roles),
        email: row.email,
        inviter_name: row.inviter_name,
        expires_at: row.expires_at,
    }
}
