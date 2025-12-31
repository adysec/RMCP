#[derive(Debug, Default)]
pub struct UserAgentComposer {
    pub app_version: String,
    parts: Vec<String>,
}

impl UserAgentComposer {
    pub fn new(app_version: impl Into<String>) -> Self {
        Self { app_version: app_version.into(), parts: vec![] }
    }

    pub fn append_mcp_client_info(&mut self, client_version: impl Into<String>) {
        self.parts.push(format!("mcp-client/{}", client_version.into()));
    }

    pub fn user_agent(&self) -> String {
        let mut ua = format!("rmcp/{}", self.app_version);
        if !self.parts.is_empty() {
            ua.push(' ');
            ua.push_str(&self.parts.join(" "));
        }
        ua
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_agent() {
        let mut u = UserAgentComposer::new("0.1.0");
        assert_eq!(u.user_agent(), "rmcp/0.1.0");
        u.append_mcp_client_info("client-1");
        assert_eq!(u.user_agent(), "rmcp/0.1.0 mcp-client/client-1");
    }
}
