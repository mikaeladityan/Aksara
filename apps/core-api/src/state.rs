use std::sync::Arc;

use axum::extract::FromRef;
use platform::{
    auth::{SecretSealer, TokenCodec},
    mail::SmtpMailer,
    oidc::CodeExchanger,
    rate_limit::{RateLimitStore, RedisRateLimitStore},
};
use redis::aio::ConnectionManager;
use sqlx::PgPool;

use crate::{
    app::ReadinessCache,
    config::Config,
    modules::{
        admin::{accounts::AdminAccountsService, auth::AdminAuthService},
        portal::{
            auth::{GoogleSignIn, PortalAuthService, PortalMailService},
            tenants::{PortalTenantsService, TenantMailService},
        },
    },
};

#[derive(Clone, FromRef)]
pub struct AppState {
    pub(crate) db: PgPool,
    pub(crate) config: Arc<Config>,
    pub(crate) redis: ConnectionManager,
    pub(crate) tokens: TokenCodec,
    pub(crate) mfa_sealer: SecretSealer,
    pub(crate) admin_auth: AdminAuthService,
    pub(crate) admin_accounts: AdminAccountsService,
    pub(crate) portal_auth: PortalAuthService,
    pub(crate) portal_mail: PortalMailService,
    pub(crate) portal_tenants: PortalTenantsService,
    pub(crate) tenant_mail: TenantMailService,
    pub(crate) readiness: ReadinessCache,
}

impl AppState {
    /// The only place that constructs services. Order follows the module dependency DAG (A03, A06).
    /// `redis` is the queue connection; services that enqueue directly build `JobQueue`s from it.
    pub fn new(db: PgPool, redis: ConnectionManager, config: Config) -> anyhow::Result<Self> {
        let tokens = TokenCodec::new(&config.token_key)?;
        let mfa_sealer = config.mfa_sealer()?;
        let limiter: Arc<dyn RateLimitStore> = Arc::new(RedisRateLimitStore::new(redis.clone()));
        let mailer = Arc::new(SmtpMailer::new(&config.smtp_url, &config.mail_from)?);
        let portal_auth = PortalAuthService::new(
            db.clone(),
            Arc::clone(&limiter),
            tokens.clone(),
            config.min_mail_answer,
            GoogleSignIn::from_config(&config)?,
        );
        let portal_mail =
            PortalMailService::new(db.clone(), tokens.clone(), mailer, &config.portal_origin);
        Ok(Self {
            portal_tenants: PortalTenantsService::new(db.clone(), portal_auth.clone()),
            tenant_mail: TenantMailService::new(db.clone(), portal_mail.clone()),
            portal_mail,
            admin_auth: AdminAuthService::new(
                db.clone(),
                Arc::clone(&limiter),
                tokens.clone(),
                mfa_sealer.clone(),
            ),
            admin_accounts: AdminAccountsService::new(db.clone(), Arc::clone(&limiter)),
            portal_auth,
            db,
            config: Arc::new(config),
            redis,
            tokens,
            mfa_sealer,
            readiness: ReadinessCache::default(),
        })
    }

    /// Replaces the rate limit store of every limited service. For integration tests that need a
    /// store that fails or counters that no other test shares.
    #[must_use]
    pub fn with_login_limiter(mut self, limiter: Arc<dyn RateLimitStore>) -> Self {
        self.admin_auth = AdminAuthService::new(
            self.db.clone(),
            Arc::clone(&limiter),
            self.tokens.clone(),
            self.mfa_sealer.clone(),
        );
        self.admin_accounts = AdminAccountsService::new(self.db.clone(), Arc::clone(&limiter));
        self.portal_auth = self.portal_auth.with_limiter(limiter);
        self.portal_tenants = PortalTenantsService::new(self.db.clone(), self.portal_auth.clone());
        self
    }

    /// Replaces the token endpoint of Google. Integration tests use a fake one.
    #[must_use]
    pub fn with_code_exchanger(mut self, exchanger: Arc<dyn CodeExchanger>) -> Self {
        self.portal_auth = self.portal_auth.with_code_exchanger(exchanger);
        self
    }

    /// Token codec, exposed for integration tests that mint tokens.
    pub fn tokens(&self) -> &TokenCodec {
        &self.tokens
    }
}
