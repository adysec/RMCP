use reqwest::Client;
use crate::user_agent::UserAgentComposer;
use anyhow::Result;
use serde::de::DeserializeOwned;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Clone)]
pub struct HttpClient {
    client: Client,
    pub user_agent: String,
    pub timeout: Duration,
}

impl HttpClient {
    pub fn new(user_agent: &str) -> Self {
        let client = Client::builder()
            .user_agent(user_agent)
            .timeout(Duration::from_secs(30))
            .build()
            .expect("failed to build reqwest client");
        Self { client, user_agent: user_agent.to_string(), timeout: Duration::from_secs(30) }
    }

    pub fn from_composer(composer: &UserAgentComposer) -> Self {
        Self::new(&composer.user_agent())
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Simple GET helper that uses bearer auth and retries on transient failures.
    pub async fn get_json_bearer<T: DeserializeOwned + Send + 'static>(&self, url: &str, token: &str, retries: usize) -> Result<T> {
        let mut last_err: Option<anyhow::Error> = None;
        for attempt in 0..=retries {
            let req = self.client.get(url).bearer_auth(token);
            match req.send().await {
                Ok(resp) => {
                    if resp.status().is_success() {
                        let j = resp.json::<T>().await?;
                        return Ok(j);
                    } else {
                        let status = resp.status();
                        last_err = Some(anyhow::anyhow!("HTTP error: {}", status));
                    }
                }
                Err(e) => {
                    last_err = Some(anyhow::anyhow!(e));
                }
            }

            if attempt < retries {
                // exponential-ish backoff
                let backoff = Duration::from_millis(100 * 2u64.pow(attempt as u32));
                sleep(backoff).await;
            }
        }

        Err(last_err.unwrap_or_else(|| anyhow::anyhow!("unknown error")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::user_agent::UserAgentComposer;
    use mockito::mock;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Foo { pub name: String }

    #[tokio::test]
    async fn test_get_json_bearer_success() {
        let _m = mock("GET", "/test").with_status(200).with_body(r#"{"name":"x"}"#).create();
        let c = UserAgentComposer::new("0.1.0");
        let hc = HttpClient::from_composer(&c);
        let url = format!("{}/test", &mockito::server_url());
        let res: Foo = hc.get_json_bearer(&url, "token", 2).await.expect("get json");
        assert_eq!(res.name, "x");
    }
}
