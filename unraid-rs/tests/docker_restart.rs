//! Restarting a container where Unraid's API has no restart, and the array disk
//! calls that Unraid ignores.

use serde_json::{Value, json};
use unraid_rmcp::mock::Scenario;
use unraid_rmcp::testing::{execute_tool, state_with_upstream};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate, matchers::method};

/// Unraid before 7.4, with one container.
struct OldUnraid {
    healthy: Scenario,
    state: &'static str,
    start_fails: bool,
    stop_fails: bool,
}

impl Respond for OldUnraid {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let query = query(request);
        if query.contains("restart(") {
            return ResponseTemplate::new(400).set_body_json(json!({ "errors": [{
                "message": "Cannot query field \"restart\" on type \"DockerMutations\".",
                "extensions": { "code": "GRAPHQL_VALIDATION_FAILED" }
            }] }));
        }
        if self.start_fails && query.contains("start(") {
            return ResponseTemplate::new(200)
                .set_body_json(json!({ "errors": [{ "message": "port is taken" }] }));
        }
        if self.stop_fails && query.contains("stop(") {
            return ResponseTemplate::new(502);
        }
        let mut answer = self.healthy.respond(&query);
        if let Some(container) = answer.pointer_mut("/data/docker/containers/0") {
            container["id"] = json!("srv:abc123");
            container["state"] = json!(self.state);
        }
        ResponseTemplate::new(200).set_body_json(answer)
    }
}

fn query(request: &Request) -> String {
    let body: Value = serde_json::from_slice(&request.body).unwrap();
    body["query"].as_str().unwrap().to_string()
}

/// The answer, and which of the calls that matter were sent, in order.
async fn restart(
    state: &'static str,
    start_fails: bool,
    id: &str,
) -> (Result<Value, String>, Vec<&'static str>) {
    restart_on(state, start_fails, false, id).await
}

async fn restart_on(
    state: &'static str,
    start_fails: bool,
    stop_fails: bool,
    id: &str,
) -> (Result<Value, String>, Vec<&'static str>) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(OldUnraid {
            healthy: Scenario::load("healthy").unwrap(),
            state,
            start_fails,
            stop_fails,
        })
        .mount(&server)
        .await;
    let answer = execute_tool(
        &state_with_upstream(&server.uri()),
        "unraid",
        json!({ "action": "docker_restart", "id": id }),
    )
    .await;
    let sent = server.received_requests().await.unwrap();
    let calls = sent.iter().map(query).filter_map(|query| {
        ["restart(", "stop(", "start("]
            .into_iter()
            .find(|call| query.contains(call))
    });
    (answer.map_err(|error| error.to_string()), calls.collect())
}

#[tokio::test]
async fn an_old_unraid_gets_a_stop_and_a_start() {
    let (answer, calls) = restart("RUNNING", false, "srv:abc123").await;
    assert_eq!(
        answer.unwrap()["docker"]["restart"]["state"],
        json!("RUNNING")
    );
    assert_eq!(calls, ["restart(", "stop(", "start("]);
}

#[tokio::test]
async fn a_stopped_container_is_only_started() {
    let (answer, calls) = restart("EXITED", false, "abc123").await;
    answer.unwrap();
    assert_eq!(calls, ["restart(", "start("]);
}

#[tokio::test]
async fn a_failed_start_says_the_container_is_stopped() {
    let (answer, calls) = restart("RUNNING", true, "abc123").await;
    let error = answer.unwrap_err();
    assert!(error.contains("the container was stopped"), "{error}");
    assert_eq!(calls, ["restart(", "stop(", "start("]);
}

#[tokio::test]
async fn a_stop_without_an_answer_says_the_container_may_be_stopped() {
    let (answer, calls) = restart_on("RUNNING", false, true, "abc123").await;
    let error = answer.unwrap_err();
    assert!(error.contains("may be stopped"), "{error}");
    assert_eq!(calls, ["restart(", "stop("]);
}

#[tokio::test]
async fn an_unknown_container_is_left_alone() {
    let (answer, calls) = restart("RUNNING", false, "nope").await;
    let error = answer.unwrap_err();
    assert!(error.contains("nothing was stopped"), "{error}");
    assert!(!error.contains("UNRAID_API_KEY"), "{error}");
    assert_eq!(calls, ["restart("]);
}

#[tokio::test]
async fn array_disk_calls_that_unraid_ignores_are_refused_unsent() {
    let server = MockServer::start().await;
    let state = state_with_upstream(&server.uri());
    for action in [
        "array_mount_array_disk",
        "array_unmount_array_disk",
        "array_clear_array_disk_statistics",
    ] {
        let call = json!({ "action": action, "id": "disk-1" });
        let error = execute_tool(&state, "unraid", call)
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("does nothing"), "{error}");
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}
