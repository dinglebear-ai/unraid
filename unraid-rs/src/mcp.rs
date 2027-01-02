use std::sync::Arc;

use lab_auth::AuthLayer;

use crate::{
    apps::AppCatalog, config::McpConfig, history::History, observability::Counters,
    servers::UnraidServers,
};

mod action_params;
mod confirmation_details;
mod confirmation_names;
mod elicitation;
mod host_actions;
pub(crate) mod host_filter;
mod output;
mod prompts;
mod rmcp_server;
mod routes;
mod schemas;
mod server_selection;
mod tool_filter;
pub(crate) mod tools;

pub use rmcp_server::{
    UnraidRmcpServer, rmcp_server, streamable_http_config, streamable_http_service,
};
pub use routes::router;
pub use schemas::{all_action_names, data_action_names, host_action_names, write_action_names};
pub(crate) use tool_filter::{action_is_denied, validate_tool_config};

/// Authentication policy attached to [`AppState`].
///
/// Intentionally an enum so constructing an `AppState` requires an explicit
/// choice — there is no `Default` impl.
#[derive(Clone)]
pub enum AuthPolicy {
    /// No authentication. Only legal when bound to a loopback address.
    /// Scope checks are bypassed — the bind itself is the trust boundary.
    LoopbackDev,
    /// Authentication middleware is mounted. Scope checks MUST run.
    /// - `Some(auth_state)`: OAuth mode (Google flow + JWKS issuance)
    /// - `None`: static bearer token only
    Mounted {
        auth_state: Option<Arc<lab_auth::state::AuthState>>,
    },
}

impl std::fmt::Debug for AuthPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthPolicy::LoopbackDev => f.write_str("AuthPolicy::LoopbackDev"),
            AuthPolicy::Mounted {
                auth_state: Some(_),
            } => f.write_str("AuthPolicy::Mounted { auth_state: Some(<AuthState>) }"),
            AuthPolicy::Mounted { auth_state: None } => {
                f.write_str("AuthPolicy::Mounted { auth_state: None /* bearer-only */ }")
            }
        }
    }
}

/// Shared application state injected into every request handler.
#[derive(Clone)]
pub struct AppState {
    pub config: McpConfig,
    pub auth_policy: AuthPolicy,
    /// Every Unraid server this install manages. A tool call reaches one of them
    /// only through `server_selection`, so none is picked by accident.
    pub servers: UnraidServers,
    /// The Community Applications list. It's the same for every server, so all share one.
    pub apps: Arc<AppCatalog>,
    /// Readings and settings over time, if the owner wants them kept.
    pub history: Option<Arc<History>>,
    /// Shared atomic counters (all clones share the same Arc).
    pub counters: Arc<Counters>,
}

/// The scopes an OAuth client may ask for. `unraid:host` is offered only once the
/// owner has allowed host actions.
pub fn supported_scopes(allow_host_actions: bool) -> Vec<String> {
    let mut scopes = vec!["unraid:read".to_owned(), "unraid:admin".to_owned()];
    if allow_host_actions {
        scopes.push(host_actions::HOST_SCOPE.to_owned());
    }
    scopes
}

/// Build an [`AuthLayer`] from an [`AuthPolicy`], or `None` for
/// [`AuthPolicy::LoopbackDev`] (loopback bind is the trust boundary).
pub fn build_auth_layer(
    policy: &AuthPolicy,
    static_token: Option<Arc<str>>,
    resource_url: Option<Arc<str>>,
    allow_host_actions: bool,
) -> Option<AuthLayer> {
    let mut static_token_scopes = vec!["unraid:admin".to_owned()];
    if allow_host_actions {
        static_token_scopes.push(host_actions::HOST_SCOPE.to_owned());
    }
    match policy {
        AuthPolicy::LoopbackDev => None,
        AuthPolicy::Mounted { auth_state } => Some(
            AuthLayer::new()
                .with_static_token(static_token)
                .with_auth_state(auth_state.clone())
                .with_static_token_scopes(static_token_scopes)
                .with_resource_url(resource_url)
                .with_allow_session_cookie(false),
        ),
    }
}
