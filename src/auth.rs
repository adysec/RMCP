use async_trait::async_trait;
use anyhow::Result;
use std::process::Command;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

#[async_trait]
pub trait Authenticator: Send + Sync {
    async fn get_token(&self) -> Result<String>;
}

/// Reads token from an environment variable
pub struct EnvVarAuthenticator {
    var_name: String,
}

impl EnvVarAuthenticator {
    pub fn new(var_name: impl Into<String>) -> Self {
        Self { var_name: var_name.into() }
    }
}

#[async_trait]
impl Authenticator for EnvVarAuthenticator {
    async fn get_token(&self) -> Result<String> {
        std::env::var(&self.var_name).map_err(|e| anyhow::anyhow!(e))
    }
}

/// Personal Access Token authenticator (returns a fixed token)
pub struct PatAuthenticator {
    token: String,
}

impl PatAuthenticator {
    pub fn new(token: impl Into<String>) -> Self {
        Self { token: token.into() }
    }
}

#[async_trait]
impl Authenticator for PatAuthenticator {
    async fn get_token(&self) -> Result<String> {
        Ok(self.token.clone())
    }
}

/// Authenticator that executes `az account get-access-token` and parses the result.
/// This is a best-effort placeholder implementation.
pub struct AzCliAuthenticator {
    resource: String,
}

impl AzCliAuthenticator {
    pub fn new(resource: impl Into<String>) -> Self {
        Self { resource: resource.into() }
    }

    pub fn get_token_blocking(&self) -> Result<String> {
        let out = Command::new("az")
            .arg("account")
            .arg("get-access-token")
            .arg("--resource")
            .arg(&self.resource)
            .output()?;
        if !out.status.success() {
            return Err(anyhow::anyhow!("az CLI failed to obtain token"));
        }
        let s = String::from_utf8_lossy(&out.stdout);
        // try to parse JSON: {"accessToken":"...","expiresOn":"...",...}
        let v: serde_json::Value = serde_json::from_str(&s).map_err(|e| anyhow::anyhow!(e))?;
        let token = v.get("accessToken").and_then(|t| t.as_str()).ok_or_else(|| anyhow::anyhow!("accessToken missing in az output"))?;
        Ok(token.to_string())
    }
}

/// Caches token for a configurable TTL to avoid repeated auth calls.
pub struct CachedAuthenticator<T: Authenticator> {
    inner: T,
    cache: Mutex<Option<(String, Instant)>>,
    ttl: Duration,
}

impl<T: Authenticator> CachedAuthenticator<T> {
    pub fn new(inner: T, ttl: Duration) -> Self {
        Self { inner, cache: Mutex::new(None), ttl }
    }
}

#[async_trait]
impl<T: Authenticator + Send + Sync> Authenticator for CachedAuthenticator<T> {
    async fn get_token(&self) -> Result<String> {
        // check cache
        {
            let guard = self.cache.lock().await;
            if let Some((tok, exp)) = &*guard {
                if Instant::now() < *exp {
                    return Ok(tok.clone());
                }
            }
        }

        // fetch new token
        let tok = self.inner.get_token().await?;
        let mut guard = self.cache.lock().await;
        *guard = Some((tok.clone(), Instant::now() + self.ttl));
        Ok(tok)
    }
}

/// Tries multiple authenticators in order until one succeeds.
pub struct ChainedAuthenticator {
    auths: Vec<Box<dyn Authenticator + Send + Sync>>,
}

impl ChainedAuthenticator {
    pub fn new(auths: Vec<Box<dyn Authenticator + Send + Sync>>) -> Self {
        Self { auths }
    }
}

#[async_trait]
impl Authenticator for ChainedAuthenticator {
    async fn get_token(&self) -> Result<String> {
        let mut last_err: Option<anyhow::Error> = None;
        for a in &self.auths {
            match a.get_token().await {
                Ok(t) => return Ok(t),
                Err(e) => last_err = Some(e),
            }
        }
        Err(last_err.unwrap_or_else(|| anyhow::anyhow!("no authenticator succeeded")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_envvar_authenticator() {
        std::env::set_var("TEST_TOKEN", "abc123");
        let a = EnvVarAuthenticator::new("TEST_TOKEN");
        let token = a.get_token().await.expect("token");
        assert_eq!(token, "abc123");
    }

    #[tokio::test]
    async fn test_pat_authenticator() {
        let a = PatAuthenticator::new("pat-xyz");
        let token = a.get_token().await.expect("token");
        assert_eq!(token, "pat-xyz");
    }

    #[tokio::test]
    async fn test_cached_authenticator() {
        // counting authenticator for testing
        struct CntAuth(std::sync::Mutex<u32>);
        #[async_trait]
        impl Authenticator for CntAuth {
            async fn get_token(&self) -> Result<String> {
                let mut g = self.0.lock().unwrap();
                *g += 1;
                Ok(format!("tok-{}", *g))
            }
        }

        let cnt = CntAuth(std::sync::Mutex::new(0));
        let cache = CachedAuthenticator::new(cnt, Duration::from_secs(60));
        let t1 = cache.get_token().await.expect("t1");
        let t2 = cache.get_token().await.expect("t2");
        assert_eq!(t1, t2, "token should be cached and identical");
    }

    #[tokio::test]
    async fn test_chained_authenticator() {
        let fail = Box::new(PatAuthenticator::new("")); // empty token can be considered success, but we want failer
        struct Failing;
        #[async_trait]
        impl Authenticator for Failing {
            async fn get_token(&self) -> Result<String> {
                Err(anyhow::anyhow!("fail"))
            }
        }

        let f = Box::new(Failing);
        let p = Box::new(PatAuthenticator::new("my-token"));
        let chain = ChainedAuthenticator::new(vec![f, p]);
        let t = chain.get_token().await.expect("chained token");
        assert_eq!(t, "my-token");
    }
}
