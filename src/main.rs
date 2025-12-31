use clap::{Parser, Subcommand};
use rmcp::validation::validate_name;
use rmcp::config::RmcpConfig;
use rmcp::auth::Authenticator;

#[derive(Parser)]
#[command(name = "rmcp")]
#[command(about = "rmcp - Rust MCP inspired by azure-devops-mcp", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum RepoCommand {
    /// List projects in an organization
    List {
        /// Organization name
        org: String,
        /// Optional custom base url (for testing or other deployments)
        #[arg(long)]
        base_url: Option<String>,
    },

    /// Get project by id
    Get {
        /// Organization name
        org: String,
        /// Project id
        id: String,
        /// Optional custom base url
        #[arg(long)]
        base_url: Option<String>,
    },
}

#[derive(Subcommand)]
enum Commands {
    /// Validate a tool or parameter name against policy
    ValidateName { name: String },

    /// Start the MCP server (stub)
    Serve {
        /// Organization name (like Azure DevOps org)
        organization: String,
        /// Domain(s) to enable (repeatable)
        #[arg(short, long)]
        domains: Option<Vec<String>>,
        /// Authentication type: interactive|azcli|env|envvar
        #[arg(short, long)]
        authentication: Option<String>,
        /// Tenant id (optional)
        #[arg(short, long)]
        tenant: Option<String>,
        /// Optional path to config file (JSON)
        #[arg(long)]
        config: Option<String>,
    },

    /// Repositories related commands
    Repositories {
        #[command(subcommand)]
        command: RepoCommand,
    },

    /// Authentication helpers
    Auth {
        /// Method to use: envvar|azcli
        method: String,
        /// For envvar method, the environment variable name (default ADO_MCP_AUTH_TOKEN)
        #[arg(long)]
        var: Option<String>,
    },

    /// List available tools
    ListTools {},

    /// Pipelines related commands
    Pipelines {
        #[command(subcommand)]
        command: PipelineCommand,
    },

    /// Work-items related commands
    WorkItems {
        #[command(subcommand)]
        command: WorkItemsCommand,
    },
}

#[derive(Subcommand)]
enum WorkItemsCommand {
    /// List work items
    List {
        /// Organization name
        org: String,
        /// Optional custom base url
        #[arg(long)]
        base_url: Option<String>,
    },

    /// Get work item by id
    Get {
        /// Organization name
        org: String,
        /// Work item id
        id: u64,
        /// Optional custom base url
        #[arg(long)]
        base_url: Option<String>,
    },

    /// WIQL query
    Wiql {
        /// Organization name
        org: String,
        /// WIQL query string (wrap in quotes)
        query: String,
        /// Optional custom base url
        #[arg(long)]
        base_url: Option<String>,
        /// Fetch full work items after query
        #[arg(long)]
        fetch: bool,
    },
}
#[derive(Subcommand)]
enum PipelineCommand {
    /// List builds
    List {
        /// Organization name
        org: String,
        /// Optional custom base url
        #[arg(long)]
        base_url: Option<String>,
    },

    /// List pipeline definitions
    Definitions {
        /// Organization name
        org: String,
        /// Optional custom base url
        #[arg(long)]
        base_url: Option<String>,
    },

    /// Queue a build by definition id
    Queue {
        /// Organization name
        org: String,
        /// Definition id to queue
        definition_id: u64,
        /// Optional custom base url
        #[arg(long)]
        base_url: Option<String>,
    },

    /// Get build details
    Get {
        /// Organization name
        org: String,
        /// Build id
        id: u64,
        /// Optional custom base url
        #[arg(long)]
        base_url: Option<String>,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::ValidateName { name } => {
            let result = validate_name(&name);
            if result.is_valid {
                println!("OK: '{}' is valid", name);
                std::process::exit(0);
            } else {
                eprintln!("ERROR: {}", result.error.unwrap_or_else(|| "invalid".to_string()));
                std::process::exit(1);
            }
        }

        Commands::Serve { organization, domains, authentication, tenant, config } => {
            println!("Starting rmcp server (stub)");
            println!("organization: {}", organization);

            // Load config if provided
            let cfg = if let Some(path) = config {
                match RmcpConfig::load_from_file(path) {
                    Ok(c) => c,
                    Err(e) => {
                        eprintln!("ERROR: failed to load config: {}", e);
                        std::process::exit(1);
                    }
                }
            } else {
                RmcpConfig::default()
            };

            // Merge CLI domains if provided
            let resolved_domains = match domains {
                Some(vec) => vec,
                None => cfg.domains.unwrap_or_else(|| vec!["all".to_string()]),
            };

            println!("domains: {:?}", resolved_domains);
            println!("authentication: {:?}", authentication);
            println!("tenant: {:?}", tenant);

            // Build tools registry and start a minimal stdio-based MCP server
            let mut registry = rmcp::tools::ToolsRegistry::new();
            rmcp::tools::core::register_core_tools(&mut registry);
            rmcp::tools::register_repo_tools(&mut registry);
            rmcp::tools::register_pipeline_tools(&mut registry);
            rmcp::tools::register_work_items_tools(&mut registry);

            eprintln!("Starting stdio MCP server...");
            let stdin = tokio::io::stdin();
            let stdout = tokio::io::stdout();
            rmcp::mcp_stdio::serve_stdio(stdin, stdout, registry).await.expect("stdio serve failed");
            eprintln!("Server shut down");
        }

        Commands::Auth { method, var } => {
            match method.as_str() {
                "envvar" => {
                    let name = var.unwrap_or_else(|| "ADO_MCP_AUTH_TOKEN".to_string());
                    let a = rmcp::auth::EnvVarAuthenticator::new(name.clone());
                    match a.get_token().await {
                        Ok(t) => {
                            println!("token: {}", t);
                            std::process::exit(0);
                        }
                        Err(e) => {
                            eprintln!("ERROR: failed to get token from env var '{}': {}", name, e);
                            std::process::exit(1);
                        }
                    }
                }
                "azcli" => {
                    let a = rmcp::auth::AzCliAuthenticator::new("499b84ac-1321-427f-aa17-267ca6975798");
                    match a.get_token_blocking() {
                        Ok(t) => {
                            println!("token: {}", t);
                            std::process::exit(0);
                        }
                        Err(e) => {
                            eprintln!("ERROR: azcli failed: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
                _ => {
                    eprintln!("ERROR: unknown auth method '{}', supported: envvar, azcli", method);
                    std::process::exit(1);
                }
            }
        }

        Commands::ListTools {} => {
            let mut registry = rmcp::tools::ToolsRegistry::new();
            rmcp::tools::core::register_core_tools(&mut registry);
            rmcp::tools::register_repo_tools(&mut registry);
            rmcp::tools::register_pipeline_tools(&mut registry);
            rmcp::tools::register_work_items_tools(&mut registry);
            for t in registry.list() {
                println!("{}", t);
            }
            std::process::exit(0);
        }

        Commands::Repositories { command } => {
            match command {
                RepoCommand::List { org, base_url } => {
                    let base = base_url.unwrap_or_else(|| format!("https://dev.azure.com/{}", org));
                    let a = rmcp::auth::EnvVarAuthenticator::new("ADO_MCP_AUTH_TOKEN");
                    let ua = rmcp::user_agent::UserAgentComposer::new(env!("CARGO_PKG_VERSION"));
                    let client = rmcp::http_client::HttpClient::from_composer(&ua);
                    match rmcp::tools::repositories::list_projects(&base, &a, &client).await {
                        Ok(ps) => {
                            for p in ps { println!("{} - {}", p.id, p.name); }
                            std::process::exit(0);
                        }
                        Err(e) => {
                            eprintln!("ERROR: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
                RepoCommand::Get { org, id, base_url } => {
                    let base = base_url.unwrap_or_else(|| format!("https://dev.azure.com/{}", org));
                    let a = rmcp::auth::EnvVarAuthenticator::new("ADO_MCP_AUTH_TOKEN");
                    let ua = rmcp::user_agent::UserAgentComposer::new(env!("CARGO_PKG_VERSION"));
                    let client = rmcp::http_client::HttpClient::from_composer(&ua);
                    match rmcp::tools::repositories::get_project(&base, &id, &a, &client).await {
                        Ok(p) => {
                            println!("{} - {}", p.id, p.name);
                            std::process::exit(0);
                        }
                        Err(e) => {
                            eprintln!("ERROR: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
            }
        }

        Commands::Pipelines { command } => {
            match command {
                PipelineCommand::List { org, base_url } => {
                    let base = base_url.unwrap_or_else(|| format!("https://dev.azure.com/{}", org));
                    let a = rmcp::auth::EnvVarAuthenticator::new("ADO_MCP_AUTH_TOKEN");
                    let ua = rmcp::user_agent::UserAgentComposer::new(env!("CARGO_PKG_VERSION"));
                    let client = rmcp::http_client::HttpClient::from_composer(&ua);
                    match rmcp::tools::pipelines::list_builds(&base, &a, &client).await {
                        Ok(bs) => {
                            for b in bs { println!("{} - {} - {:?}", b.id, b.build_number, b.status); }
                            std::process::exit(0);
                        }
                        Err(e) => {
                            eprintln!("ERROR: {}", e);
                            std::process::exit(1);
                        }
                    }
                }

                PipelineCommand::Definitions { org, base_url } => {
                    let base = base_url.unwrap_or_else(|| format!("https://dev.azure.com/{}", org));
                    let a = rmcp::auth::EnvVarAuthenticator::new("ADO_MCP_AUTH_TOKEN");
                    let ua = rmcp::user_agent::UserAgentComposer::new(env!("CARGO_PKG_VERSION"));
                    let client = rmcp::http_client::HttpClient::from_composer(&ua);
                    match rmcp::tools::pipelines::list_definitions(&base, &a, &client).await {
                        Ok(ds) => {
                            for d in ds { println!("{} - {}", d.id, d.name); }
                            std::process::exit(0);
                        }
                        Err(e) => {
                            eprintln!("ERROR: {}", e);
                            std::process::exit(1);
                        }
                    }
                }

                PipelineCommand::Queue { org, definition_id, base_url } => {
                    let base = base_url.unwrap_or_else(|| format!("https://dev.azure.com/{}", org));
                    let a = rmcp::auth::EnvVarAuthenticator::new("ADO_MCP_AUTH_TOKEN");
                    let ua = rmcp::user_agent::UserAgentComposer::new(env!("CARGO_PKG_VERSION"));
                    let client = rmcp::http_client::HttpClient::from_composer(&ua);
                    match rmcp::tools::pipelines::queue_build(&base, definition_id, &a, &client).await {
                        Ok(id) => {
                            println!("queued build id: {}", id);
                            std::process::exit(0);
                        }
                        Err(e) => {
                            eprintln!("ERROR: {}", e);
                            std::process::exit(1);
                        }
                    }
                }

                PipelineCommand::Get { org, id, base_url } => {
                    let base = base_url.unwrap_or_else(|| format!("https://dev.azure.com/{}", org));
                    let a = rmcp::auth::EnvVarAuthenticator::new("ADO_MCP_AUTH_TOKEN");
                    let ua = rmcp::user_agent::UserAgentComposer::new(env!("CARGO_PKG_VERSION"));
                    let client = rmcp::http_client::HttpClient::from_composer(&ua);
                    match rmcp::tools::pipelines::get_build(&base, id, &a, &client).await {
                        Ok(b) => {
                            println!("{} - {} - {:?}", b.id, b.build_number, b.status);
                            std::process::exit(0);
                        }
                        Err(e) => {
                            eprintln!("ERROR: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
            }
        }

        Commands::WorkItems { command } => {
            match command {
                WorkItemsCommand::List { org, base_url } => {
                    let base = base_url.unwrap_or_else(|| format!("https://dev.azure.com/{}", org));
                    let a = rmcp::auth::EnvVarAuthenticator::new("ADO_MCP_AUTH_TOKEN");
                    let ua = rmcp::user_agent::UserAgentComposer::new(env!("CARGO_PKG_VERSION"));
                    let client = rmcp::http_client::HttpClient::from_composer(&ua);
                    match rmcp::tools::work_items::list_work_items(&base, &a, &client).await {
                        Ok(ws) => {
                            for w in ws { println!("{} - {}", w.id, w.fields["System.Title"]); }
                            std::process::exit(0);
                        }
                        Err(e) => {
                            eprintln!("ERROR: {}", e);
                            std::process::exit(1);
                        }
                    }
                }

                WorkItemsCommand::Get { org, id, base_url } => {
                    let base = base_url.unwrap_or_else(|| format!("https://dev.azure.com/{}", org));
                    let a = rmcp::auth::EnvVarAuthenticator::new("ADO_MCP_AUTH_TOKEN");
                    let ua = rmcp::user_agent::UserAgentComposer::new(env!("CARGO_PKG_VERSION"));
                    let client = rmcp::http_client::HttpClient::from_composer(&ua);
                    match rmcp::tools::work_items::get_work_item(&base, id, &a, &client).await {
                        Ok(w) => {
                            println!("{} - {}", w.id, w.fields["System.Title"]);
                            std::process::exit(0);
                        }
                        Err(e) => {
                            eprintln!("ERROR: {}", e);
                            std::process::exit(1);
                        }
                    }
                }

                WorkItemsCommand::Wiql { org, query, base_url, fetch } => {
                    let base = base_url.unwrap_or_else(|| format!("https://dev.azure.com/{}", org));
                    let a = rmcp::auth::EnvVarAuthenticator::new("ADO_MCP_AUTH_TOKEN");
                    let ua = rmcp::user_agent::UserAgentComposer::new(env!("CARGO_PKG_VERSION"));
                    let client = rmcp::http_client::HttpClient::from_composer(&ua);
                    if fetch {
                        match rmcp::tools::work_items::query_wiql_fetch(&base, &query, &a, &client).await {
                            Ok(ws) => {
                                for w in ws { println!("{} - {}", w.id, w.fields["System.Title"]); }
                                std::process::exit(0);
                            }
                            Err(e) => { eprintln!("ERROR: {}", e); std::process::exit(1); }
                        }
                    } else {
                        match rmcp::tools::work_items::query_wiql(&base, &query, &a, &client).await {
                            Ok(ids) => { for id in ids { println!("{}", id); } std::process::exit(0); }
                            Err(e) => { eprintln!("ERROR: {}", e); std::process::exit(1); }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
