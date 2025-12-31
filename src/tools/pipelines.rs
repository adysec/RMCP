use crate::auth::Authenticator;
use crate::http_client::HttpClient;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Build {
    pub id: u64,
    #[serde(rename = "buildNumber")]
    pub build_number: String,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
struct BuildsResponse {
    pub value: Vec<Build>,
}

#[derive(Debug, Deserialize)]
pub struct Definition {
    pub id: u64,
    pub name: String,
}

#[derive(Debug, Deserialize)]
struct DefinitionsResponse {
    pub value: Vec<Definition>,
}

#[derive(Debug, Serialize)]
struct QueueBuildRequest {
    definition: QueueDefinition,
}

#[derive(Debug, Serialize)]
struct QueueDefinition {
    id: u64,
}

#[derive(Debug, Deserialize)]
struct QueueBuildResponse {
    pub id: u64,
}

/// List builds for an organization or project
pub async fn list_builds(base_url: &str, auth: &dyn Authenticator, client: &HttpClient) -> Result<Vec<Build>> {
    let token = auth.get_token().await?;
    let url = format!("{}/_apis/build/builds?api-version=7.2-preview.4", base_url);
    let resp = client.get_json_bearer::<BuildsResponse>(&url, &token, 2).await?;
    Ok(resp.value)
}

/// List definitions
pub async fn list_definitions(base_url: &str, auth: &dyn Authenticator, client: &HttpClient) -> Result<Vec<Definition>> {
    let token = auth.get_token().await?;
    let url = format!("{}/_apis/build/definitions?api-version=7.2-preview.4", base_url);
    let resp = client.get_json_bearer::<DefinitionsResponse>(&url, &token, 2).await?;
    Ok(resp.value)
}

/// Queue a build by definition id
pub async fn queue_build(base_url: &str, definition_id: u64, auth: &dyn Authenticator, client: &HttpClient) -> Result<u64> {
    let token = auth.get_token().await?;
    let url = format!("{}/_apis/build/builds?api-version=7.2-preview.4", base_url);
    let req = QueueBuildRequest { definition: QueueDefinition { id: definition_id } };
    let resp = client.client().post(&url).bearer_auth(token).json(&req).send().await?;
    if resp.status().is_success() {
        let q: QueueBuildResponse = resp.json().await?;
        Ok(q.id)
    } else {
        Err(anyhow::anyhow!("failed to queue build: {}", resp.status()))
    }
}

/// Get a build by id
pub async fn get_build(base_url: &str, id: u64, auth: &dyn Authenticator, client: &HttpClient) -> Result<Build> {
    let token = auth.get_token().await?;
    let url = format!("{}/_apis/build/builds/{}?api-version=7.2-preview.4", base_url, id);
    let resp = client.get_json_bearer::<Build>(&url, &token, 2).await?;
    Ok(resp)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::EnvVarAuthenticator;
    use mockito::mock;

    #[tokio::test]
    async fn test_list_builds() {
        let body = r#"{"value":[{"id":1,"buildNumber":"1","status":"completed"},{"id":2,"buildNumber":"2","status":"inProgress"}]}"#;
        let _m = mock("GET", "/_apis/build/builds")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(body)
            .create();

        let base = &mockito::server_url();
        std::env::set_var("TEST_TOKEN", "tok");
        let a = EnvVarAuthenticator::new("TEST_TOKEN");
        let ua = crate::user_agent::UserAgentComposer::new("0.1.0");
        let client = crate::http_client::HttpClient::from_composer(&ua);
        let builds = list_builds(base, &a, &client).await.expect("list builds");
        assert_eq!(builds.len(), 2);
        assert_eq!(builds[0].build_number, "1");
    }

    #[tokio::test]
    async fn test_list_definitions() {
        let body = r#"{"value":[{"id":10,"name":"def1"},{"id":20,"name":"def2"}]}"#;
        let _m = mock("GET", "/_apis/build/definitions")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(body)
            .create();

        let base = &mockito::server_url();
        std::env::set_var("TEST_TOKEN", "tok");
        let a = EnvVarAuthenticator::new("TEST_TOKEN");
        let ua = crate::user_agent::UserAgentComposer::new("0.1.0");
        let client = crate::http_client::HttpClient::from_composer(&ua);
        let defs = list_definitions(base, &a, &client).await.expect("list defs");
        assert_eq!(defs.len(), 2);
        assert_eq!(defs[0].name, "def1");
    }

    #[tokio::test]
    async fn test_queue_build() {
        let body = r#"{"id":123}"#;
        let _m = mock("POST", "/_apis/build/builds")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(body)
            .create();

        let base = &mockito::server_url();
        std::env::set_var("TEST_TOKEN", "tok");
        let a = EnvVarAuthenticator::new("TEST_TOKEN");
        let ua = crate::user_agent::UserAgentComposer::new("0.1.0");
        let client = crate::http_client::HttpClient::from_composer(&ua);
        let id = queue_build(base, 10, &a, &client).await.expect("queue");
        assert_eq!(id, 123);
    }

    #[tokio::test]
    async fn test_get_build() {
        let body = r#"{"id":55,"buildNumber":"55","status":"completed"}"#;
        let _m = mock("GET", "/_apis/build/builds/55")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(body)
            .create();

        let base = &mockito::server_url();
        std::env::set_var("TEST_TOKEN", "tok");
        let a = EnvVarAuthenticator::new("TEST_TOKEN");
        let ua = crate::user_agent::UserAgentComposer::new("0.1.0");
        let client = crate::http_client::HttpClient::from_composer(&ua);
        let b = get_build(base, 55, &a, &client).await.expect("get");
        assert_eq!(b.id, 55);
        assert_eq!(b.build_number, "55");
    }
}
