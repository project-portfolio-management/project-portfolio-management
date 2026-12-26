//! The response cache's store: Redis where a deployment names one, shared by every replica, and memory otherwise.
//!
//! Production requires Redis ([`Cache::from_env`]). A value is stored as JSON. Every entry has an expiry, so a failed
//! write only costs a recomputed answer. In Redis every key begins with `ppm:` and the deployment's name (SA-21), so two
//! deployments that are given one Redis by mistake never read each other's answers.
//! [`crate::response_cache`] says what is cached and when it stops being valid.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use axa::{AppContext, Environment, Error, Result};
use redis::AsyncCommands;
use serde::{Serialize, de::DeserializeOwned};

/// Most entries memory holds. Past this, expired entries go, and if that frees nothing, everything goes: the cache only
/// ever saves work, and a deployment with enough load to reach this runs Redis.
const MEMORY_ENTRIES: usize = 4096;

/// Where cached values live.
pub enum Cache {
    /// In this process only.
    Memory(Mutex<HashMap<String, (Instant, String)>>),
    /// In Redis, each key behind the deployment's prefix ([`prefix`]).
    Redis {
        /// The connection, made again when it is lost.
        manager: redis::aio::ConnectionManager,
        /// What every key begins with.
        prefix: String,
    },
}

/// What every key in Redis begins with: `ppm:<deployment>:`, and `ppm::` where the deployment has no name, which only
/// development allows and no name can equal.
#[must_use]
pub fn prefix(deployment: Option<&str>) -> String {
    format!("ppm:{}:", deployment.unwrap_or_default())
}

impl std::fmt::Debug for Cache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Memory(_) => "Cache::Memory",
            Self::Redis { .. } => "Cache::Redis",
        })
    }
}

impl Cache {
    /// An empty cache in memory.
    #[must_use]
    pub fn memory() -> Self {
        Self::Memory(Mutex::new(HashMap::new()))
    }

    /// The cache for this environment. Production, and any name not set up for development, needs
    /// `PROJECT_PORTFOLIO_MANAGEMENT_REDIS_URL` and refuses to boot without it, so replicas cannot silently stop sharing.
    /// In development, tests and `container-dev` it is optional.
    ///
    /// # Errors
    ///
    /// When such an environment has no URL, the URL is malformed, or the deployment's name is missing or malformed
    /// ([`crate::deployment_id::resolve`]). An unreachable Redis is not an error here:
    /// the connection is retried, and `/_health/ready` reports it.
    pub fn from_env(environment: &Environment) -> Result<Self> {
        let name = std::env::var(crate::deployment_id::DEPLOYMENT_ID_ENV).ok();
        let name = crate::deployment_id::resolve(environment, name.as_deref())
            .map_err(|refusal| Error::string(&refusal))?;
        let redis_url = crate::secret_file::read_env_or_file(
            "PROJECT_PORTFOLIO_MANAGEMENT_REDIS_URL",
            "PROJECT_PORTFOLIO_MANAGEMENT_REDIS_URL_FILE",
            |k| std::env::var(k).ok(),
        )
        .map_err(|refusal| Error::string(&refusal))?;
        Self::from_url(environment, redis_url.as_deref(), name.as_deref())
    }

    /// [`Cache::from_env`] with the settings' values given, so a test need not change the process's environment.
    ///
    /// # Errors
    ///
    /// As [`Cache::from_env`].
    pub fn from_url(
        environment: &Environment,
        url: Option<&str>,
        deployment: Option<&str>,
    ) -> Result<Self> {
        let url = url.filter(|u| !u.trim().is_empty());
        match url {
            Some(url) => {
                let client = redis::Client::open(url).map_err(Error::wrap)?;
                // Lazy, so a Redis that is down costs cached answers and a `503` on `/_health/ready`, never a service
                // that hangs at boot.
                let manager = redis::aio::ConnectionManager::new_lazy_with_config(
                    client,
                    redis::aio::ConnectionManagerConfig::new()
                        .set_number_of_retries(1)
                        .set_connection_timeout(Some(Duration::from_secs(1)))
                        .set_response_timeout(Some(Duration::from_secs(1))),
                )
                .map_err(Error::wrap)?;
                Ok(Self::Redis {
                    manager,
                    prefix: prefix(deployment),
                })
            }
            None if crate::app::opts_out_of_guards(environment) => Ok(Self::memory()),
            None => Err(Error::string(
                "PROJECT_PORTFOLIO_MANAGEMENT_REDIS_URL is required in this environment",
            )),
        }
    }

    /// The cache this service booted with. A context built without one gets a shared memory cache.
    #[must_use]
    pub fn of(ctx: &AppContext) -> Arc<Self> {
        static FALLBACK: OnceLock<Arc<Cache>> = OnceLock::new();
        ctx.shared_store
            .get_ref::<Self>()
            .unwrap_or_else(|| FALLBACK.get_or_init(|| Arc::new(Self::memory())).clone())
    }

    /// The value under `key`, if there is a live one.
    ///
    /// # Errors
    ///
    /// When Redis fails or the stored value does not decode.
    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        let text: Option<String> = match self {
            Self::Memory(entries) => {
                let mut entries = entries.lock().unwrap_or_else(PoisonError::into_inner);
                match entries.get(key) {
                    Some((until, _)) if *until <= Instant::now() => {
                        entries.remove(key);
                        None
                    }
                    Some((_, value)) => Some(value.clone()),
                    None => None,
                }
            }
            Self::Redis { manager, prefix } => manager
                .clone()
                .get(format!("{prefix}{key}"))
                .await
                .map_err(Error::wrap)?,
        };
        text.map(|t| serde_json::from_str(&t).map_err(Error::from))
            .transpose()
    }

    /// Stores `value` under `key` for `expiry`.
    ///
    /// # Errors
    ///
    /// When Redis fails or the value does not encode.
    pub async fn insert_with_expiry<T: Serialize + Sync>(
        &self,
        key: &str,
        value: &T,
        expiry: Duration,
    ) -> Result<()> {
        let text = serde_json::to_string(value)?;
        match self {
            Self::Memory(entries) => {
                let mut entries = entries.lock().unwrap_or_else(PoisonError::into_inner);
                let now = Instant::now();
                if entries.len() >= MEMORY_ENTRIES {
                    entries.retain(|_, (until, _)| *until > now);
                }
                if entries.len() >= MEMORY_ENTRIES {
                    entries.clear();
                }
                entries.insert(key.to_string(), (now + expiry, text));
                Ok(())
            }
            Self::Redis { manager, prefix } => manager
                .clone()
                .set_ex(format!("{prefix}{key}"), text, expiry.as_secs().max(1))
                .await
                .map_err(Error::wrap),
        }
    }

    /// Asks the store whether it answers, for `/_health/ready`.
    ///
    /// # Errors
    ///
    /// When Redis does not answer.
    pub async fn ping(&self) -> Result<()> {
        match self {
            Self::Memory(_) => Ok(()),
            Self::Redis { manager, .. } => redis::cmd("PING")
                .query_async::<String>(&mut manager.clone())
                .await
                .map(|_| ())
                .map_err(Error::wrap),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_setting_chooses_redis_and_an_unreachable_one_fails_each_call_cleanly() {
        let production = Environment::Production;
        // No URL: refused in production, a memory cache where the guards are off.
        assert!(Cache::from_url(&production, None, None).is_err());
        assert!(Cache::from_url(&production, Some("  "), None).is_err());
        let test = Cache::from_url(&Environment::Test, None, None).unwrap();
        assert_eq!(format!("{test:?}"), "Cache::Memory");
        // A malformed URL is refused at boot.
        assert!(Cache::from_url(&production, Some("not a url"), None).is_err());

        // A well-formed URL that nothing answers: built lazily, and each call is an error, not a hang or a panic.
        let redis =
            Cache::from_url(&production, Some("redis://127.0.0.1:1/0"), Some("acme")).unwrap();
        assert_eq!(format!("{redis:?}"), "Cache::Redis");
        assert!(redis.get::<String>("k").await.is_err());
        assert!(
            redis
                .insert_with_expiry("k", &"v".to_string(), Duration::from_millis(10))
                .await
                .is_err()
        );
        assert!(redis.ping().await.is_err());
    }

    #[test]
    fn every_deployment_has_a_prefix_of_its_own() {
        assert_eq!(prefix(Some("acme-example")), "ppm:acme-example:");
        // A development service without a name shares no prefix with any name, as a name is never empty.
        assert_eq!(prefix(None), "ppm::");
        assert!(!crate::deployment_id::is_valid(""));
        // No prefix begins another, so no deployment's key can be one of another's.
        assert!(!prefix(Some("acme-example")).starts_with(&prefix(Some("acme"))));
    }

    /// Against a real Redis: `PPM_TEST_REDIS=redis://127.0.0.1:6379/0 cargo test --lib cache:: -- --ignored`.
    #[tokio::test]
    #[ignore = "requires Redis (PPM_TEST_REDIS)"]
    async fn two_deployments_on_one_redis_do_not_read_each_other() {
        let url = std::env::var("PPM_TEST_REDIS").expect("PPM_TEST_REDIS");
        let named =
            |name| Cache::from_url(&Environment::Production, Some(&url), Some(name)).unwrap();
        let (a, b) = (named("acme"), named("acme-example"));
        let key = uuid::Uuid::new_v4().to_string();
        a.insert_with_expiry(&key, &"of a".to_string(), Duration::from_secs(30))
            .await
            .unwrap();
        assert_eq!(
            a.get::<String>(&key).await.unwrap().as_deref(),
            Some("of a")
        );
        assert_eq!(b.get::<String>(&key).await.unwrap(), None);
    }

    #[tokio::test]
    async fn memory_returns_what_was_stored_until_it_expires() {
        let cache = Cache::memory();
        cache
            .insert_with_expiry("a", &"one".to_string(), Duration::from_secs(30))
            .await
            .unwrap();
        cache
            .insert_with_expiry("b", &"two".to_string(), Duration::ZERO)
            .await
            .unwrap();
        assert_eq!(
            cache.get::<String>("a").await.unwrap().as_deref(),
            Some("one")
        );
        assert_eq!(cache.get::<String>("b").await.unwrap(), None);
        assert_eq!(cache.get::<String>("c").await.unwrap(), None);
    }

    #[tokio::test]
    async fn memory_stays_within_its_bound() {
        let cache = Cache::memory();
        for i in 0..=MEMORY_ENTRIES {
            cache
                .insert_with_expiry(&i.to_string(), &i, Duration::from_secs(30))
                .await
                .unwrap();
        }
        let Cache::Memory(entries) = &cache else {
            unreachable!()
        };
        assert!(entries.lock().unwrap().len() <= MEMORY_ENTRIES);
    }

    #[tokio::test]
    async fn production_refuses_to_boot_with_no_redis() {
        if std::env::var_os("PROJECT_PORTFOLIO_MANAGEMENT_REDIS_URL").is_none() {
            assert!(Cache::from_env(&Environment::Production).is_err());
            assert!(Cache::from_env(&Environment::Other("prod-eu".to_string())).is_err());
            assert!(Cache::from_env(&Environment::Test).is_ok());
            assert!(Cache::from_env(&Environment::Other("container-dev".to_string())).is_ok());
        }
    }

    #[tokio::test]
    async fn a_redis_that_is_down_is_not_ready_and_never_hangs() {
        let client = redis::Client::open("redis://127.0.0.1:1/0").unwrap();
        let manager = redis::aio::ConnectionManager::new_lazy_with_config(
            client,
            redis::aio::ConnectionManagerConfig::new()
                .set_number_of_retries(1)
                .set_connection_timeout(Some(Duration::from_millis(100))),
        )
        .unwrap();
        let cache = Cache::Redis {
            manager,
            prefix: prefix(None),
        };
        assert!(cache.ping().await.is_err());
        assert!(cache.get::<String>("a").await.is_err());
    }

    #[tokio::test]
    async fn memory_debug_ping_and_decode_errors_are_explicit() {
        let cache = Cache::memory();
        assert_eq!(format!("{cache:?}"), "Cache::Memory");
        cache.ping().await.unwrap();
        cache
            .insert_with_expiry("number", &"not a number", Duration::from_secs(5))
            .await
            .unwrap();
        assert!(cache.get::<u64>("number").await.is_err());
    }

    #[tokio::test]
    async fn of_falls_back_to_memory_and_bad_url_errors() {
        assert!(Cache::from_url(&Environment::Test, Some("not-a-url"), None).is_err());
        let pool = sqlx::postgres::PgPoolOptions::new()
            .acquire_timeout(Duration::from_millis(50))
            .connect_lazy("postgres://nobody:nothing@127.0.0.1:1/none")
            .unwrap();
        let env = Environment::Test;
        let cfg = axa::config::Config::from_env(&env, &axa::config::Defaults::default()).unwrap();
        let ctx = AppContext::new(env, pool, cfg);
        let fallback = Cache::of(&ctx);
        assert_eq!(format!("{fallback:?}"), "Cache::Memory");
    }
}
