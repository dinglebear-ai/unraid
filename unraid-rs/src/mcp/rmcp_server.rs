use std::{borrow::Cow, sync::Arc, time::Instant};

use lab_auth::AuthContext;
use rmcp::{
    ErrorData, RoleServer, ServerHandler,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock,
        GetPromptRequestParams, GetPromptResponse, Implementation, ListPromptsResult,
        ListResourcesResult, ListToolsResult, PaginatedRequestParams, ReadResourceRequestParams,
        ReadResourceResponse, ReadResourceResult, Resource, ResourceContents, ServerCapabilities,
        ServerConfig, Tool, ToolAnnotations,
    },
    service::RequestContext,
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
    },
};
use serde_json::Value;

use crate::config::{McpConfig, McpProjectionMode};

use super::{
    AppState, AuthPolicy,
    elicitation::{
        Confirmation, GuardedCall, PendingConfirmations, require_destructive_confirmation,
    },
    host_actions::{HOST_SCOPE, state_for, usable_action_names},
    host_filter::{allowed_hosts, allowed_origins},
    prompts,
    schemas::{ACTIONS, atomic_action_from_tool_name, projected_tool_definitions},
    server_selection::{add_server_argument, take_target},
    tool_filter::{ensure_tool_call_enabled, tool_is_enabled},
    tools::execute_tool_on,
};

const READ_SCOPE: &str = "unraid:read";
const WRITE_SCOPE: &str = "unraid:admin";
const DENY_SCOPE: &str = "unraid:__deny__";

const MCP_COMMON_INSTRUCTIONS: &str = concat!(
    "Discover the active projection and enabled actions with tools/list and unraid://schema/mcp-tool. ",
    "Inspect the target server and resource identifiers before any change. ",
    "Scoped reads require unraid:read (or unraid:admin); ordinary writes require unraid:admin. ",
    "Host helper actions separately require unraid:host and an enabled helper. ",
    "Destructive actions require user approval through MCP form elicitation; decline or unsupported confirmation stops dispatch. ",
    "When using a configured multi-server fleet, select the intended server explicitly. ",
    "Unraid upstream API credentials are configured server-side, not passed in tool arguments.",
);

#[derive(Clone)]
pub struct UnraidRmcpServer {
    state: AppState,
    confirmations: PendingConfirmations,
}

pub fn rmcp_server(state: AppState) -> UnraidRmcpServer {
    UnraidRmcpServer {
        state,
        confirmations: PendingConfirmations::default(),
    }
}

impl ServerHandler for UnraidRmcpServer {
    // ── tools ─────────────────────────────────────────────────────────────────

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let auth = require_auth_context(&self.state, &context)?;
        let tools = active_tool_definitions(&state_for(&self.state, auth))
            .await?
            .into_iter()
            .map(rmcp_tool_from_json)
            .collect::<Result<Vec<_>, _>>()?;
        tracing::info!(tool_count = tools.len(), "MCP tools listed");
        Ok(ListToolsResult {
            tools,
            ..Default::default()
        })
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let tool_name = request.name.to_string();
        let auth = require_auth_context(&self.state, &context)?;
        let started = Instant::now();
        // Count every authenticated tools/call exactly once at the MCP boundary,
        // including projection/policy/scope denials, pre-dispatch validation, and
        // serialization errors. Requests rejected by HTTP auth middleware never
        // reach this handler.
        self.state.counters.inc_requests();

        let mut argument_map = request.arguments.unwrap_or_default();
        let action = match resolve_projection_action(
            &tool_name,
            &argument_map,
            self.state.config.projection,
        ) {
            Ok(action) => action,
            Err(error) => {
                self.state.counters.inc_errors();
                return Err(error);
            }
        };
        // The dispatcher remains authoritative. Legacy calls keep their exact
        // historical argument object so missing-action validation/error text is
        // unchanged. Atomic calls receive only the canonical action synthesized
        // from the tool name, overwriting any smuggled action argument.
        if tool_name != "unraid" {
            argument_map.insert("action".to_string(), Value::String(action.clone()));
        }
        let mut arguments = Value::Object(argument_map);

        if let Err(message) = ensure_tool_call_enabled(&self.state.config.tools, "unraid", &action)
        {
            let elapsed = started.elapsed().as_millis();
            self.state.counters.inc_errors();
            tracing::warn!(
                tool = %tool_name,
                action = %action,
                elapsed_ms = elapsed,
                reason = %message,
                "MCP tool denied by server policy"
            );
            return Err(ErrorData::invalid_request(message, None));
        }
        if let (Some(auth), Some(required_scope)) = (auth, required_scope_for(&action))
            && let Err(error) = check_scope(auth, required_scope, &action)
        {
            self.state.counters.inc_errors();
            return Err(error);
        }

        let state = state_for(&self.state, auth);
        let target = match take_target(&state, &action, &mut arguments) {
            Ok(target) => target,
            Err(message) => {
                self.state.counters.inc_errors();
                tracing::warn!(
                    tool = %tool_name,
                    action = %action,
                    "MCP tool call names no usable Unraid server"
                );
                return Err(ErrorData::invalid_params(message, None));
            }
        };
        let server = target.server();
        let server_name = server.and_then(|server| server.identity.name());

        let guarded_call = GuardedCall {
            principal: auth.map(|auth| auth.sub.as_str()),
            tool_name: &tool_name,
            action: &action,
            server: server_name,
            arguments: &arguments,
        };
        match require_destructive_confirmation(
            &self.confirmations,
            server,
            &context,
            guarded_call,
            request.request_state.as_deref(),
            request.input_responses.as_ref(),
        )
        .await
        {
            Ok(Confirmation::Proceed) => {}
            Ok(Confirmation::InputRequired(result)) => {
                tracing::info!(
                    tool = %tool_name,
                    action = %action,
                    server = server_name,
                    "MCP destructive action waiting for user confirmation"
                );
                return Ok(result.into());
            }
            Ok(Confirmation::Refused(message)) => {
                let elapsed = started.elapsed().as_millis();
                self.state.counters.inc_errors();
                tracing::warn!(
                    tool = %tool_name,
                    action = %action,
                    elapsed_ms = elapsed,
                    reason = %message,
                    "MCP destructive action stopped by elicitation"
                );
                return Ok(CallToolResult::error(vec![ContentBlock::text(message)]).into());
            }
            Err(error) => {
                self.state.counters.inc_errors();
                tracing::warn!(
                    tool = %tool_name,
                    action = %action,
                    reason = %error.message,
                    "MCP destructive action confirmation rejected"
                );
                return Err(error);
            }
        }

        tracing::info!(tool = %tool_name, action = %action, server = server_name, "MCP tool execution started");

        // All errors become agent-readable CallToolResult::error — never Err(ErrorData).
        // This keeps the MCP session alive even when the upstream Unraid API is down.
        match execute_tool_on(&state, target, "unraid", arguments).await {
            Ok(result) => {
                let elapsed = started.elapsed().as_millis();
                tracing::info!(tool = %tool_name, elapsed_ms = elapsed, "MCP tool execution completed");
                match super::output::serialize(&action, result) {
                    Ok((text, structured)) => {
                        let mut response = CallToolResult::success(vec![ContentBlock::text(text)]);
                        response.structured_content = Some(structured);
                        Ok(response.into())
                    }
                    Err(e) => {
                        self.state.counters.inc_errors();
                        Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                            "ERROR: serialization failed\nReason: {e}"
                        ))])
                        .into())
                    }
                }
            }
            Err(error) => {
                let elapsed = started.elapsed().as_millis();
                self.state.counters.inc_errors();
                // Route on the typed variant, never on message prose: an
                // agent-correctable input mistake becomes a protocol-level
                // `invalid_params` error; every other failure (upstream
                // unreachable/auth/other, internal) stays an in-band tool error so
                // the MCP session survives upstream outages.
                let msg = error.to_string();
                if error.is_invalid_params() {
                    tracing::warn!(tool = %tool_name, elapsed_ms = elapsed, "MCP tool rejected invalid params");
                    Err(ErrorData::invalid_params(msg, None))
                } else {
                    tracing::error!(tool = %tool_name, elapsed_ms = elapsed, error = %msg, "MCP tool execution failed");
                    Ok(CallToolResult::error(vec![ContentBlock::text(msg)]).into())
                }
            }
        }
    }

    // ── resources ─────────────────────────────────────────────────────────────

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        require_auth_context(&self.state, &context)?;
        let resources = if tool_is_enabled(&self.state.config.tools) {
            vec![schema_resource()]
        } else {
            Vec::new()
        };
        Ok(ListResourcesResult {
            resources,
            ..Default::default()
        })
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        let auth = require_auth_context(&self.state, &context)?;
        if request.uri != SCHEMA_RESOURCE_URI {
            return Err(ErrorData::invalid_params(
                format!("unknown resource: {}", request.uri),
                None,
            ));
        }
        if !tool_is_enabled(&self.state.config.tools) {
            return Err(ErrorData::invalid_request(
                "unraid MCP tool is disabled by server policy",
                None,
            ));
        }
        let schema = active_tool_definitions(&state_for(&self.state, auth)).await?;
        let text = serde_json::to_string_pretty(&schema)
            .map_err(|e| ErrorData::internal_error(format!("serialization error: {e}"), None))?;
        Ok(ReadResourceResult::new(vec![
            ResourceContents::text(text, SCHEMA_RESOURCE_URI).with_mime_type("application/json"),
        ])
        .into())
    }

    // ── prompts ───────────────────────────────────────────────────────────────

    async fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, ErrorData> {
        let auth = require_auth_context(&self.state, &context)?;
        let action_names = usable_action_names(&state_for(&self.state, auth)).await;
        Ok(prompts::list_prompts_for_projection(
            &action_names,
            self.state.config.projection,
        ))
    }

    async fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<GetPromptResponse, ErrorData> {
        let auth = require_auth_context(&self.state, &context)?;
        if !tool_is_enabled(&self.state.config.tools) {
            return Err(ErrorData::invalid_request(
                "unraid MCP tool is disabled by server policy",
                None,
            ));
        }
        let action_names = usable_action_names(&state_for(&self.state, auth)).await;
        prompts::get_prompt_for_projection(request, &action_names, self.state.config.projection)
            .map(Into::into)
            .map_err(|e| ErrorData::invalid_params(e.to_string(), None))
    }

    // ── server info ───────────────────────────────────────────────────────────

    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_prompts()
                .build(),
        )
        .with_server_info(
            Implementation::new(
                self.state.config.server_name.clone(),
                env!("CARGO_PKG_VERSION"),
            )
            .with_title("Unraid RMCP")
            .with_description(env!("CARGO_PKG_DESCRIPTION"))
            .with_website_url("https://github.com/dinglebear-ai/unraid"),
        )
        .with_instructions(match self.state.config.projection {
            McpProjectionMode::Legacy => format!(
                "Use the listed unraid(action, ...) tool when enabled; unraid(action='help') describes enabled actions if help is enabled. {MCP_COMMON_INSTRUCTIONS}"
            ),
            McpProjectionMode::Atomic => format!(
                "Use listed unraid_<action> tools with their own schemas; unraid_help describes enabled actions when listed. {MCP_COMMON_INSTRUCTIONS}"
            ),
            McpProjectionMode::Both => format!(
                "Prefer listed unraid_<action> tools with their own schemas. The unraid(action, ...) compatibility router is also available when enabled. {MCP_COMMON_INSTRUCTIONS}"
            ),
        })
    }
}

// ── transport helpers ─────────────────────────────────────────────────────────

pub fn streamable_http_config(config: &McpConfig) -> StreamableHttpServerConfig {
    StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_allowed_hosts(allowed_hosts(config))
        .with_allowed_origins(allowed_origins(config))
}

pub fn streamable_http_service(
    state: AppState,
    config: StreamableHttpServerConfig,
) -> StreamableHttpService<UnraidRmcpServer, LocalSessionManager> {
    // The transport asks for one handler per request. Cloning a single server keeps
    // the pending confirmations shared between a prompt and its answer.
    let server = rmcp_server(state);
    StreamableHttpService::new(move || Ok(server.clone()), Default::default(), config)
}

// ── resource definitions ──────────────────────────────────────────────────────

const SCHEMA_RESOURCE_URI: &str = "unraid://schema/mcp-tool";

fn schema_resource() -> Resource {
    Resource::new(SCHEMA_RESOURCE_URI, "unraid tool schema")
        .with_description("JSON schema catalog for the active Unraid MCP tool projection")
        .with_mime_type("application/json")
}

// ── tool definition conversion ────────────────────────────────────────────────

/// The tools this install offers the caller, as `tools/list` and the schema resource show them.
async fn active_tool_definitions(state: &AppState) -> Result<Vec<Value>, ErrorData> {
    let action_names = usable_action_names(state).await;
    let mut tools = projected_tool_definitions(&action_names, state.config.projection);
    add_server_argument(&mut tools, &action_names, &state.servers)?;
    Ok(tools)
}

fn rmcp_tool_from_json(value: Value) -> Result<Tool, ErrorData> {
    let name = value
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| ErrorData::internal_error("tool definition missing name", None))?;
    let description = value
        .get("description")
        .and_then(Value::as_str)
        .map(|d| Cow::Owned(d.to_string()));
    let input_schema = value
        .get("inputSchema")
        .and_then(Value::as_object)
        .cloned()
        .ok_or_else(|| ErrorData::internal_error("tool definition missing inputSchema", None))?;
    let annotations: Option<ToolAnnotations> = value
        .get("annotations")
        .cloned()
        .map(serde_json::from_value)
        .transpose()
        .map_err(|error| {
            ErrorData::internal_error(format!("invalid tool annotations: {error}"), None)
        })?;
    let mut tool = Tool::new_with_raw(
        Cow::Owned(name.to_string()),
        description,
        Arc::new(input_schema),
    );
    if let Some(annotations) = annotations {
        tool = tool.annotate(annotations);
    }
    if let Some(schema) = value.get("outputSchema").and_then(Value::as_object) {
        tool = tool.with_raw_output_schema(Arc::new(schema.clone()));
    }
    Ok(tool)
}

fn resolve_projection_action(
    tool_name: &str,
    arguments: &serde_json::Map<String, Value>,
    projection: McpProjectionMode,
) -> Result<String, ErrorData> {
    let legacy_action = || {
        arguments
            .get("action")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned()
    };
    match projection {
        McpProjectionMode::Legacy => {
            if tool_name == "unraid" {
                Ok(legacy_action())
            } else {
                Err(ErrorData::invalid_request(
                    format!("unknown MCP tool {tool_name:?} in legacy projection"),
                    None,
                ))
            }
        }
        McpProjectionMode::Atomic => atomic_action_from_tool_name(tool_name)
            .map(str::to_owned)
            .ok_or_else(|| {
                ErrorData::invalid_request(
                    format!("unknown MCP tool {tool_name:?} in atomic projection"),
                    None,
                )
            }),
        McpProjectionMode::Both => {
            if tool_name == "unraid" {
                Ok(legacy_action())
            } else {
                atomic_action_from_tool_name(tool_name)
                    .map(str::to_owned)
                    .ok_or_else(|| {
                        ErrorData::invalid_request(format!("unknown MCP tool {tool_name:?}"), None)
                    })
            }
        }
    }
}

// ── auth helpers ──────────────────────────────────────────────────────────────

fn require_auth_context<'a>(
    state: &AppState,
    ctx: &'a RequestContext<RoleServer>,
) -> Result<Option<&'a AuthContext>, ErrorData> {
    match &state.auth_policy {
        AuthPolicy::LoopbackDev => Ok(None),
        AuthPolicy::Mounted { .. } => {
            let parts = ctx
                .extensions
                .get::<axum::http::request::Parts>()
                .ok_or_else(|| {
                    tracing::error!(
                        "rmcp HTTP Parts extension absent — middleware ordering may be broken"
                    );
                    ErrorData::invalid_request("forbidden: missing http context", None)
                })?;
            let auth = parts.extensions.get::<AuthContext>().ok_or_else(|| {
                tracing::warn!("AuthContext absent — AuthLayer may not be mounted");
                ErrorData::invalid_request("forbidden: missing auth context", None)
            })?;
            Ok(Some(auth))
        }
    }
}

fn check_scope(auth: &AuthContext, required_scope: &str, action: &str) -> Result<(), ErrorData> {
    let satisfied = auth
        .scopes
        .iter()
        .any(|s| s == required_scope || (required_scope == READ_SCOPE && s == "unraid:admin"));
    if satisfied {
        return Ok(());
    }
    tracing::warn!(
        subject = %auth.sub,
        action = %action,
        required_scope = %required_scope,
        "MCP tool denied: insufficient scope"
    );
    Err(ErrorData::invalid_request(
        format!("forbidden: requires scope: {required_scope}"),
        None,
    ))
}

/// Map an action to its required scope, driven entirely off the canonical
/// [`ACTIONS`] list in `schemas.rs`:
/// - a read-only action (every action except `help`) requires [`READ_SCOPE`];
/// - `help` (the one non-read-only spec) requires no scope;
/// - a host helper action requires [`HOST_SCOPE`], which no other scope implies;
/// - any action not in the canonical list falls through to [`DENY_SCOPE`],
///   which no caller can hold, so an unmapped action is unreachable.
fn required_scope_for(action: &str) -> Option<&'static str> {
    use crate::mcp::schemas::Scope;
    match ACTIONS.iter().find(|a| a.name == action) {
        Some(spec) => match spec.scope {
            Scope::None => None,               // `help`
            Scope::Read => Some(READ_SCOPE),   // query actions + `status`
            Scope::Write => Some(WRITE_SCOPE), // mutating actions
            Scope::Host => Some(HOST_SCOPE),   // host helper actions
        },
        None => Some(DENY_SCOPE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scope gating is derived from the single canonical [`ACTIONS`] list:
    /// read specs map to `unraid:read`, write (mutating) specs to `unraid:admin`,
    /// `help` to no scope, and an unknown action to the deny sentinel.
    #[test]
    fn required_scope_tracks_canonical_list() {
        use crate::mcp::schemas::Scope;
        for spec in ACTIONS {
            let got = required_scope_for(spec.name);
            let want = match spec.scope {
                Scope::None => None,
                Scope::Read => Some(READ_SCOPE),
                Scope::Write => Some(WRITE_SCOPE),
                Scope::Host => Some(HOST_SCOPE),
            };
            assert_eq!(got, want, "{} scope mapping", spec.name);
        }
    }

    #[test]
    fn empty_action_set_hides_the_tool() {
        assert!(projected_tool_definitions(&[], McpProjectionMode::Legacy).is_empty());
    }

    #[test]
    fn projection_resolution_normalizes_legacy_atomic_and_both() {
        let legacy_args = serde_json::Map::from_iter([(
            "action".to_string(),
            Value::String("status".to_string()),
        )]);
        assert_eq!(
            resolve_projection_action("unraid", &legacy_args, McpProjectionMode::Legacy).unwrap(),
            "status"
        );
        assert_eq!(
            resolve_projection_action(
                "unraid_status",
                &serde_json::Map::new(),
                McpProjectionMode::Atomic
            )
            .unwrap(),
            "status"
        );
        assert_eq!(
            resolve_projection_action(
                "unraid_status",
                &serde_json::Map::new(),
                McpProjectionMode::Both
            )
            .unwrap(),
            "status"
        );
        assert_eq!(
            resolve_projection_action("unraid", &legacy_args, McpProjectionMode::Both).unwrap(),
            "status"
        );
    }

    #[test]
    fn projection_resolution_rejects_wrong_surface_and_unknown_atomic_names() {
        assert!(
            resolve_projection_action(
                "unraid_status",
                &serde_json::Map::new(),
                McpProjectionMode::Legacy
            )
            .is_err()
        );
        assert!(
            resolve_projection_action("unraid", &serde_json::Map::new(), McpProjectionMode::Atomic)
                .is_err()
        );
        assert!(
            resolve_projection_action(
                "unraid_not_real",
                &serde_json::Map::new(),
                McpProjectionMode::Atomic
            )
            .is_err()
        );
    }

    #[test]
    fn help_requires_no_scope() {
        assert_eq!(required_scope_for("help"), None);
    }

    #[test]
    fn unknown_action_falls_to_deny_sentinel() {
        assert_eq!(
            required_scope_for("definitely_not_an_action"),
            Some(DENY_SCOPE)
        );
    }
}
