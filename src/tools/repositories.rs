use crate::auth::Authenticator;
use crate::http_client::HttpClient;
use anyhow::Result;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Deserialize)]
struct ProjectsResponse {
    pub value: Vec<Project>,
}

/// List projects for an organization. `base_url` should be like `https://dev.azure.com/{org}`
pub async fn list_projects(base_url: &str, auth: &dyn Authenticator, client: &HttpClient) -> Result<Vec<Project>> {
    let token = auth.get_token().await?;
    let url = format!("{}/_apis/projects?api-version=7.2-preview.1", base_url);
    let resp = client.get_json_bearer::<ProjectsResponse>(&url, &token, 2).await?;
    Ok(resp.value)
}

/// Get a single project by id
pub async fn get_project(base_url: &str, id: &str, auth: &dyn Authenticator, client: &HttpClient) -> Result<Project> {
    let token = auth.get_token().await?;
    let url = format!("{}/_apis/projects/{}?api-version=7.2-preview.1", base_url, id);
    let resp = client.get_json_bearer::<Project>(&url, &token, 2).await?;
    Ok(resp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::EnvVarAuthenticator;
    use mockito::mock;

    #[tokio::test]
    async fn test_list_projects() {
        let body = r#"{"value":[{"id":"1","name":"proj1"},{"id":"2","name":"proj2"}]}"#;
        let _m = mock("GET", "/_apis/projects")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(body)
            .create();

        let base = &mockito::server_url();
        // use a simple env var auth
        std::env::set_var("TEST_TOKEN", "tok");
        let a = EnvVarAuthenticator::new("TEST_TOKEN");
        let ua = crate::user_agent::UserAgentComposer::new("0.1.0");
        let client = crate::http_client::HttpClient::from_composer(&ua);
        let projects = list_projects(base, &a, &client).await.expect("list");
        assert_eq!(projects.len(), 2);
        assert_eq!(projects[0].name, "proj1");
    }

    #[tokio::test]
    async fn test_get_project() {
        let body = r#"{"id":"1","name":"proj1"}"#;
        let _m = mock("GET", "/_apis/projects/1")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(body)
            .create();

        let base = &mockito::server_url();
        std::env::set_var("TEST_TOKEN", "tok");
        let a = EnvVarAuthenticator::new("TEST_TOKEN");
        let ua = crate::user_agent::UserAgentComposer::new("0.1.0");
        let client = crate::http_client::HttpClient::from_composer(&ua);
        let proj = get_project(base, "1", &a, &client).await.expect("get");
        assert_eq!(proj.id, "1");
        assert_eq!(proj.name, "proj1");
    }
}
