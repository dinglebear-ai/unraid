//! `upgrade_check` through the real dispatch, with Unraid's API, its release
//! list and the app feed served locally.

use serde_json::{Value, json};
use unraid_rmcp::testing::{execute_tool, state_with_public_data};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_string_contains, method, path},
};

async fn unraid(version: &str) -> MockServer {
    let server = MockServer::start().await;
    let healthy: Value =
        serde_json::from_str(include_str!("fixtures/scenarios/healthy.json")).unwrap();
    let mut info = healthy["info"].clone();
    info["info"]["versions"]["core"]["unraid"] = json!(version);
    let mut array = healthy["array"].clone();
    array["array"]["disks"][0]["status"] = json!("DISK_DSBL");
    array["array"]["disks"][0]["name"] = json!("disk1");
    array["array"]["disks"][1]["fsType"] = json!("luks:reiserfs");
    let plugins = json!({"installedUnraidPlugins":
        ["gui.search.plg", "nut.plg", "old.plg", "forked.plg", "themes.plg", "quiet.plg"]});
    for (field, data) in [
        ("installedUnraidPlugins", plugins),
        ("parities", array),
        ("versions", info),
    ] {
        Mock::given(method("POST"))
            .and(body_string_contains(field))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": data })))
            .mount(&server)
            .await;
    }
    server
}

async fn public() -> MockServer {
    let server = MockServer::start().await;
    let release = |version: &str| {
        json!({"version": version, "date": "2026-11-20", "changelog": format!("{}/notes/{version}", server.uri()),
               "changelog_pretty": format!("https://docs.example/{version}")})
    };
    let plugin = |file: &str, more: Value| {
        let mut app = json!({"Name": format!("The {file}"), "Repo": "x", "Plugin": true,
                             "Repository": format!("https://x/{file}.plg")});
        app.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        app
    };
    let elsewhere = json!({"version": "7.3.1", "changelog": "http://127.0.0.1:1/notes"});
    for (at, body) in [
        (
            "/json",
            json!([
                release("7.3.0"),
                release("7.4.1"),
                elsewhere,
                release("7.2.0")
            ])
            .to_string(),
        ),
        (
            "/feed",
            json!({"applist": [
                plugin("old", json!({"MaxVer": "7.3.9"})),
                plugin("forked", json!({"Deprecated": true})),
                plugin("forked", json!({})),
                plugin("quiet", json!({"MaxVer": "7.99.99"})),
            ]})
            .to_string(),
        ),
        (
            "/webgui/7.4.1/etc/rc.d/rc.local",
            "OBSOLETE=\"gui.search\"\nobsolete \"nut\" \"2022.03.20\"\n".to_owned(),
        ),
        (
            "/notes/7.4.1",
            "## Known issues\n\n* Some UPSes fail.\n".to_owned(),
        ),
        (
            "/notes/7.3.0",
            "## Changes\n\n* The themes plugin looks odd.\n".to_owned(),
        ),
        (
            "/notes/7.2.0",
            "## Known issues\n\n* Already installed.\n".to_owned(),
        ),
    ] {
        Mock::given(method("GET"))
            .and(path(at))
            .respond_with(ResponseTemplate::new(200).set_body_string(body))
            .mount(&server)
            .await;
    }
    server
}

async fn check(from: &str, args: Value) -> Result<Value, String> {
    let (unraid, public) = (unraid(from).await, public().await);
    let state = state_with_public_data(&format!("{}/graphql", unraid.uri()), &public.uri());
    let mut args = args;
    args["action"] = json!("upgrade_check");
    execute_tool(&state, "unraid", args).await
}

fn names(list: &Value) -> Vec<&str> {
    let plugin = |about: &'_ Value| about["plugin"].as_str().map(str::len);
    list.as_array()
        .unwrap()
        .iter()
        .map(|about| match plugin(about) {
            Some(_) => about["plugin"].as_str().unwrap(),
            None => about.as_str().unwrap(),
        })
        .collect()
}

#[tokio::test]
async fn sorts_plugins_by_how_sure_it_is_and_names_the_rest() {
    let report = check("7.2.0", json!({})).await.unwrap();
    assert_eq!(report["target"], "7.4.1");
    assert_eq!(names(&report["certain"]), ["gui.search"]);
    assert_eq!(names(&report["strong"]), ["old"]);
    // One of the forks isn't deprecated, and a limit that allows it says nothing.
    assert_eq!(names(&report["likely"]), ["nut", "forked", "themes"]);
    assert_eq!(names(&report["no_information"]), ["quiet"]);
    let known = report["known_issues"].as_array().unwrap();
    assert_eq!(known.len(), 1, "{known:?}");
    assert_eq!(known[0]["link"], "https://docs.example/7.4.1");
    let advice = report["before_you_upgrade"].to_string();
    assert!(advice.contains("disk1 (disabled)"), "{advice}");
    assert!(advice.contains("ReiserFS"), "{advice}");
    let gaps = report["not_checked"].to_string();
    // Notes on another site aren't fetched, and no helper is in reach here.
    assert!(gaps.contains("7.3.1"), "{gaps}");
    assert!(gaps.contains("signed-in caller"), "{gaps}");
}

#[tokio::test]
async fn only_a_newer_release_that_unraid_lists_is_compared() {
    let report = check("7.2.0", json!({"version": "7.3.0"})).await.unwrap();
    assert_eq!(report["target"], "7.3.0");
    // That version's script isn't there, which is a gap and not good news.
    assert!(report["certain"].as_array().unwrap().is_empty());
    assert!(report["not_checked"].to_string().contains("start-up"));

    for version in ["../../evil", "9.9.9", "7.2.0"] {
        let error = check("7.2.0", json!({ "version": version })).await;
        assert!(error.is_err(), "{version}: {error:?}");
    }
    let error = check("7.4.1", json!({})).await.unwrap_err();
    assert!(error.contains("isn't newer"), "{error}");
}
