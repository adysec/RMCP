/// Core tools skeleton

pub const LIST_PROJECTS: &str = "list_projects";
pub const GET_PROJECT: &str = "get_project";

use crate::tools::ToolsRegistry;

pub fn register_core_tools(registry: &mut ToolsRegistry) {
    registry.register(LIST_PROJECTS, Some("List projects"));
    registry.register(GET_PROJECT, Some("Get a project by id"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constant() {
        assert_eq!(LIST_PROJECTS, "list_projects");
    }

    #[test]
    fn test_register_core_tools() {
        let mut r = ToolsRegistry::new();
        register_core_tools(&mut r);
        let list = r.list();
        assert!(list.contains(&LIST_PROJECTS.to_string()));
        assert!(list.contains(&GET_PROJECT.to_string()));
    }
}
