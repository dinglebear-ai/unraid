//! The health check through the real dispatch, with the mock scenarios and small
//! changes to them.

use serde_json::{Value, json};
use std::collections::BTreeMap;
use unraid_rmcp::config::McpToolsConfig;
use unraid_rmcp::mock::{Scenario, classify_query};
use unraid_rmcp::testing::{execute_tool, state_with_upstream};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

/// A scenario with some sources replaced. `Value::Null` makes a source fail.
struct Server {
    scenario: Scenario,
    replaced: BTreeMap<&'static str, Value>,
}

impl Respond for Server {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&request.body).unwrap_or(Value::Null);
        let query = body["query"].as_str().unwrap_or_default();
        let key = classify_query(query).unwrap_or_default();
        let reply = match self.replaced.get(&*key) {
            Some(Value::Null) => json!({ "errors": [{ "message": "no" }] }),
            Some(data) => json!({ "data": data }),
            None => self.scenario.respond(query),
        };
        ResponseTemplate::new(200).set_body_json(reply)
    }
}

async fn check_with(
    scenario: &str,
    replaced: impl IntoIterator<Item = (&'static str, Value)>,
    tools: McpToolsConfig,
) -> (Result<Value, String>, Vec<String>) {
    let server = MockServer::start().await;
    Mock::given(wiremock::matchers::method("POST"))
        .respond_with(Server {
            scenario: Scenario::load(scenario).unwrap(),
            replaced: replaced.into_iter().collect(),
        })
        .mount(&server)
        .await;
    let mut state = state_with_upstream(&server.uri());
    state.config.tools = tools;
    let report = execute_tool(&state, "unraid", json!({ "action": "health_check" })).await;
    let asked = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .map(|request| {
            let body: Value = serde_json::from_slice(&request.body).unwrap();
            classify_query(body["query"].as_str().unwrap())
                .unwrap()
                .into_owned()
        })
        .collect();
    (report, asked)
}

async fn check(scenario: &str, replaced: impl IntoIterator<Item = (&'static str, Value)>) -> Value {
    check_with(scenario, replaced, McpToolsConfig::default())
        .await
        .0
        .unwrap()
}

fn fixture(scenario: &str, key: &str) -> Value {
    Scenario::load(scenario)
        .unwrap()
        .payload(key)
        .unwrap()
        .clone()
}

fn findings(report: &Value) -> &Vec<Value> {
    report["findings"].as_array().unwrap()
}

/// The one finding about `subject`.
fn finding<'a>(report: &'a Value, subject: &str) -> &'a Value {
    let found: Vec<&Value> = findings(report)
        .iter()
        .filter(|f| f["subject"].as_str().unwrap().contains(subject))
        .collect();
    assert_eq!(found.len(), 1, "findings about {subject}: {report:#}");
    found[0]
}

fn gaps(report: &Value) -> String {
    report["not_checked"].to_string()
}

fn log(content: &str) -> Value {
    json!({ "logFile": {
        "path": "/var/log/syslog", "content": content, "totalLines": 9, "startLine": 1
    }})
}

fn container(name: &str, state: &str, status: &str, auto_start: bool) -> Value {
    json!({ "id": format!("id-{name}"), "names": [format!("/{name}")],
        "state": state, "status": status, "autoStart": auto_start })
}

fn docker(containers: Vec<Value>) -> Value {
    json!({ "docker": { "containers": containers } })
}

const CABLE_LOG: &str = "\
Dec 28 02:11:04 Tower kernel: ata3.00: exception Emask 0x10 SAct 0x40 SErr 0x280100 action 0x6 frozen
Dec 28 02:11:04 Tower kernel: ata3: SError: { UnrecovData 10B8B BadCRC }
Dec 28 02:11:04 Tower kernel: ata3: hard resetting link
Dec 28 02:11:05 Tower kernel: I/O error, dev sdc, sector 1953525160 op 0x0:(READ) flags 0x0
Dec 28 02:11:05 Tower kernel: md: disk1 read error, sector=1953525096
";

#[tokio::test]
async fn a_healthy_server_has_no_problems_but_still_says_what_is_unknown() {
    let report = check("healthy", []).await;
    assert!(findings(&report).is_empty(), "{report:#}");
    let summary = report["summary"].as_str().unwrap();
    assert!(summary.starts_with("No problems found in what could be checked."));
    assert!(gaps(&report).contains("SMART status and details"));
    assert!(gaps(&report).contains("ZFS and Btrfs"));
    assert_eq!(report["checked"].as_array().unwrap().len(), 9);
}

#[tokio::test]
async fn a_degraded_server_lists_the_worst_first() {
    let report = check("degraded", []).await;
    let disk = finding(&report, "disk1 (sdc)");
    assert_eq!(disk["severity"], "critical");
    assert!(disk["problem"].as_str().unwrap().contains("disabled"));
    assert!(disk["evidence"].to_string().contains("1843 errors"));
    assert_eq!(finding(&report, "UPS")["severity"], "critical");
    finding(&report, "Unraid notifications");
    finding(&report, "Pool space");

    let rank = |f: &Value| match f["severity"].as_str().unwrap() {
        "critical" => 0,
        "warning" => 1,
        _ => 2,
    };
    let ranks: Vec<i32> = findings(&report).iter().map(rank).collect();
    assert!(ranks.is_sorted(), "{ranks:?}");
}

#[tokio::test]
async fn read_errors_with_link_resets_point_at_the_cable() {
    let quiet = fixture("healthy", "notifications");
    let report = check(
        "disk-failing",
        [("log_file", log(CABLE_LOG)), ("notifications", quiet)],
    )
    .await;
    let disk = finding(&report, "disk1 (sdc)");
    let cause = disk["likely_cause"].as_str().unwrap();
    assert!(cause.contains("Likely the cable"), "{cause}");
    assert!(disk["evidence"].to_string().contains("hard resetting link"));
}

#[tokio::test]
async fn a_smart_alert_keeps_the_disk_under_suspicion() {
    let report = check("disk-failing", [("log_file", log(CABLE_LOG))]).await;
    let disk = finding(&report, "disk1 (sdc)");
    let cause = disk["likely_cause"].as_str().unwrap();
    assert!(cause.contains("the disk or its cable"), "{cause}");
    assert!(
        disk["evidence"]
            .to_string()
            .contains("FAILING SMART status")
    );
}

#[tokio::test]
async fn a_crc_alert_points_at_the_cable_like_the_log_does() {
    let mut alerts = fixture("disk-failing", "notifications");
    alerts["notifications"]["warningsAndAlerts"][0]["subject"] =
        json!("Warning [TOWER] - udma crc error count is 12");
    let report = check(
        "disk-failing",
        [("log_file", log(CABLE_LOG)), ("notifications", alerts)],
    )
    .await;
    let cause = finding(&report, "disk1 (sdc)")["likely_cause"].to_string();
    assert!(cause.contains("Likely the cable"), "{cause}");
}

#[tokio::test]
async fn read_errors_with_unreadable_sectors_point_at_the_disk() {
    let text =
        "Dec 28 02:11:05 Tower kernel: critical medium error, dev sdc, sector 8 op 0x0:(READ)\n";
    let report = check("disk-failing", [("log_file", log(text))]).await;
    let cause = finding(&report, "disk1 (sdc)")["likely_cause"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(cause.contains("Likely the disk itself"), "{cause}");
}

#[tokio::test]
async fn no_cause_is_named_without_evidence_for_one() {
    let report = check("disk-failing", []).await;
    let disk = finding(&report, "disk1 (sdc)");
    assert!(disk.get("likely_cause").is_none(), "{disk:#}");
}

#[tokio::test]
async fn a_failed_source_is_named_and_the_rest_still_runs() {
    let report = check(
        "degraded",
        [("docker", Value::Null), ("log_file", Value::Null)],
    )
    .await;
    finding(&report, "disk1 (sdc)");
    assert!(gaps(&report).contains("containers"));
    assert!(gaps(&report).contains("syslog"));
    assert!(
        report["summary"]
            .as_str()
            .unwrap()
            .contains("checks that failed")
    );
}

#[tokio::test]
async fn a_failed_check_is_never_summed_up_as_fine() {
    let report = check("healthy", [("array", Value::Null)]).await;
    let summary = report["summary"].as_str().unwrap();
    assert!(
        summary.contains("can't say the server is fine"),
        "{summary}"
    );
}

#[tokio::test]
async fn when_nothing_can_be_read_it_is_an_error_not_a_clean_bill() {
    let state = state_with_upstream("http://127.0.0.1:1/graphql");
    let error = execute_tool(&state, "unraid", json!({ "action": "health_check" }))
        .await
        .unwrap_err();
    assert!(error.contains("upstream unreachable"), "{error}");
}

#[tokio::test]
async fn it_never_asks_for_what_can_wake_a_sleeping_disk() {
    for scenario in ["healthy", "degraded", "disk-failing", "parity-running"] {
        let (report, asked) = check_with(scenario, [], McpToolsConfig::default()).await;
        assert!(!asked.contains(&"disks".to_string()), "{asked:?}");
        let gaps = gaps(&report.unwrap());
        assert!(gaps.contains("SMART status") && gaps.contains("CPU and other"));
    }
}

#[tokio::test]
async fn denied_actions_are_not_read_through_the_health_check() {
    let tools = McpToolsConfig {
        disabled: vec!["log_file".into(), "docker".into()],
        ..McpToolsConfig::default()
    };
    let (report, asked) = check_with("healthy", [], tools).await;
    assert!(!asked.contains(&"log_file".to_string()));
    assert!(!asked.contains(&"docker".to_string()));
    assert!(gaps(&report.unwrap()).contains("turn off log_file"));
}

#[tokio::test]
async fn an_allowlist_with_only_the_health_check_runs_all_of_it() {
    let tools = McpToolsConfig {
        enabled: vec!["health_check".into()],
        ..McpToolsConfig::default()
    };
    let (_, asked) = check_with("healthy", [], tools).await;
    assert_eq!(asked.len(), 10, "{asked:?}");
}

#[tokio::test]
async fn containers_are_judged_by_exit_code_and_autostart() {
    let report = check(
        "healthy",
        [(
            "docker",
            docker(vec![
                container("crashed", "EXITED", "Exited (1) 2 hours ago", true),
                container("stopped", "EXITED", "Exited (0) 2 hours ago", true),
                container("looping", "RUNNING", "Restarting (1) 5 seconds ago", true),
                container("sick", "RUNNING", "Up 3 days (unhealthy)", true),
                container("fine", "RUNNING", "Up 3 days (healthy)", true),
                container("parked", "EXITED", "Exited (0) 3 weeks ago", false),
                container("oldcrash", "EXITED", "Exited (2) 3 weeks ago", false),
            ]),
        )],
    )
    .await;
    assert_eq!(finding(&report, "crashed")["severity"], "warning");
    assert_eq!(finding(&report, "crashed")["id"], "id-crashed");
    assert_eq!(finding(&report, "stopped")["severity"], "info");
    assert!(
        finding(&report, "looping")["problem"]
            .to_string()
            .contains("restarting")
    );
    assert!(
        finding(&report, "sick")["problem"]
            .to_string()
            .contains("health test")
    );
    assert!(
        finding(&report, "Stopped containers")["evidence"]
            .to_string()
            .contains("oldcrash")
    );
    let text = report.to_string();
    assert!(
        !text.contains("parked") && !text.contains("\"fine\""),
        "{report:#}"
    );
}

#[tokio::test]
async fn a_killed_container_is_tied_to_memory_only_with_a_log_line() {
    let killed = || {
        docker(vec![container(
            "plex",
            "EXITED",
            "Exited (137) 9 hours ago",
            true,
        )])
    };
    let without = check("healthy", [("docker", killed())]).await;
    assert!(
        !finding(&without, "plex")["likely_cause"]
            .to_string()
            .contains("run out of memory")
    );

    let line = "Dec 28 03:00:02 Tower kernel: Memory cgroup out of memory: Killed process 991 (Plex Media Serv) total-vm:1kB\n";
    let with = check("healthy", [("docker", killed()), ("log_file", log(line))]).await;
    let plex = finding(&with, "plex");
    assert!(
        plex["likely_cause"]
            .to_string()
            .contains("May have run out of memory")
    );
    assert!(plex["evidence"].to_string().contains("Plex Media Serv"));
}

#[tokio::test]
async fn a_container_that_never_started_is_a_warning() {
    let created = docker(vec![container("new", "EXITED", "Created", true)]);
    let report = check("healthy", [("docker", created)]).await;
    let new = finding(&report, "new");
    assert_eq!(new["severity"], "warning");
    assert!(new["next_step"].to_string().contains("port"));
}

#[tokio::test]
async fn docker_and_ups_that_are_off_are_gaps_not_problems() {
    let (report, asked) = check_with(
        "healthy",
        [
            ("docker", json!({ "docker": null })),
            (
                "ups_config",
                json!({ "upsConfiguration": { "service": "disable" } }),
            ),
        ],
        McpToolsConfig::default(),
    )
    .await;
    let report = report.unwrap();
    assert!(findings(&report).is_empty(), "{report:#}");
    assert!(!asked.contains(&"ups".to_string()));
    assert!(gaps(&report).contains("Docker is off"));
    assert!(gaps(&report).contains("UPS monitoring is off"));
    assert!(!report["checked"].to_string().contains("containers"));
}

#[tokio::test]
async fn unmounted_disks_warn_against_formatting() {
    let array = array_with(|a| a["disks"][1]["fsSize"] = json!(0));
    let report = check("healthy", [("array", array)]).await;
    let unmounted = finding(&report, "Unmounted disks");
    assert_eq!(unmounted["severity"], "critical");
    assert!(unmounted["evidence"].to_string().contains("disk2"));
    assert!(
        unmounted["next_step"]
            .to_string()
            .contains("only if it's new")
    );
}

#[tokio::test]
async fn an_old_answer_about_unmountable_disks_is_not_believed() {
    // Unraid's API can keep serving `vars` from before the disks were formatted.
    let vars = json!({ "vars": { "fsNumUnmountable": 2, "fsUnmountableMask": "1,2", "configValid": true } });
    let report = check("healthy", [("vars", vars.clone())]).await;
    assert!(findings(&report).is_empty(), "{report:#}");
    assert!(gaps(&report).contains("counts 2"), "{report:#}");

    let none_mounted = || {
        array_with(|a| {
            for disk in a["disks"].as_array_mut().unwrap() {
                disk["fsSize"] = json!(0);
            }
        })
    };
    let report = check("healthy", [("vars", vars), ("array", none_mounted())]).await;
    assert_eq!(finding(&report, "Unmounted disks")["severity"], "critical");
    // Maintenance mode looks the same, except that `vars` names no disk.
    let report = check("healthy", [("array", none_mounted())]).await;
    let array = finding(&report, "Array");
    assert_eq!(array["severity"], "info");
    assert!(array["problem"].to_string().contains("maintenance mode"));
}

#[tokio::test]
async fn a_pool_that_is_not_mounted_is_found() {
    // As on Unraid 7.3.2, where `cache` is slot 30.
    let vars = json!({ "vars": { "fsNumUnmountable": 1, "fsUnmountableMask": "30", "configValid": true } });
    let array = |name: &str| {
        array_with(|a| {
            a["caches"][0]["idx"] = json!(30);
            a["caches"][0]["name"] = json!(name);
            a["caches"][0]["fsSize"] = json!(0);
        })
    };
    let report = check("healthy", [("array", array("cache2")), ("vars", vars)]).await;
    assert!(
        finding(&report, "Unmounted disks")
            .to_string()
            .contains("cache2")
    );
    // Without a word from `vars`, only the pool's first disk says something.
    let report = check("healthy", [("array", array("cache"))]).await;
    finding(&report, "Unmounted disks");
    let report = check("healthy", [("array", array("cache2"))]).await;
    assert!(findings(&report).is_empty(), "{report:#}");
}

#[tokio::test]
async fn docker_is_not_a_failed_check_while_the_array_is_stopped() {
    let array = array_with(|a| {
        a["state"] = json!("STOPPED");
        a["disks"] = json!([]);
    });
    let report = check("healthy", [("array", array), ("docker", Value::Null)]).await;
    assert!(gaps(&report).contains("while the array is stopped"));
    assert!(
        !report["summary"].to_string().contains("failed"),
        "{report:#}"
    );
}

#[tokio::test]
async fn an_old_array_state_is_not_believed_over_mounted_disks() {
    let array = array_with(|a| a["state"] = json!("STOPPED"));
    assert!(findings(&check("healthy", [("array", array)]).await).is_empty());
    let array = array_with(|a| {
        a["state"] = json!("STOPPED");
        for disk in a["disks"].as_array_mut().unwrap() {
            disk["fsSize"] = json!(0);
        }
    });
    let report = check("healthy", [("array", array)]).await;
    assert!(
        finding(&report, "Array")["problem"]
            .to_string()
            .contains("stopped")
    );
}

/// Unraid 7.3.2's own words, from a test server whose second disk was gone.
fn dead_disk_alert(name: &str) -> Value {
    let mut alerts = fixture("disk-failing", "notifications");
    let alert = &mut alerts["notifications"]["warningsAndAlerts"][0];
    alert["title"] = json!(format!("Unraid {name} error"));
    alert["subject"] = json!(format!("Alert [TOWER] - {name} in error state (disk dsbl)"));
    alert["description"] = json!("No device identification ()");
    alerts["notifications"]["warningsAndAlerts"]
        .as_array_mut()
        .unwrap()
        .truncate(1);
    alerts
}

#[tokio::test]
async fn a_dead_disk_that_the_api_leaves_out_is_found_by_its_alert() {
    let without = |list: &'static str| {
        array_with(move |a| {
            a[list].as_array_mut().unwrap().pop();
        })
    };
    let report = check(
        "healthy",
        [
            ("array", without("disks")),
            ("notifications", dead_disk_alert("Disk 2")),
        ],
    )
    .await;
    assert_eq!(finding(&report, "Disk 2")["severity"], "critical");
    let report = check(
        "healthy",
        [
            ("array", without("parities")),
            ("notifications", dead_disk_alert("Parity")),
        ],
    )
    .await;
    let parity: Vec<&Value> = findings(&report)
        .iter()
        .filter(|f| f["subject"] == "Parity")
        .collect();
    assert_eq!(parity.len(), 1, "{report:#}");
    assert_eq!(parity[0]["severity"], "critical");
    // The state on a real server that was started with its parity disk gone.
    let array = array_with(|a| {
        a["state"] = json!("DISABLE_DISK");
        a["parities"] = json!([]);
        for disk in a["disks"].as_array_mut().unwrap() {
            disk["fsSize"] = json!(0);
        }
    });
    let report = check("healthy", [("array", array)]).await;
    assert_eq!(finding(&report, "Array")["severity"], "critical");
    assert!(!report.to_string().contains("has no parity disk, so"));
    // An old alert about a disk that is back is only an unread alert.
    let report = check("healthy", [("notifications", dead_disk_alert("Disk 2"))]).await;
    assert_eq!(findings(&report).len(), 1, "{report:#}");
    assert!(gaps(&report).contains("no longer detects"));
}

#[tokio::test]
async fn parity_errors_in_the_log_count_when_there_is_no_history() {
    let text = "Dec 28 19:09:48 Tower kernel: md: recovery thread: P incorrect, sector=6144512\n";
    let report = check(
        "healthy",
        [("parity_history", Value::Null), ("log_file", log(text))],
    )
    .await;
    assert_eq!(finding(&report, "Parity")["severity"], "warning");
    assert!(gaps(&report).contains("no record of a finished check"));
    assert!(
        !report["summary"].to_string().contains("failed"),
        "{report:#}"
    );
}

#[tokio::test]
async fn errors_of_a_check_that_has_not_finished_count() {
    let entry = |date: &str, status: &str, errors: i32| {
        json!({ "date": date, "duration": 1, "speed": "1", "status": status, "errors": errors,
                "progress": 100, "correcting": false, "paused": false, "running": false })
    };
    let clean = entry("2026-05-01T04:00:00Z", "COMPLETED", 0);
    let history = |all: Vec<Value>| json!({ "parityHistory": all });
    let text = "Dec 28 19:09:48 Tower kernel: md: recovery thread: P incorrect, sector=6144512\n";
    let report = check(
        "healthy",
        [
            ("parity_history", history(vec![clean.clone()])),
            ("log_file", log(text)),
        ],
    )
    .await;
    let parity = finding(&report, "Parity");
    assert!(
        parity["problem"].to_string().contains("syslog"),
        "{parity:#}"
    );

    let stopped = entry("2026-06-01T04:00:00Z", "CANCELLED", 500);
    let all = history(vec![stopped, clean]);
    let report = check("healthy", [("parity_history", all)]).await;
    assert_eq!(finding(&report, "Parity")["severity"], "warning");

    let stopped = history(vec![entry("2026-06-01T04:00:00Z", "CANCELLED", 0)]);
    let report = check("healthy", [("parity_history", stopped)]).await;
    assert_eq!(finding(&report, "Parity")["severity"], "info");
}

#[tokio::test]
async fn a_full_boot_drive_and_an_alert_about_a_disk_that_is_there() {
    let array = array_with(|a| a["boot"]["fsFree"] = json!("900000"));
    let alerts = ("notifications", dead_disk_alert("Parity disk"));
    let report = check("healthy", [("array", array), alerts]).await;
    assert_eq!(finding(&report, "Boot drive space")["severity"], "warning");
    assert!(
        !report.to_string().contains("no longer lists it"),
        "{report:#}"
    );
}

#[tokio::test]
async fn a_server_without_a_ups_has_no_failed_check() {
    let report = check(
        "healthy",
        [
            ("ups", Value::Null),
            (
                "ups_config",
                json!({ "upsConfiguration": { "service": null } }),
            ),
        ],
    )
    .await;
    assert!(gaps(&report).contains("no UPS is set up"));
    assert!(
        !report["summary"].to_string().contains("failed"),
        "{report:#}"
    );
}

#[tokio::test]
async fn parity_uses_the_newest_check_whatever_the_order() {
    let check_on = |date: &str, errors: i32| json!({ "date": date, "status": "COMPLETED", "errors": errors, "progress": 100, "running": false, "correcting": true });
    let fixed = json!({ "parityHistory": [check_on("2026-05-01T04:00:00Z", 12), check_on("2026-06-01T04:00:00Z", 0)] });
    let report = check("healthy", [("parity_history", fixed)]).await;
    assert!(findings(&report).is_empty());
    // The newer one can also be a rebuild, which proves nothing.
    assert!(
        gaps(&report).contains("earlier parity errors"),
        "{report:#}"
    );
    let twice = json!({ "parityHistory": [check_on("2026-05-01T04:00:00Z", 12), check_on("2026-06-01T04:00:00Z", 3)] });
    let report = check("healthy", [("parity_history", twice)]).await;
    assert!(
        finding(&report, "Parity")["likely_cause"]
            .to_string()
            .contains("Likely hardware")
    );
}

#[tokio::test]
async fn a_paused_check_with_errors_is_reported_once() {
    let paused = json!({ "date": "2026-06-01T04:00:00Z", "duration": 1, "speed": "1",
        "status": "PAUSED", "errors": 5, "progress": 40, "correcting": false, "paused": true,
        "running": false });
    let array = array_with(|a| a["parityCheckStatus"] = paused.clone());
    let report = check("healthy", [("array", array.clone())]).await;
    let parity = finding(&report, "Parity");
    assert_eq!(parity["severity"], "warning");
    assert!(
        parity["problem"].to_string().contains("paused"),
        "{parity:#}"
    );
    assert!(parity["evidence"].to_string().contains("5 errors at 40%"));

    let history = json!({ "parityHistory": [paused.clone()] });
    let report = check("healthy", [("array", array), ("parity_history", history)]).await;
    let all = findings(&report);
    let warnings = all
        .iter()
        .filter(|finding| finding["severity"] == "warning");
    assert_eq!(warnings.count(), 1, "{report:#}");

    let unknown = array_with(|a| {
        a["parityCheckStatus"] = paused.clone();
        a["parityCheckStatus"]["errors"] = Value::Null;
    });
    let report = check("healthy", [("array", unknown)]).await;
    assert!(gaps(&report).contains("current parity check"), "{report:#}");
}

#[tokio::test]
async fn a_stopped_check_with_errors_is_reported_without_a_history() {
    let stopped = json!({ "date": "2026-06-01T04:00:00Z", "duration": 1, "speed": "1",
        "status": "CANCELLED", "errors": 5, "progress": 40, "correcting": false, "paused": false,
        "running": false });
    let array = array_with(|a| a["parityCheckStatus"] = stopped.clone());
    for history in [json!([]), json!([stopped])] {
        let history = json!({ "parityHistory": history });
        let replaced = [("array", array.clone()), ("parity_history", history)];
        let report = check("healthy", replaced).await;
        let all = findings(&report);
        let warnings = all
            .iter()
            .filter(|finding| finding["severity"] == "warning");
        assert_eq!(warnings.count(), 1, "{report:#}");
    }
}

#[tokio::test]
async fn unknown_free_space_is_a_gap_and_not_a_full_disk() {
    let array = array_with(|a| {
        a["disks"][0]["fsFree"] = Value::Null;
        a["caches"][0]["fsFree"] = Value::Null;
        a["boot"]["fsFree"] = Value::Null;
    });
    let report = check("healthy", [("array", array)]).await;
    assert!(findings(&report).is_empty(), "{report:#}");
    let gaps = gaps(&report);
    assert!(gaps.contains("free space of some disks") && gaps.contains("the boot drive"));
}

#[tokio::test]
async fn a_disks_own_space_limit_wins() {
    let mut array = fixture("healthy", "array");
    array["array"]["caches"][0]["fsFree"] = json!(50_000_000);
    let full = check("healthy", [("array", array.clone())]).await;
    assert_eq!(finding(&full, "Pool space")["severity"], "warning");
    array["array"]["caches"][0]["critical"] = json!(0);
    array["array"]["caches"][0]["warning"] = json!(0);
    let allowed = check("healthy", [("array", array)]).await;
    assert!(findings(&allowed).is_empty(), "{allowed:#}");
}

#[tokio::test]
async fn a_huge_server_still_returns_whole_json() {
    let many = (0..400)
        .map(|n| {
            container(
                &format!("app-{n}-{}", "x".repeat(300)),
                "EXITED",
                "Exited (1) 1 hour ago",
                true,
            )
        })
        .collect();
    let report = check("degraded", [("docker", docker(many))]).await;
    assert!(report["findings_left_out"].as_u64().unwrap() > 300);
    assert!(serde_json::to_string_pretty(&report).unwrap().len() < 40_000);
    finding(&report, "disk1 (sdc)");
}

// ── false alarms and wrong causes ────────────────────────────────────────────

/// An array like the healthy one, with `change` applied.
fn array_with(change: impl FnOnce(&mut Value)) -> Value {
    let mut array = fixture("healthy", "array");
    change(&mut array["array"]);
    array
}

#[tokio::test]
async fn an_empty_parity_slot_is_not_a_failed_disk() {
    let empty = json!({ "name": "parity", "device": "", "status": "DISK_NP_DSBL",
        "idx": 0, "rotational": null, "temp": null, "numErrors": 0, "fsSize": null, "fsFree": null,
        "warning": null, "critical": null, "isSpinning": null });
    let array = array_with(|a| a["parities"] = json!([empty]));
    let history = ("parity_history", Value::Null);
    let report = check("healthy", [("array", array), history]).await;
    // With no parity disk, a history that can't be read is no failed check.
    assert!(
        !report["summary"].to_string().contains("failed"),
        "{report:#}"
    );
    let parity = finding(&report, "Parity");
    assert_eq!(parity["severity"], "info");
    assert!(parity["problem"].to_string().contains("no parity disk"));
    assert_eq!(findings(&report).len(), 1, "{report:#}");
}

#[tokio::test]
async fn a_missing_data_disk_is_still_critical() {
    let array = array_with(|a| a["disks"][0]["status"] = json!("DISK_NP_DSBL"));
    let report = check("healthy", [("array", array)]).await;
    assert_eq!(finding(&report, "disk1")["severity"], "critical");
}

#[tokio::test]
async fn values_the_api_left_out_are_gaps() {
    let array = array_with(|a| a["disks"][1]["status"] = Value::Null);
    let vars = json!({ "vars": { "fsNumUnmountable": null, "fsUnmountableMask": null, "configValid": null } });
    let metrics = json!({ "metrics": { "memory": null } });
    let report = check(
        "healthy",
        [("array", array), ("vars", vars), ("metrics", metrics)],
    )
    .await;
    let gaps = gaps(&report);
    for gap in [
        "status or error count of some disks",
        "disk2",
        "whether any disk can't be mounted",
        "\"memory\"",
    ] {
        assert!(gaps.contains(gap), "{gap}: {gaps}");
    }
}

#[tokio::test]
async fn a_check_that_read_nothing_never_says_no_problems() {
    let tools = McpToolsConfig {
        disabled: [
            "array",
            "parity_history",
            "display",
            "vars",
            "metrics",
            "notifications",
            "docker",
            "ups",
            "ups_config",
            "log_file",
        ]
        .map(String::from)
        .to_vec(),
        ..McpToolsConfig::default()
    };
    let (report, asked) = check_with("healthy", [], tools).await;
    assert!(asked.is_empty(), "{asked:?}");
    let summary = report.unwrap()["summary"].to_string();
    assert!(summary.contains("Nothing could be checked"), "{summary}");
}

#[tokio::test]
async fn repeated_parity_errors_mean_hardware_only_after_a_correcting_check() {
    let history = |correcting: bool| {
        let check_on = |date: &str| {
            json!({ "date": date, "status": "COMPLETED", "errors": 12,
            "progress": 100, "running": false, "correcting": correcting })
        };
        json!({ "parityHistory": [check_on("2026-05-01T04:00:00Z"), check_on("2026-06-01T04:00:00Z")] })
    };
    let report = check("healthy", [("parity_history", history(false))]).await;
    let parity = finding(&report, "Parity");
    assert!(parity.get("likely_cause").is_none(), "{parity:#}");

    let shutdown = log("Jun  1 03:00:02 Tower emhttpd: unclean shutdown detected\n");
    let report = check(
        "healthy",
        [("parity_history", history(true)), ("log_file", shutdown)],
    )
    .await;
    let parity = finding(&report, "Parity");
    assert!(
        parity["likely_cause"]
            .to_string()
            .contains("unclean shutdown"),
        "{parity:#}"
    );
}

#[tokio::test]
async fn a_container_nobody_expects_to_run_is_not_blamed_on_memory() {
    let line =
        "Dec 28 03:00:02 Tower kernel: Out of memory: Killed process 991 (java) total-vm:1kB\n";
    let parked = docker(vec![container(
        "parked",
        "EXITED",
        "Exited (137) 3 weeks ago",
        false,
    )]);
    let report = check("healthy", [("docker", parked), ("log_file", log(line))]).await;
    assert!(!report.to_string().contains("parked"), "{report:#}");
}

#[tokio::test]
async fn wording_never_leans_on_a_log_that_was_not_read() {
    let killed = docker(vec![container(
        "plex",
        "EXITED",
        "Exited (137) 9 hours ago",
        true,
    )]);
    let report = check(
        "disk-failing",
        [("docker", killed), ("log_file", Value::Null)],
    )
    .await;
    assert!(
        !report["findings"]
            .to_string()
            .contains("syslog that was read"),
        "{report:#}"
    );
}

#[tokio::test]
async fn only_the_boot_drive_is_called_the_boot_drive() {
    let line = "Dec 28 03:00:02 Tower kernel: FAT-fs (sdx1): error, fat_get_cluster: invalid cluster chain\n";
    let other = check("healthy", [("log_file", log(line))]).await;
    assert_eq!(finding(&other, "sdx (FAT drive)")["severity"], "warning");
    let boot = check(
        "healthy",
        [("log_file", log(&line.replace("sdx1", "sda1")))],
    )
    .await;
    assert_eq!(finding(&boot, "Boot drive (sda)")["severity"], "critical");
}

#[tokio::test]
async fn errors_from_before_a_disk_was_reconnected_name_no_cause() {
    let text =
        format!("{CABLE_LOG}Dec 28 09:00:00 Tower kernel: sd 2:0:0:0: [sdc] Attached SCSI disk\n");
    let report = check("disk-failing", [("log_file", log(&text))]).await;
    let disk = finding(&report, "disk1 (sdc)");
    assert!(disk.get("likely_cause").is_none(), "{disk:#}");
    assert!(disk["next_step"].to_string().contains("earlier one"));
}

#[tokio::test]
async fn the_hottest_disks_survive_a_cut_in_evidence() {
    let array = array_with(|a| {
        let disk = a["disks"][0].clone();
        a["disks"] = (1..=20)
            .map(|n| {
                let mut disk = disk.clone();
                disk["name"] = json!(format!("disk{n}"));
                disk["device"] = json!(format!("sd{}", (b'b' + n) as char));
                disk["temp"] = json!(if n == 20 { 60 } else { 48 });
                disk
            })
            .collect();
    });
    let report = check("healthy", [("array", array)]).await;
    let hot = finding(&report, "Disk temperature");
    assert_eq!(hot["severity"], "critical");
    assert!(
        hot["evidence"][0].to_string().contains("disk20 "),
        "{hot:#}"
    );
}

#[tokio::test]
async fn unread_older_log_lines_are_a_gap() {
    let mut syslog = log(CABLE_LOG);
    syslog["logFile"]["totalLines"] = json!(6);
    let report = check("disk-failing", [("log_file", syslog)]).await;
    assert!(gaps(&report).contains("only the newest 5 of 6 lines"));
}

#[tokio::test]
async fn parity_is_never_corrected_while_a_disk_is_in_trouble() {
    let check_on = |date: &str| {
        json!({ "date": date, "status": "COMPLETED", "errors": 12,
        "progress": 100, "running": null, "correcting": null })
    };
    let history = json!({ "parityHistory": [check_on("2026-06-01T04:00:00Z")] });
    let text =
        "Dec 28 02:11:05 Tower kernel: critical medium error, dev sdc, sector 8 op 0x0:(READ)\n";
    let report = check(
        "disk-failing",
        [("parity_history", history), ("log_file", log(text))],
    )
    .await;
    let next = finding(&report, "Parity")["next_step"].to_string();
    assert!(
        next.contains("don't run a check that corrects errors"),
        "{next}"
    );
}

#[tokio::test]
async fn a_running_parity_check_is_known_by_its_status() {
    let array = array_with(|a| {
        a["parityCheckStatus"]["status"] = json!("RUNNING");
        a["parityCheckStatus"]["running"] = Value::Null;
        a["disks"][0]["temp"] = json!(47);
    });
    let report = check("healthy", [("array", array)]).await;
    let cause = finding(&report, "Disk temperature")["likely_cause"].to_string();
    assert!(cause.contains("parity check"), "{cause}");
}

#[tokio::test]
async fn a_reset_without_corrupted_data_blames_neither_disk_nor_cable_alone() {
    let text = "\
Dec 28 02:11:04 Tower kernel: ata3.00: exception Emask 0x0 SAct 0x40 SErr 0x0 action 0x6 frozen
Dec 28 02:11:04 Tower kernel: ata3: hard resetting link
Dec 28 02:11:05 Tower kernel: I/O error, dev sdc, sector 8 op 0x0:(READ) flags 0x0
";
    let quiet = fixture("healthy", "notifications");
    let report = check(
        "disk-failing",
        [("log_file", log(text)), ("notifications", quiet)],
    )
    .await;
    let cause = finding(&report, "disk1 (sdc)")["likely_cause"].to_string();
    assert!(cause.contains("or the disk itself"), "{cause}");
}

#[tokio::test]
async fn newer_kernel_messages_are_understood() {
    for (line, subject) in [
        (
            "CPU3: Core temperature is above threshold, cpu clock is throttled (total events = 1)",
            "CPU temperature",
        ),
        (
            "device offline error, dev nvme0n1, sector 8 op 0x0:(READ) flags 0x0",
            "nvme0n1",
        ),
        (
            "critical target error, dev nvme0n1, sector 8 op 0x0:(READ) flags 0x0",
            "nvme0n1",
        ),
        (
            "BTRFS: error (device loop2: state A) in __btrfs_free_extent:3000: errno=-28 No space left",
            "loop2",
        ),
        (
            "watchdog: BUG: soft lockup - CPU#1 stuck for 26s! [kworker/1:1:123]",
            "Kernel",
        ),
    ] {
        let text = format!("Dec 28 02:11:04 Tower kernel: {line}\n");
        let report = check("healthy", [("log_file", log(&text))]).await;
        assert!(
            report["findings"].to_string().contains(subject),
            "{line}: {report:#}"
        );
    }
    let refused = "Dec 28 02:11:04 Tower kernel: critical target error, dev sdb, sector 8 op 0x3:(DISCARD) flags 0x800\n";
    assert!(findings(&check("healthy", [("log_file", log(refused))]).await).is_empty());
}

/// The skill evals answer `health_check` from a file, so it has to say what the
/// server says. Run with `UPDATE_EVAL_REPLIES=1` to write it again.
#[tokio::test]
async fn the_skill_evals_have_this_servers_reports() {
    let mut reports = serde_json::Map::new();
    for scenario in ["healthy", "degraded", "disk-failing", "parity-running"] {
        reports.insert(scenario.into(), check(scenario, []).await);
    }
    let quiet = fixture("healthy", "notifications");
    let mut syslog = log(CABLE_LOG);
    syslog["logFile"]["totalLines"] = json!(5);
    let cable = check(
        "disk-failing",
        [("log_file", syslog), ("notifications", quiet)],
    )
    .await;
    reports.insert("cable-fault".into(), cable);
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/evals/skill/replies/health_check.json"
    );
    if std::env::var_os("UPDATE_EVAL_REPLIES").is_some() {
        let text = serde_json::to_string_pretty(&reports).unwrap();
        std::fs::write(path, text + "\n").unwrap();
    }
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(saved, Value::Object(reports));
}
