use crate::auth::Authenticator;
use crate::http_client::HttpClient;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct WorkItem {
    pub id: u64,
    pub rev: Option<u64>,
    pub fields: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct WorkItemsResponse {
    pub value: Vec<WorkItem>,
}

#[derive(Debug, Deserialize)]
struct WiqlWorkItemRef {
    pub id: u64,
    pub url: String,
}

#[derive(Debug, Deserialize)]
struct WiqlQueryResult {
    pub workItems: Vec<WiqlWorkItemRef>,
}

#[derive(Debug, Deserialize)]
struct WiqlResponse {
    pub queryResult: WiqlQueryResult,
}

#[derive(Debug, Serialize)]
struct WiqlRequest {
    pub query: String,
}

/// List work items (simplified: uses the listing endpoint)
pub async fn list_work_items(base_url: &str, auth: &dyn Authenticator, client: &HttpClient) -> Result<Vec<WorkItem>> {
    let token = auth.get_token().await?;
    let url = format!("{}/_apis/wit/workitems?api-version=7.2-preview.3", base_url);
    let resp = client.get_json_bearer::<WorkItemsResponse>(&url, &token, 2).await?;
    Ok(resp.value)
}

/// Get a work item by id
pub async fn get_work_item(base_url: &str, id: u64, auth: &dyn Authenticator, client: &HttpClient) -> Result<WorkItem> {
    let token = auth.get_token().await?;
    let url = format!("{}/_apis/wit/workitems/{}?api-version=7.2-preview.3", base_url, id);
    let resp = client.get_json_bearer::<WorkItem>(&url, &token, 2).await?;
    Ok(resp)
}

/// Execute a WIQL query and return the matching work item ids
pub async fn query_wiql(base_url: &str, wiql: &str, auth: &dyn Authenticator, client: &HttpClient) -> Result<Vec<u64>> {
    let token = auth.get_token().await?;
    let url = format!("{}/_apis/wit/wiql?api-version=7.2-preview.3", base_url);
    let req = WiqlRequest { query: wiql.to_string() };
    let resp = client.client().post(&url).bearer_auth(&token).json(&req).send().await?;
    if resp.status().is_success() {
        let wiql_resp: WiqlResponse = resp.json().await?;
        Ok(wiql_resp.queryResult.workItems.into_iter().map(|r| r.id).collect())
    } else {
        Err(anyhow::anyhow!("wiql query failed: {}", resp.status()))
    }
}

/// Execute a WIQL query and fetch the matching work items in a batch
pub async fn query_wiql_fetch(base_url: &str, wiql: &str, auth: &dyn Authenticator, client: &HttpClient) -> Result<Vec<WorkItem>> {
    let ids = query_wiql(base_url, wiql, auth, client).await?;
    if ids.is_empty() {
        return Ok(vec![]);
    }
    let token = auth.get_token().await?;
    let ids_param = ids.iter().map(|id| id.to_string()).collect::<Vec<_>>().join(",");
    let url = format!("{}/_apis/wit/workitems?ids={}&api-version=7.2-preview.3", base_url, ids_param);
    let resp = client.get_json_bearer::<WorkItemsResponse>(&url, &token, 2).await?;
    Ok(resp.value)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::EnvVarAuthenticator;
    use mockito::mock;

    #[tokio::test]
    async fn test_list_work_items() {
        let body = r#"{"value":[{"id":101,"rev":1,"fields":{"System.Title":"Bug 1"}},{"id":102,"rev":2,"fields":{"System.Title":"Task 2"}}]}"#;
        let _m = mock("GET", "/_apis/wit/workitems")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(body)
            .create();

        let base = &mockito::server_url();
        std::env::set_var("TEST_TOKEN", "tok");
        let a = EnvVarAuthenticator::new("TEST_TOKEN");
        let ua = crate::user_agent::UserAgentComposer::new("0.1.0");
        let client = crate::http_client::HttpClient::from_composer(&ua);
        let items = list_work_items(base, &a, &client).await.expect("list");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].id, 101);
        assert_eq!(items[0].fields["System.Title"], "Bug 1");
    }

    #[tokio::test]
    async fn test_get_work_item() {
        let body = r#"{"id":201,"rev":3,"fields":{"System.Title":"Fix me"}}"#;
        let _m = mock("GET", "/_apis/wit/workitems/201")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(body)
            .create();

        let base = &mockito::server_url();
        std::env::set_var("TEST_TOKEN", "tok");
        let a = EnvVarAuthenticator::new("TEST_TOKEN");
        let ua = crate::user_agent::UserAgentComposer::new("0.1.0");
        let client = crate::http_client::HttpClient::from_composer(&ua);
        let wi = get_work_item(base, 201, &a, &client).await.expect("get");
        assert_eq!(wi.id, 201);
        assert_eq!(wi.fields["System.Title"], "Fix me");
    }

    #[tokio::test]
    async fn test_query_wiql_returns_ids() {
        let body = r#"{"queryResult":{"workItems":[{"id":11,"url":"u1"},{"id":22,"url":"u2"}]}}"#;
        let _m = mock("POST", "/_apis/wit/wiql")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(body)
            .create();

        let base = &mockito::server_url();
        std::env::set_var("TEST_TOKEN", "tok");
        let a = EnvVarAuthenticator::new("TEST_TOKEN");
        let ua = crate::user_agent::UserAgentComposer::new("0.1.0");
        let client = crate::http_client::HttpClient::from_composer(&ua);
        let ids = query_wiql(base, "select [System.Id] from WorkItems", &a, &client).await.expect("wiql");
        assert_eq!(ids, vec![11,22]);
    }

    #[tokio::test]
    async fn test_query_wiql_fetch() {
        let body = r#"{"queryResult":{"workItems":[{"id":11,"url":"u1"},{"id":22,"url":"u2"}]}}"#;
        let _m1 = mock("POST", "/_apis/wit/wiql")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(body)
            .create();

        let body2 = r#"{"value":[{"id":11,"rev":1,"fields":{"System.Title":"A"}},{"id":22,"rev":1,"fields":{"System.Title":"B"}}]}"#;
        let _m2 = mock("GET", "/_apis/wit/workitems")
            .match_query(mockito::Matcher::Any)
            .with_status(200)
            .with_body(body2)
            .create();

        let base = &mockito::server_url();
        std::env::set_var("TEST_TOKEN", "tok");
        let a = EnvVarAuthenticator::new("TEST_TOKEN");
        let ua = crate::user_agent::UserAgentComposer::new("0.1.0");
        let client = crate::http_client::HttpClient::from_composer(&ua);
        let items = query_wiql_fetch(base, "select [System.Id] from WorkItems", &a, &client).await.expect("wiql fetch");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].fields["System.Title"], "A");
    }
}
