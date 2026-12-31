//! Authentication plumbing: the caller, password hashing, and access tokens. The permission enum
//! and the session rules belong to each app.

mod actor;
mod common;
pub mod password;
mod sealed;
mod token;

pub use actor::Actor;
pub use password::PasswordError;
pub use sealed::{Sealed, SecretSealer, random_bytes};
pub use token::{
    GoogleFlowClaims, GoogleLinkClaims, MfaChallengeClaims, SessionClaims, TokenCodec, TokenError,
};

#[cfg(test)]
mod tests;
