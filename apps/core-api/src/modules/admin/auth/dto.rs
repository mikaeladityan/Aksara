use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use super::{
    model::{SessionContext, SessionRow},
    service::{SessionListItem, permissions_of},
};
use crate::permission::{Permission, Reference, open_references};
use platform::redact::redacted_debug;

// The DTOs that carry a password or a token print `Name { *** }` (S03, ADR 0010 → Decision 4).
redacted_debug!(
    LoginRequest,
    LoginResponse,
    ChangePasswordRequest,
    VerifyMfaRequest,
    MfaLoginResponse,
    MfaEnrollmentResponse,
    MfaCodeRequest,
    RecoveryCodesResponse
);

/// Body of `POST /admin/auth/login`. The policy for a new password (BR1) does not apply here:
/// the length range only bounds the hash cost.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LoginRequest {
    #[validate(length(min = 3, max = 254))]
    pub email: String,
    #[validate(length(min = 1, max = 128))]
    pub password: String,
}

/// Answer to a right password. Only the BFF reads it; the browser never sees a token (FD02).
#[derive(Serialize, ToSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum LoginResponse {
    /// A session exists. The `Account` has no MFA yet, so the session opens only the enrollment.
    Authenticated {
        /// PASETO `v4.local` access token that carries only the session id.
        token: String,
        /// Absolute end of the session. The BFF uses it as the cookie lifetime.
        #[serde(with = "time::serde::rfc3339")]
        expires_at: OffsetDateTime,
    },
    /// No session yet: `POST /admin/auth/mfa` needs this token and a code.
    MfaRequired {
        challenge_token: String,
        #[serde(with = "time::serde::rfc3339")]
        expires_at: OffsetDateTime,
    },
}

/// Body of `POST /admin/auth/mfa`.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct VerifyMfaRequest {
    #[validate(length(min = 1, max = 1024))]
    pub challenge_token: String,
    /// A 6-digit code of the authenticator app, or a recovery code.
    #[validate(length(min = 1, max = 32))]
    pub code: String,
}

/// Answer of the second step: the session.
#[derive(Serialize, ToSchema)]
pub struct MfaLoginResponse {
    /// PASETO `v4.local` access token that carries only the session id.
    pub token: String,
    /// Absolute end of the session. The BFF uses it as the cookie lifetime.
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
}

/// A new TOTP secret, shown once.
#[derive(Serialize, ToSchema)]
pub struct MfaEnrollmentResponse {
    /// Base32, for typing it into the app by hand.
    pub secret: String,
    /// `otpauth://` link for the QR code.
    pub otpauth_uri: String,
}

/// Body of the confirm and of the renewal of recovery codes: a 6-digit code of the app.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MfaCodeRequest {
    #[validate(length(min = 1, max = 32))]
    pub code: String,
}

/// Ten one-time recovery codes, shown once.
#[derive(Serialize, ToSchema)]
pub struct RecoveryCodesResponse {
    pub recovery_codes: Vec<String>,
}

/// Name of a Division or a Position.
#[derive(Debug, Serialize, ToSchema)]
pub struct NamedRef {
    pub id: Uuid,
    pub name: String,
}

/// The Position of the signed-in Account.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminPositionRef {
    pub id: Uuid,
    pub name: String,
    /// 1 is the highest; absent for a system Position.
    pub rank: Option<i32>,
}

/// The Role of an Account. Its name is "<Division> · <Position>".
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminRoleRef {
    pub id: Uuid,
}

/// The signed-in Internal Admin and its permissions.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminMeDto {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub division: NamedRef,
    pub position: AdminPositionRef,
    pub role: AdminRoleRef,
    /// Keys of the Role. A system Role lists every key.
    pub permissions: Vec<Permission>,
    /// The choices of other modules that these keys open (ADR 0017).
    pub references: Vec<Reference>,
    /// True until the Account changes the password an operator set (admin-accounts BR2).
    pub password_reset_required: bool,
    /// False until the Account confirms its authenticator app (BR26).
    pub mfa_enrolled: bool,
    /// True for a system Role, which grants every key. The UI uses it to offer the Super Admin controls (AC7).
    pub all_permissions: bool,
}

/// Body of `POST /admin/me/password`.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangePasswordRequest {
    #[validate(length(min = 1, max = 128))]
    pub current_password: String,
    /// 12 to 128 characters, no composition rule (BR1).
    #[validate(length(min = 12, max = 128))]
    pub new_password: String,
}

/// One active session of the signed-in `Account`.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminSessionDto {
    pub id: Uuid,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub last_seen_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
    /// True for the session that made this request.
    pub current: bool,
}

/// At most 10 sessions (BR7), so the list has no cursor.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminSessionList {
    pub items: Vec<AdminSessionDto>,
}

impl From<&SessionContext> for AdminMeDto {
    fn from(ctx: &SessionContext) -> Self {
        let permissions = permissions_of(ctx.all_permissions, &ctx.permission_keys);
        Self {
            id: ctx.account_id,
            name: ctx.name.clone(),
            email: ctx.email.clone(),
            division: NamedRef {
                id: ctx.division_id,
                name: ctx.division_name.clone(),
            },
            position: AdminPositionRef {
                id: ctx.position_id,
                name: ctx.position_name.clone(),
                rank: ctx.position_rank,
            },
            role: AdminRoleRef { id: ctx.role_id },
            references: open_references(&permissions),
            permissions,
            password_reset_required: ctx.password_reset_required,
            mfa_enrolled: ctx.mfa_enrolled,
            all_permissions: ctx.all_permissions,
        }
    }
}

impl From<SessionListItem> for AdminSessionDto {
    fn from(item: SessionListItem) -> Self {
        let SessionRow {
            id,
            ip,
            user_agent,
            created_at,
            last_seen_at,
            expires_at,
        } = item.row;
        Self {
            id,
            ip,
            user_agent,
            created_at,
            last_seen_at,
            expires_at,
            current: item.current,
        }
    }
}

#[cfg(test)]
mod tests {
    use time::OffsetDateTime;

    use super::{
        ChangePasswordRequest, LoginRequest, LoginResponse, MfaCodeRequest, MfaEnrollmentResponse,
        MfaLoginResponse, RecoveryCodesResponse, VerifyMfaRequest,
    };

    /// ADR 0010 AC6, AB2 (S03): a `{:?}` of a body or an answer that holds a secret prints no value.
    #[test]
    fn debug_hides_passwords_and_tokens() {
        let login = LoginRequest {
            email: "ops@example.com".to_owned(),
            password: "pw-login-secret".to_owned(),
        };
        let answer = LoginResponse::Authenticated {
            token: "v4.local.token-secret".to_owned(),
            expires_at: OffsetDateTime::UNIX_EPOCH,
        };
        let change = ChangePasswordRequest {
            current_password: "pw-current-secret".to_owned(),
            new_password: "pw-new-secret-long".to_owned(),
        };

        let verify = VerifyMfaRequest {
            challenge_token: "mfa-secret-1".to_owned(),
            code: "mfa-secret-2".to_owned(),
        };
        let session = MfaLoginResponse {
            token: "mfa-secret-3".to_owned(),
            expires_at: OffsetDateTime::UNIX_EPOCH,
        };
        let enrollment = MfaEnrollmentResponse {
            secret: "mfa-secret-4".to_owned(),
            otpauth_uri: "mfa-secret-5".to_owned(),
        };
        let code = MfaCodeRequest {
            code: "mfa-secret-6".to_owned(),
        };
        let codes = RecoveryCodesResponse {
            recovery_codes: vec!["mfa-secret-7".to_owned()],
        };

        let printed = format!("{login:?} {answer:?} {change:?}");
        let mfa = format!("{verify:?} {session:?} {enrollment:?} {code:?} {codes:?}");

        assert!(!mfa.contains("mfa-secret"), "{mfa}");
        for secret in [
            "pw-login-secret",
            "token-secret",
            "pw-current-secret",
            "pw-new-secret-long",
        ] {
            assert!(!printed.contains(secret), "{printed}");
        }
        assert_eq!(
            printed,
            "LoginRequest { *** } LoginResponse { *** } ChangePasswordRequest { *** }"
        );
    }
}
