//! The mail jobs of this module: queue names and payloads. A payload holds ids only (J04); the
//! worker reloads the data. Each mail has its own `mail_id` (J03). The handlers come with T7.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub(super) const CONFIRMATION_MAIL_QUEUE: &str = "portal_auth.confirmation_mail";
pub(super) const ACCOUNT_EXISTS_MAIL_QUEUE: &str = "portal_auth.account_exists_mail";
pub(super) const RESET_MAIL_QUEUE: &str = "portal_auth.reset_mail";
pub(super) const PASSWORD_CHANGED_MAIL_QUEUE: &str = "portal_auth.password_changed_mail";

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct ConfirmationMailJob {
    pub registration_id: Uuid,
    pub mail_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct AccountExistsMailJob {
    pub account_id: Uuid,
    pub mail_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct ResetMailJob {
    pub reset_id: Uuid,
    pub mail_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct PasswordChangedMailJob {
    pub account_id: Uuid,
    pub mail_id: Uuid,
}
