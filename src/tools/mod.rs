//! Tools module skeleton - contains tool registration and configuration

pub mod core;
pub mod repositories;
pub mod pipelines;
pub mod work_items;

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Tool {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Default, Clone)]
pub struct ToolsRegistry {
    tools: HashMap<String, Tool>,
}

impl ToolsRegistry {
    pub fn new() -> Self {
        Self { tools: HashMap::new() }
    }

    pub fn register(&mut self, name: impl Into<String>, description: Option<impl Into<String>>) {
        let name = name.into();
        let description = description.map(|d| d.into());
        self.tools.insert(name.clone(), Tool { name, description });
    }

    pub fn list(&self) -> Vec<String> {
        let mut keys: Vec<_> = self.tools.keys().cloned().collect();
        keys.sort();
        keys
    }
}

pub fn register_repo_tools(registry: &mut ToolsRegistry) {
    registry.register("list_projects", Some("List projects in an organization"));
    registry.register("get_project", Some("Get a project by id"));
}

pub fn register_pipeline_tools(registry: &mut ToolsRegistry) {
    registry.register("list_builds", Some("List builds in an organization"));
    registry.register("list_definitions", Some("List pipeline definitions"));
    registry.register("queue_build", Some("Queue a build by definition id"));
    registry.register("get_build", Some("Get build by id"));
}

pub fn register_work_items_tools(registry: &mut ToolsRegistry) {
    registry.register("list_work_items", Some("List work items"));
    registry.register("get_work_item", Some("Get a work item by id"));
    registry.register("query_wiql", Some("Run a WIQL query and return matching ids"));
    registry.register("query_wiql_fetch", Some("Run a WIQL query and fetch matching work items"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_and_list() {
        let mut r = ToolsRegistry::new();
        r.register("foo", Some("foo tool"));
        r.register("bar", None::<&str>);
        let list = r.list();
        assert_eq!(list, vec!["bar".to_string(), "foo".to_string()]);
    }
}
