//! The client IP of a BFF request (BR13, BR16). Each route group has its own BFF secret, so the
//! secret of one group never makes `x-client-ip` trusted on the other group (S04).

use std::{
    convert::Infallible,
    marker::PhantomData,
    net::{IpAddr, SocketAddr},
    sync::Arc,
};

use axum::{
    extract::{ConnectInfo, FromRef, FromRequestParts},
    http::{HeaderMap, request::Parts},
};
use secrecy::{ExposeSecret, SecretString};
use subtle::ConstantTimeEq;

/// Header with the service secret of the BFF.
const BFF_SECRET_HEADER: &str = "x-bff-secret";
/// Header with the client IP that the BFF computed.
const CLIENT_IP_HEADER: &str = "x-client-ip";

/// A route group. It names the BFF secret that the group trusts, from the config of its app.
pub trait BffGroup {
    type Config;
    fn secret(config: &Self::Config) -> &SecretString;
}

/// The client IP for the per-IP buckets: the `x-client-ip` header counts only when the same
/// request carries the secret of the group `G`, compared in constant time. Otherwise the socket
/// address counts (`None` without connect info, as in router tests), so a client cannot pick its
/// own bucket.
pub struct ClientIp<G> {
    pub ip: Option<IpAddr>,
    group: PhantomData<G>,
}

fn resolve(headers: &HeaderMap, peer: Option<IpAddr>, secret: &SecretString) -> Option<IpAddr> {
    let trusted = headers
        .get(BFF_SECRET_HEADER)
        .is_some_and(|sent| bool::from(sent.as_bytes().ct_eq(secret.expose_secret().as_bytes())));
    let from_header = trusted
        .then(|| headers.get(CLIENT_IP_HEADER))
        .flatten()
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<IpAddr>().ok());
    from_header.or(peer)
}

impl<S, G> FromRequestParts<S> for ClientIp<G>
where
    G: BffGroup,
    Arc<G::Config>: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let config = Arc::<G::Config>::from_ref(state);
        let peer = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|info| info.0.ip());
        Ok(Self {
            ip: resolve(&parts.headers, peer, G::secret(&config)),
            group: PhantomData,
        })
    }
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderValue, Request};

    use super::{
        Arc, BFF_SECRET_HEADER, BffGroup, CLIENT_IP_HEADER, ClientIp, ConnectInfo, ExposeSecret,
        FromRequestParts, HeaderMap, IpAddr, SecretString, SocketAddr, resolve,
    };

    struct Config {
        admin: SecretString,
        portal: SecretString,
    }

    fn config() -> Config {
        Config {
            admin: SecretString::from("test-only-admin-bff-secret".to_owned()),
            portal: SecretString::from("test-only-portal-bff-secret".to_owned()),
        }
    }

    struct Admin;
    struct Portal;

    impl BffGroup for Admin {
        type Config = Config;

        fn secret(config: &Config) -> &SecretString {
            &config.admin
        }
    }

    impl BffGroup for Portal {
        type Config = Config;

        fn secret(config: &Config) -> &SecretString {
            &config.portal
        }
    }

    const PEER: [u8; 4] = [10, 0, 0, 9];

    async fn extract<G: BffGroup<Config = Config>>(
        secret: Option<&str>,
        ip: &str,
    ) -> Option<IpAddr> {
        let state = Arc::new(config());
        let (mut parts, ()) = Request::builder().body(()).unwrap().into_parts();
        if let Some(secret) = secret {
            parts
                .headers
                .insert(BFF_SECRET_HEADER, HeaderValue::from_str(secret).unwrap());
        }
        parts
            .headers
            .insert(CLIENT_IP_HEADER, HeaderValue::from_str(ip).unwrap());
        parts
            .extensions
            .insert(ConnectInfo(SocketAddr::from((PEER, 4000))));
        ClientIp::<G>::from_request_parts(&mut parts, &state)
            .await
            .unwrap()
            .ip
    }

    fn secret_of<G: BffGroup<Config = Config>>() -> String {
        G::secret(&config()).expose_secret().to_owned()
    }

    #[tokio::test]
    async fn the_admin_secret_trusts_the_header_on_the_admin_group() {
        let ip = extract::<Admin>(Some(&secret_of::<Admin>()), "203.0.113.7").await;

        assert_eq!(ip, Some(IpAddr::from([203, 0, 113, 7])));
    }

    #[tokio::test]
    async fn the_portal_secret_trusts_the_header_on_the_portal_group() {
        let ip = extract::<Portal>(Some(&secret_of::<Portal>()), "203.0.113.7").await;

        assert_eq!(ip, Some(IpAddr::from([203, 0, 113, 7])));
    }

    #[tokio::test]
    async fn the_secret_of_the_other_group_falls_back_to_the_peer() {
        let on_portal = extract::<Portal>(Some(&secret_of::<Admin>()), "203.0.113.7").await;
        let on_admin = extract::<Admin>(Some(&secret_of::<Portal>()), "203.0.113.7").await;

        assert_eq!(on_portal, Some(IpAddr::from(PEER)));
        assert_eq!(on_admin, Some(IpAddr::from(PEER)));
    }

    #[tokio::test]
    async fn a_missing_or_wrong_secret_falls_back_to_the_peer() {
        let wrong = extract::<Portal>(Some("wrong"), "203.0.113.7").await;
        let missing = extract::<Portal>(None, "203.0.113.7").await;

        assert_eq!(wrong, Some(IpAddr::from(PEER)));
        assert_eq!(missing, Some(IpAddr::from(PEER)));
    }

    #[tokio::test]
    async fn an_unparsable_header_falls_back_to_the_peer() {
        let ip = extract::<Portal>(Some(&secret_of::<Portal>()), "not-an-ip").await;

        assert_eq!(ip, Some(IpAddr::from(PEER)));
    }

    #[test]
    fn no_peer_and_no_trusted_header_gives_none() {
        let secret = config().portal;

        assert_eq!(resolve(&HeaderMap::new(), None, &secret), None);
    }
}
