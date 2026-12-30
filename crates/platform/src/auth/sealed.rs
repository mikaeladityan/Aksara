use pasetors::{
    Local,
    keys::{Generate, SymmetricKey},
    token::UntrustedToken,
    version4::{LocalToken, V4},
};
use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};

use super::token::{TokenError, symmetric_key};

/// Bytes of the SHA-256 that name a key. The key has 256 random bits, so its short hash tells nothing.
const KEY_ID_BYTES: usize = 8;

/// An encrypted secret, and the id of the key that opens it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sealed {
    pub key_id: String,
    pub value: String,
}

#[derive(Clone)]
struct NamedKey {
    id: String,
    key: SymmetricKey<V4>,
}

impl NamedKey {
    fn new(name: &str, hex: &SecretString) -> anyhow::Result<Self> {
        let key = symmetric_key(name, hex)?;
        let digest = Sha256::new()
            .chain_update(b"aksara:key-id:")
            .chain_update(key.as_bytes())
            .finalize();
        let id = digest
            .iter()
            .take(KEY_ID_BYTES)
            .map(|byte| format!("{byte:02x}"))
            .collect();
        Ok(Self { id, key })
    }
}

/// Encrypts small secrets that the database keeps, such as a TOTP secret. PASETO `v4.local` with its
/// own key. The context is authenticated but not stored, so a value that is copied to another row
/// does not open there. Cheap to clone.
///
/// A key change needs two deployments: first the new key with the old one as `previous`, then, when no
/// row names the old key id, the new key alone.
#[derive(Clone)]
pub struct SecretSealer {
    current: NamedKey,
    previous: Option<NamedKey>,
}

impl SecretSealer {
    /// Each key is a variable name with 64 hex characters (32 bytes). An error names the variable, never
    /// the key.
    pub fn new(
        current: (&str, &SecretString),
        previous: Option<(&str, &SecretString)>,
    ) -> anyhow::Result<Self> {
        Ok(Self {
            current: NamedKey::new(current.0, current.1)?,
            previous: previous
                .map(|(name, key)| NamedKey::new(name, key))
                .transpose()?,
        })
    }

    /// True when `key_id` is not the current key, so the caller should seal the secret again.
    pub fn is_outdated(&self, key_id: &str) -> bool {
        self.current.id != key_id
    }

    /// Always uses the current key.
    pub fn seal(&self, context: &str, plain: &SecretString) -> Result<Sealed, TokenError> {
        let value = LocalToken::encrypt(
            &self.current.key,
            plain.expose_secret().as_bytes(),
            None,
            Some(context.as_bytes()),
        )
        .map_err(|e| TokenError::Paseto(format!("seal: {e}")))?;
        Ok(Sealed {
            key_id: self.current.id.clone(),
            value,
        })
    }

    /// Fails for a key that this process does not have, another context, or a changed value.
    pub fn open(&self, context: &str, sealed: &Sealed) -> Result<SecretString, TokenError> {
        let key = [Some(&self.current), self.previous.as_ref()]
            .into_iter()
            .flatten()
            .find(|key| key.id == sealed.key_id)
            .ok_or_else(|| TokenError::UnknownKey(sealed.key_id.clone()))?;
        let untrusted = UntrustedToken::<Local, V4>::try_from(&sealed.value)
            .map_err(|e| TokenError::Paseto(format!("sealed value: {e}")))?;
        let trusted = LocalToken::decrypt(&key.key, &untrusted, None, Some(context.as_bytes()))
            .map_err(|e| TokenError::Paseto(format!("open: {e}")))?;
        Ok(SecretString::from(trusted.payload().to_owned()))
    }
}

/// `N` bytes from the random source of the operating system. `N` is at most 32.
pub fn random_bytes<const N: usize>() -> Result<[u8; N], TokenError> {
    const { assert!(N <= 32) };
    let key = SymmetricKey::<V4>::generate()
        .map_err(|e| TokenError::Paseto(format!("random source: {e}")))?;
    let mut out = [0; N];
    out.iter_mut()
        .zip(key.as_bytes())
        .for_each(|(to, from)| *to = *from);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use secrecy::{ExposeSecret, SecretString};

    use super::{Sealed, SecretSealer, TokenError, random_bytes};

    fn key(byte: &str) -> SecretString {
        SecretString::from(byte.repeat(32))
    }

    fn sealer(byte: &str) -> SecretSealer {
        SecretSealer::new(("MFA_KEY", &key(byte)), None).unwrap()
    }

    fn plain() -> SecretString {
        SecretString::from("JBSWY3DPEHPK3PXP".to_owned())
    }

    #[test]
    fn a_sealed_secret_opens_only_with_its_key_and_context() {
        let sealed = sealer("ab").seal("row:1", &plain()).unwrap();
        let broken = Sealed {
            value: "not sealed".to_owned(),
            ..sealed.clone()
        };

        assert!(!sealed.value.contains("JBSWY3DP"));
        assert_eq!(
            sealer("ab").open("row:1", &sealed).unwrap().expose_secret(),
            "JBSWY3DPEHPK3PXP"
        );
        assert!(sealer("ab").open("row:2", &sealed).is_err());
        assert!(sealer("ab").open("row:1", &broken).is_err());
        // The id of another key does not help: the value itself is authenticated.
        let renamed = Sealed {
            key_id: sealer("cd").seal("row:1", &plain()).unwrap().key_id,
            ..sealed
        };
        assert!(sealer("cd").open("row:1", &renamed).is_err());
    }

    #[test]
    fn a_key_change_keeps_old_secrets_readable_until_the_old_key_is_gone() {
        let old = sealer("ab").seal("row:1", &plain()).unwrap();
        let both = SecretSealer::new(
            ("MFA_KEY", &key("cd")),
            Some(("MFA_KEY_PREVIOUS", &key("ab"))),
        )
        .unwrap();

        assert!(both.is_outdated(&old.key_id));
        let opened = both.open("row:1", &old).unwrap();
        let new = both.seal("row:1", &opened).unwrap();

        assert!(!both.is_outdated(&new.key_id));
        assert_eq!(
            sealer("cd").open("row:1", &new).unwrap().expose_secret(),
            "JBSWY3DPEHPK3PXP"
        );
        let error = sealer("cd").open("row:1", &old).unwrap_err();
        assert!(matches!(&error, TokenError::UnknownKey(id) if *id == old.key_id));
    }

    #[test]
    fn a_key_id_is_16_hex_characters_and_not_a_part_of_the_key() {
        let sealed = sealer("ab").seal("row:1", &plain()).unwrap();

        assert_eq!(sealed.key_id.len(), 16);
        assert!(sealed.key_id.bytes().all(|b| b.is_ascii_hexdigit()));
        assert!(!key("ab").expose_secret().contains(&sealed.key_id));
    }

    #[test]
    fn a_bad_key_error_names_the_variable_and_not_the_value() {
        let bad = SecretString::from("short-key".to_owned());
        let error = SecretSealer::new(("MFA_KEY", &key("ab")), Some(("MFA_KEY_PREVIOUS", &bad)))
            .err()
            .unwrap()
            .to_string();

        assert!(
            error.contains("MFA_KEY_PREVIOUS") && !error.contains("short-key"),
            "{error}"
        );
    }

    #[test]
    fn random_bytes_differ_between_calls() {
        assert_ne!(random_bytes::<20>().unwrap(), random_bytes::<20>().unwrap());
    }
}
