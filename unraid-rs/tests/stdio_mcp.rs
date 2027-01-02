use std::{
    process::Stdio,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use rmcp::{
    ClientHandler, ErrorData,
    model::{
        CallToolRequestParams, ClientCapabilities, ClientConfig, ElicitRequestParams, ElicitResult,
        ElicitationAction, GetPromptRequestParams, Implementation, ReadResourceRequestParams,
    },
    service::{RequestContext, RoleClient, RunningService, ServiceExt},
    transport::{ConfigureCommandExt, TokioChildProcess},
};
use serde_json::json;
use tempfile::TempDir;
use tokio::{io::AsyncReadExt, process::Command};

async fn stdio_client(
    _db_path: &std::path::Path,
) -> anyhow::Result<(
    RunningService<RoleClient, ()>,
    Option<tokio::process::ChildStderr>,
)> {
    stdio_client_with_handler_and_env((), &[]).await
}

async fn stdio_client_with_env(
    env: &[(&str, &str)],
) -> anyhow::Result<(
    RunningService<RoleClient, ()>,
    Option<tokio::process::ChildStderr>,
)> {
    stdio_client_with_handler_and_env((), env).await
}

async fn stdio_client_with_handler<H>(
    handler: H,
) -> anyhow::Result<(
    RunningService<RoleClient, H>,
    Option<tokio::process::ChildStderr>,
)>
where
    H: ClientHandler,
{
    stdio_client_with_handler_and_env(handler, &[]).await
}

async fn stdio_client_with_handler_and_env<H>(
    handler: H,
    env: &[(&str, &str)],
) -> anyhow::Result<(
    RunningService<RoleClient, H>,
    Option<tokio::process::ChildStderr>,
)>
where
    H: ClientHandler,
{
    let binary = env!("CARGO_BIN_EXE_runraid");
    let (transport, stderr) = TokioChildProcess::builder(Command::new(binary).configure(|cmd| {
        cmd.arg("mcp")
            .env("UNRAID_API_URL", "http://localhost:1/graphql")
            .env("UNRAID_API_KEY", "test")
            .env("UNRAID_RMCP_NO_AUTH", "true")
            .env("RUST_LOG", "warn")
            .env_remove("UNRAID_HOME")
            .env_remove("UNRAID_RMCP_TOKEN")
            .env_remove("UNRAID_RMCP_PROJECTION")
            .env_remove("UNRAID_RMCP_ENABLED_TOOLS")
            .env_remove("UNRAID_RMCP_DISABLED_TOOLS");
        for (key, value) in env {
            cmd.env(key, value);
        }
    }))
    .stderr(Stdio::piped())
    .spawn()?;
    let service = handler.serve(transport).await?;
    Ok((service, stderr))
}

fn text_content(result: &rmcp::model::CallToolResult) -> String {
    let value = serde_json::to_value(result).expect("tool result should serialize");
    value["content"][0]["text"]
        .as_str()
        .expect("tool result should contain text content")
        .to_string()
}

fn text_content_json(result: &rmcp::model::CallToolResult) -> serde_json::Value {
    serde_json::from_str(&text_content(result)).expect("tool text content should be JSON")
}

#[derive(Clone, Copy)]
enum ElicitationDecision {
    Accept,
    Decline,
}

#[derive(Clone)]
struct ElicitingClient {
    decision: ElicitationDecision,
    calls: Arc<AtomicUsize>,
}

impl ElicitingClient {
    fn new(decision: ElicitationDecision, calls: Arc<AtomicUsize>) -> Self {
        Self { decision, calls }
    }
}

impl ClientHandler for ElicitingClient {
    fn get_info(&self) -> ClientConfig {
        ClientConfig::new(
            ClientCapabilities::builder()
                .enable_elicitation()
                .enable_elicitation_schema_validation()
                .build(),
            Implementation::new("unraid-rmcp-test-client", "1.0.0"),
        )
    }

    async fn create_elicitation(
        &self,
        _request: ElicitRequestParams,
        _context: RequestContext<RoleClient>,
    ) -> Result<ElicitResult, ErrorData> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let mut result = match self.decision {
            ElicitationDecision::Accept => ElicitResult::new(ElicitationAction::Accept),
            ElicitationDecision::Decline => ElicitResult::new(ElicitationAction::Decline),
        };
        if matches!(self.decision, ElicitationDecision::Accept) {
            result.content = Some(json!({"confirmed": true}));
        }
        Ok(result)
    }
}

async fn cancel_and_drain<H: ClientHandler>(
    service: RunningService<RoleClient, H>,
    stderr: Option<tokio::process::ChildStderr>,
) {
    service.cancel().await.unwrap();

    if let Some(mut stderr) = stderr {
        let mut logs = String::new();
        match tokio::time::timeout(
            std::time::Duration::from_secs(1),
            stderr.read_to_string(&mut logs),
        )
        .await
        {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => panic!("failed to read stdio child stderr: {error}"),
            Err(_) => panic!("stdio child stderr did not close after cancellation"),
        }
        assert!(
            !logs.contains("unraid listener") && !logs.contains("MCP server listening"),
            "stdio mode must not start network services; stderr was: {logs}"
        );
    }
}

#[tokio::test]
async fn stdio_child_process_lists_tools_and_calls_queries() {
    let temp = TempDir::new().unwrap();
    let db_path = temp.path().join("stdio-mcp.db");
    let (service, stderr) = stdio_client(&db_path).await.unwrap();

    let tools = service.list_tools(Default::default()).await.unwrap();
    let names: Vec<&str> = tools.tools.iter().map(|tool| tool.name.as_ref()).collect();
    assert_eq!(names, vec!["unraid"]);

    let status = service
        .call_tool(
            CallToolRequestParams::new("unraid")
                .with_arguments(json!({"action": "status"}).as_object().unwrap().clone()),
        )
        .await
        .unwrap();
    let structured = status
        .structured_content
        .as_ref()
        .expect("structured result");
    assert_eq!(structured["action"], "status");
    assert_eq!(structured["truncated"], false);
    assert_eq!(structured["result"], text_content_json(&status));
    assert!(tools.tools[0].output_schema.is_some());
    let status = text_content_json(&status);
    assert_eq!(status["status"], "ok");

    let help = service
        .call_tool(
            CallToolRequestParams::new("unraid")
                .with_arguments(json!({"action": "help"}).as_object().unwrap().clone()),
        )
        .await
        .unwrap();
    let help = text_content_json(&help);
    assert!(help["help"].as_str().unwrap_or("").contains("unraid"));

    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn stdio_filters_advertised_actions_and_rejects_disabled_calls() {
    let (service, stderr) = stdio_client_with_env(&[
        ("UNRAID_RMCP_ENABLED_TOOLS", "array,status,help"),
        ("UNRAID_RMCP_DISABLED_TOOLS", "array"),
    ])
    .await
    .unwrap();

    let tools = service.list_tools(Default::default()).await.unwrap();
    assert_eq!(tools.tools.len(), 1);
    let tool = serde_json::to_value(&tools.tools[0]).unwrap();
    assert_eq!(
        tool["inputSchema"]["properties"]["action"]["enum"],
        json!(["status", "help"])
    );
    assert_eq!(
        tool["inputSchema"]["properties"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        vec!["action"]
    );

    let status = service
        .call_tool(
            CallToolRequestParams::new("unraid")
                .with_arguments(json!({"action": "status"}).as_object().unwrap().clone()),
        )
        .await
        .unwrap();
    assert_eq!(text_content_json(&status)["status"], "ok");

    let error = service
        .call_tool(
            CallToolRequestParams::new("unraid")
                .with_arguments(json!({"action": "array"}).as_object().unwrap().clone()),
        )
        .await
        .unwrap_err();
    assert!(
        error.to_string().contains("disabled by server policy"),
        "disabled action error was: {error}"
    );

    // The schema resource must advertise exactly the filtered action enum, not
    // the full canonical list.
    let resource = service
        .read_resource(ReadResourceRequestParams::new("unraid://schema/mcp-tool"))
        .await
        .unwrap();
    let resource = serde_json::to_value(&resource).unwrap();
    let schema: serde_json::Value = serde_json::from_str(
        resource["contents"][0]["text"]
            .as_str()
            .expect("schema resource should contain text"),
    )
    .expect("schema resource text should be JSON");
    assert_eq!(
        schema[0]["inputSchema"]["properties"]["action"]["enum"],
        json!(["status", "help"])
    );
    assert_eq!(
        schema[0]["inputSchema"]["properties"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        vec!["action"]
    );

    // action=help reports the same filtered subset in enabled_actions.
    let help = service
        .call_tool(
            CallToolRequestParams::new("unraid")
                .with_arguments(json!({"action": "help"}).as_object().unwrap().clone()),
        )
        .await
        .unwrap();
    let help = text_content_json(&help);
    assert_eq!(help["enabled_actions"], json!(["status", "help"]));
    let filtered_help = help["help"].as_str().unwrap_or_default();
    assert!(filtered_help.contains("`status`") && filtered_help.contains("`help`"));
    assert!(
        !filtered_help.contains("`array`"),
        "primary help must not advertise a disabled action: {filtered_help}"
    );
    assert!(
        help.get("full_reference").is_none(),
        "disabled action catalog must not be exposed through help"
    );

    let prompts = service.list_prompts(Default::default()).await.unwrap();
    assert!(
        prompts.prompts.is_empty(),
        "server_summary must not be advertised when none of its data actions are enabled"
    );
    let prompt_error = service
        .get_prompt(GetPromptRequestParams::new("server_summary"))
        .await
        .unwrap_err();
    assert!(
        prompt_error.to_string().contains("prompt unavailable"),
        "disabled prompt error was: {prompt_error}"
    );

    let counters = service
        .call_tool(
            CallToolRequestParams::new("unraid")
                .with_arguments(json!({"action": "status"}).as_object().unwrap().clone()),
        )
        .await
        .unwrap();
    let counters = text_content_json(&counters);
    assert_eq!(counters["counters"]["requests_total"], 4);
    assert_eq!(counters["counters"]["errors_total"], 1);
    assert_eq!(counters["counters"]["upstream_calls"], 0);

    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn stdio_can_disable_the_entire_mcp_tool() {
    let (service, stderr) = stdio_client_with_env(&[("UNRAID_RMCP_DISABLED_TOOLS", "*")])
        .await
        .unwrap();

    let tools = service.list_tools(Default::default()).await.unwrap();
    assert!(tools.tools.is_empty());

    let resources = service.list_resources(Default::default()).await.unwrap();
    assert!(
        resources.resources.is_empty(),
        "a fully disabled tool must not advertise its schema resource"
    );

    let error = service
        .read_resource(ReadResourceRequestParams::new("unraid://schema/mcp-tool"))
        .await
        .unwrap_err();
    assert!(
        error.to_string().contains("disabled by server policy"),
        "read_resource error was: {error}"
    );

    let prompts = service.list_prompts(Default::default()).await.unwrap();
    assert!(
        prompts.prompts.is_empty(),
        "a fully disabled tool must not advertise prompts that reference it"
    );

    cancel_and_drain(service, stderr).await;
}

/// The agent plugin's `.mcp.json` passes `""` for both policy env vars by
/// default. Empty MUST behave as unset — the server starts and exposes the
/// full canonical action enum, less the host helper actions this install can't
/// run. Breaking this bricks default plugin installs.
#[tokio::test]
async fn stdio_empty_policy_env_vars_expose_the_full_action_enum() {
    let temp = TempDir::new().unwrap();
    let home = temp.path().to_string_lossy().into_owned();
    let (service, stderr) = stdio_client_with_env(&[
        ("HOME", &home),
        ("UNRAID_RMCP_ENABLED_TOOLS", ""),
        ("UNRAID_RMCP_DISABLED_TOOLS", ""),
    ])
    .await
    .unwrap();

    let tools = service.list_tools(Default::default()).await.unwrap();
    assert_eq!(tools.tools.len(), 1);
    let tool = serde_json::to_value(&tools.tools[0]).unwrap();
    let host_actions = unraid_rmcp::mcp::host_action_names();
    let mut expected = unraid_rmcp::mcp::all_action_names();
    expected.retain(|name| !host_actions.contains(name));
    assert_eq!(
        tool["inputSchema"]["properties"]["action"]["enum"],
        serde_json::to_value(expected).unwrap()
    );

    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn stdio_empty_plugin_values_inherit_dotenv_policy() {
    let temp = TempDir::new().unwrap();
    std::fs::write(
        temp.path().join(".env"),
        "UNRAID_RMCP_ENABLED_TOOLS=status,help\n",
    )
    .unwrap();
    let unraid_home = temp.path().to_string_lossy().into_owned();
    let (service, stderr) = stdio_client_with_env(&[
        ("UNRAID_HOME", &unraid_home),
        ("UNRAID_RMCP_ENABLED_TOOLS", ""),
        ("UNRAID_RMCP_DISABLED_TOOLS", ""),
    ])
    .await
    .unwrap();

    let tools = service.list_tools(Default::default()).await.unwrap();
    let tool = serde_json::to_value(&tools.tools[0]).unwrap();
    assert_eq!(
        tool["inputSchema"]["properties"]["action"]["enum"],
        json!(["status", "help"])
    );

    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn stdio_nonempty_process_policy_overrides_dotenv_policy() {
    let temp = TempDir::new().unwrap();
    std::fs::write(
        temp.path().join(".env"),
        "UNRAID_RMCP_ENABLED_TOOLS=status,help\n",
    )
    .unwrap();
    let unraid_home = temp.path().to_string_lossy().into_owned();
    let (service, stderr) = stdio_client_with_env(&[
        ("UNRAID_HOME", &unraid_home),
        ("UNRAID_RMCP_ENABLED_TOOLS", "docker_logs"),
        ("UNRAID_RMCP_DISABLED_TOOLS", ""),
    ])
    .await
    .unwrap();

    let tools = service.list_tools(Default::default()).await.unwrap();
    let tool = serde_json::to_value(&tools.tools[0]).unwrap();
    assert_eq!(
        tool["inputSchema"]["properties"]["action"]["enum"],
        json!(["docker_logs"])
    );
    assert_eq!(
        tool["inputSchema"]["properties"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        vec!["action", "id", "tail"]
    );

    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn stdio_prompt_mentions_only_enabled_summary_actions() {
    let (service, stderr) =
        stdio_client_with_env(&[("UNRAID_RMCP_ENABLED_TOOLS", "info,array,help")])
            .await
            .unwrap();

    let prompts = service.list_prompts(Default::default()).await.unwrap();
    assert_eq!(prompts.prompts.len(), 1);
    assert_eq!(prompts.prompts[0].name, "server_summary");

    let prompt = service
        .get_prompt(GetPromptRequestParams::new("server_summary"))
        .await
        .unwrap();
    let prompt = serde_json::to_string(&prompt).unwrap();
    for enabled in ["action=info", "action=array"] {
        assert!(
            prompt.contains(enabled),
            "prompt omitted {enabled}: {prompt}"
        );
    }
    for disabled in [
        "action=disks",
        "action=vms",
        "action=docker",
        "action=notifications",
    ] {
        assert!(
            !prompt.contains(disabled),
            "prompt referenced disabled {disabled}: {prompt}"
        );
    }

    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn stdio_validation_guidance_respects_enabled_actions() {
    let (service, stderr) = stdio_client_with_env(&[("UNRAID_RMCP_ENABLED_TOOLS", "status")])
        .await
        .unwrap();

    let tools = service.list_tools(Default::default()).await.unwrap();
    let tool = serde_json::to_value(&tools.tools[0]).unwrap();
    assert!(
        !tool["description"]
            .as_str()
            .unwrap_or_default()
            .contains("action=help"),
        "tool description must not recommend disabled help: {tool}"
    );

    let error = service
        .call_tool(CallToolRequestParams::new("unraid"))
        .await
        .unwrap_err();
    let error = error.to_string();
    assert!(
        error.contains("Example") && error.contains("status"),
        "missing-action error must use an enabled example: {error}"
    );
    assert!(
        !error.contains("action=help") && !error.contains("docker"),
        "missing-action error referenced a disabled action: {error}"
    );

    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn stdio_atomic_projection_lists_focused_tools_and_calls_status() {
    let (service, stderr) = stdio_client_with_env(&[
        ("UNRAID_RMCP_PROJECTION", "atomic"),
        ("UNRAID_RMCP_ENABLED_TOOLS", "docker_logs,status,help"),
    ])
    .await
    .unwrap();

    let tools = service.list_tools(Default::default()).await.unwrap();
    let names = tools
        .tools
        .iter()
        .map(|tool| tool.name.as_ref())
        .collect::<Vec<_>>();
    assert_eq!(
        names,
        vec!["unraid_docker_logs", "unraid_status", "unraid_help"]
    );

    let docker_logs = serde_json::to_value(&tools.tools[0]).unwrap();
    assert!(
        docker_logs["inputSchema"]["properties"]
            .get("action")
            .is_none()
    );
    assert_eq!(docker_logs["inputSchema"]["required"], json!(["id"]));
    assert_eq!(
        docker_logs["outputSchema"]["oneOf"][0]["properties"]["action"]["const"],
        "docker_logs"
    );
    assert_eq!(docker_logs["annotations"]["readOnlyHint"], true);
    assert_eq!(docker_logs["annotations"]["destructiveHint"], false);

    let status = service
        .call_tool(CallToolRequestParams::new("unraid_status"))
        .await
        .unwrap();
    assert_eq!(text_content_json(&status)["status"], "ok");

    let invalid = service
        .call_tool(CallToolRequestParams::new("unraid_docker_logs"))
        .await
        .unwrap_err();
    assert!(
        invalid.to_string().contains("id") && invalid.to_string().contains("required"),
        "atomic invalid-input error was: {invalid}"
    );

    let legacy = service
        .call_tool(
            CallToolRequestParams::new("unraid")
                .with_arguments(json!({"action": "status"}).as_object().unwrap().clone()),
        )
        .await
        .unwrap_err();
    assert!(
        legacy.to_string().contains("atomic projection"),
        "legacy tool should be rejected in atomic mode: {legacy}"
    );

    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn stdio_atomic_projection_preserves_selector_filtering_and_schema_resource() {
    let (service, stderr) = stdio_client_with_env(&[
        ("UNRAID_RMCP_PROJECTION", "atomic"),
        ("UNRAID_RMCP_ENABLED_TOOLS", "array,status,help"),
        ("UNRAID_RMCP_DISABLED_TOOLS", "array"),
    ])
    .await
    .unwrap();

    let tools = service.list_tools(Default::default()).await.unwrap();
    let names = tools
        .tools
        .iter()
        .map(|tool| tool.name.as_ref())
        .collect::<Vec<_>>();
    assert_eq!(names, vec!["unraid_status", "unraid_help"]);

    let disabled = service
        .call_tool(CallToolRequestParams::new("unraid_array"))
        .await
        .unwrap_err();
    assert!(
        disabled.to_string().contains("disabled by server policy"),
        "disabled atomic action error was: {disabled}"
    );

    let resource = service
        .read_resource(ReadResourceRequestParams::new("unraid://schema/mcp-tool"))
        .await
        .unwrap();
    let resource = serde_json::to_value(&resource).unwrap();
    let schema: serde_json::Value =
        serde_json::from_str(resource["contents"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(schema.as_array().unwrap().len(), 2);
    assert_eq!(schema[0]["name"], "unraid_status");
    assert_eq!(schema[1]["name"], "unraid_help");
    assert!(
        schema[0]["inputSchema"]["properties"]
            .get("action")
            .is_none()
    );

    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn stdio_both_projection_advertises_legacy_and_atomic_surfaces() {
    let (service, stderr) = stdio_client_with_env(&[
        ("UNRAID_RMCP_PROJECTION", "both"),
        ("UNRAID_RMCP_ENABLED_TOOLS", "status,help"),
    ])
    .await
    .unwrap();

    let tools = service.list_tools(Default::default()).await.unwrap();
    let names = tools
        .tools
        .iter()
        .map(|tool| tool.name.as_ref())
        .collect::<Vec<_>>();
    assert_eq!(names, vec!["unraid", "unraid_status", "unraid_help"]);

    let legacy = service
        .call_tool(
            CallToolRequestParams::new("unraid")
                .with_arguments(json!({"action": "status"}).as_object().unwrap().clone()),
        )
        .await
        .unwrap();
    let atomic = service
        .call_tool(CallToolRequestParams::new("unraid_status"))
        .await
        .unwrap();
    assert_eq!(text_content_json(&legacy)["status"], "ok");
    assert_eq!(text_content_json(&atomic)["status"], "ok");

    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn stdio_atomic_prompt_names_only_enabled_atomic_summary_tools() {
    let (service, stderr) = stdio_client_with_env(&[
        ("UNRAID_RMCP_PROJECTION", "atomic"),
        ("UNRAID_RMCP_ENABLED_TOOLS", "info,array,help"),
    ])
    .await
    .unwrap();

    let prompt = service
        .get_prompt(GetPromptRequestParams::new("server_summary"))
        .await
        .unwrap();
    let prompt = serde_json::to_string(&prompt).unwrap();
    for enabled in ["unraid_info", "unraid_array"] {
        assert!(
            prompt.contains(enabled),
            "prompt omitted {enabled}: {prompt}"
        );
    }
    assert!(!prompt.contains("action=info"));
    assert!(!prompt.contains("unraid_disks"));

    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn atomic_destructive_action_acceptance_reaches_same_dispatch() {
    let calls = Arc::new(AtomicUsize::new(0));
    let client = ElicitingClient::new(ElicitationDecision::Accept, calls.clone());
    let (service, stderr) = stdio_client_with_handler_and_env(
        client,
        &[
            ("UNRAID_RMCP_PROJECTION", "atomic"),
            ("UNRAID_RMCP_ENABLED_TOOLS", "vm_reset"),
        ],
    )
    .await
    .unwrap();

    let result = service
        .call_tool(
            CallToolRequestParams::new("unraid_vm_reset")
                .with_arguments(json!({"id": "vm-1"}).as_object().unwrap().clone()),
        )
        .await
        .unwrap();
    let text = text_content(&result);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(
        text.contains("upstream unreachable"),
        "accepted atomic destructive action should reach shared dispatch: {text}"
    );

    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn atomic_destructive_action_decline_stops_before_same_dispatch() {
    let calls = Arc::new(AtomicUsize::new(0));
    let client = ElicitingClient::new(ElicitationDecision::Decline, calls.clone());
    let (service, stderr) = stdio_client_with_handler_and_env(
        client,
        &[
            ("UNRAID_RMCP_PROJECTION", "atomic"),
            ("UNRAID_RMCP_ENABLED_TOOLS", "vm_reset"),
        ],
    )
    .await
    .unwrap();

    let result = service
        .call_tool(
            CallToolRequestParams::new("unraid_vm_reset")
                .with_arguments(json!({"id": "vm-1"}).as_object().unwrap().clone()),
        )
        .await
        .unwrap();
    let text = text_content(&result);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(text.contains("declined by the user"));
    assert!(!text.contains("upstream unreachable"));

    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn destructive_action_acceptance_reaches_dispatch() {
    let calls = Arc::new(AtomicUsize::new(0));
    let client = ElicitingClient::new(ElicitationDecision::Accept, calls.clone());
    let (service, stderr) = stdio_client_with_handler(client).await.unwrap();

    let result = service
        .call_tool(
            CallToolRequestParams::new("unraid").with_arguments(
                json!({"action": "vm_reset", "id": "vm-1"})
                    .as_object()
                    .unwrap()
                    .clone(),
            ),
        )
        .await
        .unwrap();
    let text = text_content(&result);

    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(
        text.contains("upstream unreachable"),
        "accepted destructive action should reach GraphQL dispatch; got: {text}"
    );

    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn destructive_action_decline_stops_before_dispatch() {
    let calls = Arc::new(AtomicUsize::new(0));
    let client = ElicitingClient::new(ElicitationDecision::Decline, calls.clone());
    let (service, stderr) = stdio_client_with_handler(client).await.unwrap();

    let result = service
        .call_tool(
            CallToolRequestParams::new("unraid").with_arguments(
                json!({"action": "vm_reset", "id": "vm-1"})
                    .as_object()
                    .unwrap()
                    .clone(),
            ),
        )
        .await
        .unwrap();
    let text = text_content(&result);

    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(
        text.contains("declined by the user"),
        "declined destructive action must stop at elicitation; got: {text}"
    );
    assert!(
        !text.contains("upstream unreachable"),
        "declined action must not reach GraphQL dispatch; got: {text}"
    );

    cancel_and_drain(service, stderr).await;
}

/// Declines every form and keeps its text.
#[derive(Clone, Default)]
struct FormReader(Arc<std::sync::Mutex<Vec<String>>>);

impl ClientHandler for FormReader {
    fn get_info(&self) -> ClientConfig {
        ElicitingClient::new(ElicitationDecision::Decline, Arc::default()).get_info()
    }

    async fn create_elicitation(
        &self,
        request: ElicitRequestParams,
        _context: RequestContext<RoleClient>,
    ) -> Result<ElicitResult, ErrorData> {
        if let ElicitRequestParams::FormElicitationParams { message, .. } = request {
            self.0.lock().unwrap().push(message);
        }
        Ok(ElicitResult::new(ElicitationAction::Decline))
    }
}

#[tokio::test]
async fn the_stdio_form_names_the_server() {
    let reader = FormReader::default();
    let env = [
        ("UNRAID_API_NAME", "tootie"),
        ("UNRAID_SERVERS", "shart"),
        ("UNRAID_SERVER_SHART_API_URL", "http://localhost:2/graphql"),
        ("UNRAID_SERVER_SHART_API_KEY", "test"),
    ];
    let (service, stderr) = stdio_client_with_handler_and_env(reader.clone(), &env)
        .await
        .unwrap();
    let reset = |arguments: serde_json::Value| {
        CallToolRequestParams::new("unraid").with_arguments(arguments.as_object().unwrap().clone())
    };
    let named = json!({"action": "vm_reset", "id": "vm-1", "server": "shart"});
    let result = service.call_tool(reset(named)).await.unwrap();
    assert!(text_content(&result).contains("declined by the user"));
    let unnamed = json!({"action": "vm_reset", "id": "vm-1"});
    service.call_tool(reset(unnamed)).await.unwrap_err();

    let forms = reader.0.lock().unwrap().clone();
    assert_eq!(forms.len(), 1);
    assert!(forms[0].contains("On server: shart"), "{}", forms[0]);
    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn ordinary_mutation_does_not_elicit() {
    let calls = Arc::new(AtomicUsize::new(0));
    let client = ElicitingClient::new(ElicitationDecision::Decline, calls.clone());
    let (service, stderr) = stdio_client_with_handler(client).await.unwrap();

    let result = service
        .call_tool(
            CallToolRequestParams::new("unraid").with_arguments(
                json!({"action": "vm_pause", "id": "vm-1"})
                    .as_object()
                    .unwrap()
                    .clone(),
            ),
        )
        .await
        .unwrap();
    let text = text_content(&result);

    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(
        text.contains("upstream unreachable"),
        "ordinary mutation should reach dispatch without elicitation; got: {text}"
    );

    cancel_and_drain(service, stderr).await;
}

#[tokio::test]
async fn stdio_initialize_identity_and_instructions_track_projection() {
    let registry: serde_json::Value = serde_json::from_str(include_str!("../server.json")).unwrap();

    for (projection, expected) in [
        ("legacy", "listed unraid(action, ...)"),
        ("atomic", "listed unraid_<action>"),
        ("both", "compatibility router is also available"),
    ] {
        let (service, stderr) = stdio_client_with_env(&[("UNRAID_RMCP_PROJECTION", projection)])
            .await
            .unwrap();
        let info = service.peer_info().unwrap();
        let identity = serde_json::to_value(info.server_info.as_ref().unwrap()).unwrap();

        for key in ["title", "description", "websiteUrl", "version"] {
            assert_eq!(identity[key], registry[key], "{projection}: {key}");
        }
        let instructions = info.instructions.as_ref().unwrap();
        assert!(
            instructions.contains(expected),
            "{projection}: {instructions}"
        );
        for text in [
            "unraid://schema/mcp-tool",
            "unraid:read",
            "unraid:admin",
            "unraid:host",
            "form elicitation",
        ] {
            assert!(instructions.contains(text), "missing {text}");
        }
        cancel_and_drain(service, stderr).await;
    }
}
