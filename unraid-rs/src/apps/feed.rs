//! Reads the feed into a small index.
//!
//! Templates are written by hand by thousands of people, so any field can be
//! missing or have an odd type. One bad entry must not lose the rest.

use std::collections::{HashMap, HashSet};

use chrono::DateTime;
use serde::de::{Deserialize, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize as DeriveDeserialize, Serialize};
use serde_json::value::RawValue;

use super::FeedError;

/// Longest description kept, in characters. It's searched and shown in part.
const MAX_OVERVIEW: usize = 1_000;
const MAX_SHORT: usize = 300;
const MAX_CATEGORY: usize = 60;
const MAX_CATEGORIES: usize = 10;
/// About ten times the feed's size at the end of 2026.
const MAX_APPS: usize = 50_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Docker,
    Plugin,
}

impl Kind {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "docker" => Some(Self::Docker),
            "plugin" => Some(Self::Plugin),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct App {
    pub name: String,
    /// Who publishes the template, as shown.
    pub publisher: String,
    /// The same as the feed has it, which tells look-alike publishers apart.
    pub repo: String,
    pub kind: Kind,
    /// Docker image, or the address of a plugin's `.plg` file.
    pub repository: String,
    pub overview: String,
    pub search_terms: String,
    pub categories: Vec<String>,
    pub downloads: Option<u64>,
    pub stars: Option<u64>,
    pub official: bool,
    pub beta: bool,
    pub privileged: bool,
    pub blacklisted: bool,
    /// Community Applications keeps it out of its own list.
    pub hidden: bool,
    pub deprecated: bool,
    /// Deprecated only on Unraid versions after this one.
    pub deprecated_after: String,
    pub min_version: String,
    pub max_version: String,
    pub requires: String,
    pub comment: String,
    pub moderator_comment: String,
    pub project: String,
    pub support: String,
    pub template_url: String,
}

#[derive(Debug)]
pub(super) struct Feed {
    pub apps: Vec<App>,
    pub updated: Option<String>,
}

/// Any JSON value, kept only if it's a string, number or boolean.
#[derive(Default)]
struct Text(String);

impl<'de> Deserialize<'de> for Text {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct AnyValue;
        impl<'de> Visitor<'de> for AnyValue {
            type Value = Text;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("any value")
            }
            fn visit_str<E>(self, v: &str) -> Result<Text, E> {
                Ok(Text(v.to_string()))
            }
            fn visit_bool<E>(self, v: bool) -> Result<Text, E> {
                Ok(Text(v.to_string()))
            }
            fn visit_i64<E>(self, v: i64) -> Result<Text, E> {
                Ok(Text(v.to_string()))
            }
            fn visit_u64<E>(self, v: u64) -> Result<Text, E> {
                Ok(Text(v.to_string()))
            }
            fn visit_f64<E>(self, v: f64) -> Result<Text, E> {
                Ok(Text(v.to_string()))
            }
            fn visit_unit<E>(self) -> Result<Text, E> {
                Ok(Text::default())
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Text, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(Text::default())
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Text, A::Error> {
                while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                Ok(Text::default())
            }
        }
        deserializer.deserialize_any(AnyValue)
    }
}

impl Text {
    fn is_true(&self) -> bool {
        self.0.trim().eq_ignore_ascii_case("true")
    }

    fn number(&self) -> Option<u64> {
        self.0.trim().parse().ok()
    }
}

/// A list of strings, or nothing if it isn't a list.
#[derive(Default)]
struct List(Vec<String>);

impl<'de> Deserialize<'de> for List {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct AnyList;
        impl<'de> Visitor<'de> for AnyList {
            type Value = List;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("any value")
            }
            fn visit_str<E>(self, _: &str) -> Result<List, E> {
                Ok(List::default())
            }
            fn visit_bool<E>(self, _: bool) -> Result<List, E> {
                Ok(List::default())
            }
            fn visit_i64<E>(self, _: i64) -> Result<List, E> {
                Ok(List::default())
            }
            fn visit_u64<E>(self, _: u64) -> Result<List, E> {
                Ok(List::default())
            }
            fn visit_f64<E>(self, _: f64) -> Result<List, E> {
                Ok(List::default())
            }
            fn visit_unit<E>(self) -> Result<List, E> {
                Ok(List::default())
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<List, A::Error> {
                let mut out = Vec::new();
                while out.len() < MAX_CATEGORIES {
                    let Some(Text(item)) = seq.next_element()? else {
                        return Ok(List(out));
                    };
                    if !item.is_empty() {
                        out.push(clean(&item, MAX_CATEGORY));
                    }
                }
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(List(out))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<List, A::Error> {
                while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                Ok(List::default())
            }
        }
        deserializer.deserialize_any(AnyList)
    }
}

#[derive(DeriveDeserialize)]
#[serde(default, rename_all = "PascalCase")]
#[derive(Default)]
struct RawApp {
    name: Text,
    repo: Text,
    repository: Text,
    plugin: Text,
    overview: Text,
    extra_search_terms: Text,
    category_list: List,
    #[serde(rename = "downloads")]
    downloads: Text,
    #[serde(rename = "stars")]
    stars: Text,
    official: Text,
    beta: Text,
    privileged: Text,
    blacklist: Text,
    deprecated: Text,
    deprecated_max_ver: Text,
    #[serde(rename = "CABlacklist")]
    ca_blacklist: Text,
    #[serde(rename = "hideFromCA")]
    hide_from_ca: Text,
    min_ver: Text,
    max_ver: Text,
    requires: Text,
    #[serde(rename = "CAComment")]
    ca_comment: Text,
    moderator_comment: Text,
    project: Text,
    support: Text,
    #[serde(rename = "TemplateURL")]
    template_url: Text,
}

impl App {
    fn from_raw(raw: RawApp) -> Option<Self> {
        // Templates that failed to parse have no name, and language packs have no
        // repository.
        let name = clean(&raw.name.0, MAX_SHORT);
        let repository = clean(&raw.repository.0, MAX_SHORT);
        if name.is_empty() || repository.is_empty() {
            return None;
        }
        let repo = clean(&raw.repo.0, MAX_SHORT);
        Some(App {
            name,
            repository,
            publisher: publisher(&repo),
            repo,
            kind: if raw.plugin.is_true() {
                Kind::Plugin
            } else {
                Kind::Docker
            },
            overview: clean(&raw.overview.0, MAX_OVERVIEW),
            search_terms: clean(&raw.extra_search_terms.0, MAX_OVERVIEW),
            categories: raw.category_list.0,
            downloads: raw.downloads.number(),
            stars: raw.stars.number(),
            official: raw.official.is_true(),
            beta: raw.beta.is_true(),
            privileged: raw.privileged.is_true(),
            blacklisted: raw.blacklist.is_true(),
            deprecated: raw.deprecated.is_true(),
            deprecated_after: clean(&raw.deprecated_max_ver.0, MAX_SHORT),
            hidden: raw.ca_blacklist.is_true() || raw.hide_from_ca.is_true(),
            min_version: clean(&raw.min_ver.0, MAX_SHORT),
            max_version: clean(&raw.max_ver.0, MAX_SHORT),
            requires: clean(&raw.requires.0, MAX_SHORT),
            comment: clean(&raw.ca_comment.0, MAX_SHORT),
            moderator_comment: clean(&raw.moderator_comment.0, MAX_SHORT),
            project: web_address(&raw.project.0),
            support: web_address(&raw.support.0),
            template_url: web_address(&raw.template_url.0),
        })
    }
}

/// The apps, read one entry at a time. An entry that doesn't parse is skipped,
/// and nothing is held for one that has no app in it.
#[derive(Default)]
struct Apps(Vec<App>);

impl<'de> Deserialize<'de> for Apps {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Entries;
        impl<'de> Visitor<'de> for Entries {
            type Value = Apps;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a list of apps")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Apps, A::Error> {
                let mut apps = Vec::new();
                while let Some(entry) = seq.next_element::<&RawValue>()? {
                    if apps.len() >= MAX_APPS {
                        return Err(serde::de::Error::custom("too many apps"));
                    }
                    let raw = serde_json::from_str::<RawApp>(entry.get());
                    apps.extend(raw.ok().and_then(App::from_raw));
                }
                Ok(Apps(apps))
            }
        }
        deserializer.deserialize_seq(Entries)
    }
}

#[derive(DeriveDeserialize)]
struct RawFeed {
    applist: Apps,
    /// How many apps the feed says it has.
    #[serde(default)]
    apps: Text,
    #[serde(default)]
    last_updated_timestamp: Text,
}

impl Feed {
    pub(super) fn parse(body: &[u8]) -> Result<Self, FeedError> {
        let raw: RawFeed =
            serde_json::from_str(&String::from_utf8_lossy(body)).map_err(|error| {
                tracing::warn!(%error, "the app feed did not parse");
                FeedError::Format
            })?;
        let mut apps = raw.applist.0;
        // A list that lost most of its apps would answer searches with a false
        // "nothing found".
        let expected = raw.apps.number().unwrap_or(1).max(1);
        if (apps.len() as u64) < expected.div_ceil(2) {
            tracing::warn!(expected, usable = apps.len(), "the app feed is incomplete");
            return Err(FeedError::Format);
        }
        tell_publishers_apart(&mut apps);
        let updated = raw
            .last_updated_timestamp
            .number()
            .and_then(|seconds| DateTime::from_timestamp(i64::try_from(seconds).ok()?, 0))
            .map(|time| time.to_rfc3339_opts(chrono::SecondsFormat::Secs, true));
        Ok(Self { apps, updated })
    }
}

/// Where two publishers would be shown under one name, show what the feed has.
fn tell_publishers_apart(apps: &mut [App]) {
    let mut repos: HashMap<String, String> = HashMap::new();
    let mut shared: HashSet<String> = HashSet::new();
    for app in apps.iter() {
        let key = app.publisher.to_lowercase();
        match repos.get(&key) {
            Some(repo) if *repo != app.repo => {
                shared.insert(key);
            }
            Some(_) => {}
            None => {
                repos.insert(key, app.repo.clone());
            }
        }
    }
    for app in apps {
        if shared.contains(&app.publisher.to_lowercase()) {
            app.publisher = app.repo.clone();
        }
    }
}

/// `linuxserver's Repository` → `linuxserver`
fn publisher(repo: &str) -> String {
    ["'s Repository", "' Repository"]
        .iter()
        .find_map(|suffix| repo.strip_suffix(suffix))
        .unwrap_or(repo)
        .trim()
        .to_string()
}

/// Keep only a plain web address, since the feed's links are passed on.
fn web_address(text: &str) -> String {
    let text = text.trim();
    let is_web = url::Url::parse(text).is_ok_and(|url| {
        matches!(url.scheme(), "http" | "https")
            && url.username().is_empty()
            && url.password().is_none()
    });
    if is_web && text.len() <= MAX_SHORT {
        text.to_string()
    } else {
        String::new()
    }
}

/// One line of plain text: markup, control characters and repeated spaces go.
fn clean(text: &str, max: usize) -> String {
    let text = text
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'");
    let mut out = String::new();
    let mut length = 0;
    let mut pending_space = false;
    let mut rest = text.as_str();
    while let Some(c) = rest.chars().next() {
        if let Some(tag) = markup(rest) {
            rest = &rest[tag..];
            pending_space = true;
            continue;
        }
        rest = &rest[c.len_utf8()..];
        if c.is_whitespace() || c.is_control() || is_invisible(c) {
            pending_space = true;
            continue;
        }
        if length >= max {
            out.push('…');
            break;
        }
        if pending_space && !out.is_empty() {
            out.push(' ');
            length += 1;
        }
        pending_space = false;
        out.push(c);
        length += 1;
    }
    out
}

/// Characters that hide text or change its direction.
fn is_invisible(c: char) -> bool {
    matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}' | '\u{e0000}'..='\u{e007f}')
}

/// Length of an HTML or BBCode tag at the start of `text`, such as `<br>` or `[/b]`.
fn markup(text: &str) -> Option<usize> {
    let close = match text.as_bytes().first()? {
        b'<' => '>',
        b'[' => ']',
        _ => return None,
    };
    let end = text.find(close)?;
    let inside = text[1..end].trim_start_matches('/');
    let word = inside
        .split(|c: char| !c.is_ascii_alphanumeric())
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let known = [
        "a", "b", "br", "center", "color", "div", "em", "font", "h1", "h2", "h3", "h4", "hr", "i",
        "img", "li", "ol", "p", "size", "span", "strong", "u", "ul", "url",
    ];
    known.contains(&word.as_str()).then_some(end + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(applist: &str) -> Vec<App> {
        Feed::parse(format!(r#"{{"applist":[{applist}]}}"#).as_bytes())
            .unwrap()
            .apps
    }

    #[test]
    fn odd_field_types_do_not_lose_the_feed() {
        let apps = parse(
            r#"{"Name":"a","Repository":"x/a","Repo":"Muse 360","Privileged":["true"],"downloads":"12",
                "CategoryList":"Other","Overview":null,"Beta":"True","stars":{"n":1},"Config":[{"@a":1}]},
               {"TemplatePath":"/tmp/x.xml","errors":["bad"],"FirstSeen":null},
               {"Name":"Dansk","Language":"Danish","Repo":"Official Unraid Repository"},
               {"Name":"p","Repository":"https://x/p.plg","Plugin":true,"Repo":"SmartPhoneLover's Repository"}"#,
        );
        assert_eq!(apps.len(), 2);
        assert!(!apps[0].privileged && apps[0].beta);
        assert_eq!(apps[0].downloads, Some(12));
        assert_eq!(apps[0].publisher, "Muse 360");
        assert_eq!(apps[1].publisher, "SmartPhoneLover");
        assert_eq!(apps[1].kind, Kind::Plugin);
    }

    #[test]
    fn a_broken_entry_is_skipped() {
        let bad = [
            "null",
            "5",
            "\"x\"",
            r#"{"Name":"a","Name":"b","Repository":"x"}"#,
            r#"{"Name":"a\ud800","Repository":"x"}"#,
            r#"{"Name":"a","Repository":"x","downloads":1e999}"#,
        ];
        for entry in bad {
            let apps = parse(&format!(r#"{entry},{{"Name":"ok","Repository":"x/ok"}}"#));
            assert!(apps.iter().any(|app| app.name == "ok"), "{entry}");
        }
    }

    #[test]
    fn a_feed_that_lost_most_of_its_apps_is_refused() {
        let one = r#"{"Name":"ok","Repository":"x/ok"}"#;
        let feed = |count| format!(r#"{{"apps":{count},"applist":[{one}]}}"#);
        assert!(Feed::parse(feed(2).as_bytes()).is_ok());
        assert!(Feed::parse(feed(5610).as_bytes()).is_err());
    }

    #[test]
    fn look_alike_publishers_stay_apart() {
        let entry = |repo: &str| format!(r#"{{"Name":"x","Repository":"x","Repo":"{repo}"}}"#);
        let apps = parse(
            &[
                "linuxserver's Repository",
                "linuxserver",
                "linuxserver\u{200b}'s Repository",
                "hotio's Repository",
            ]
            .map(entry)
            .join(","),
        );
        let shown: HashSet<&str> = apps.iter().map(|app| app.publisher.as_str()).collect();
        assert_eq!(shown.len(), 4, "{shown:?}");
        assert!(shown.contains("hotio"));
    }

    #[test]
    fn a_feed_without_apps_is_refused() {
        for body in ["", "{}", "[]", r#"{"applist":[]}"#, r#"{"applist":[{}]}"#] {
            assert!(Feed::parse(body.as_bytes()).is_err(), "{body}");
        }
    }

    #[test]
    fn text_is_one_plain_line() {
        assert_eq!(
            clean("[b]Hi[/b]<br>&nbsp;&nbsp;there\r\n\r\n you", 100),
            "Hi there you"
        );
        assert_eq!(
            clean("a < b and [IP]:[PORT:80]", 100),
            "a < b and [IP]:[PORT:80]"
        );
        assert_eq!(clean("a\u{202e}b\u{e0041}c", 100), "a b c");
        assert_eq!(clean(&"é".repeat(50), 10), format!("{}…", "é".repeat(10)));
        assert_eq!(clean("<", 10), "<");
    }

    #[test]
    fn only_web_addresses_are_kept() {
        assert_eq!(web_address(" https://a.b/c "), "https://a.b/c");
        for bad in [
            "javascript:alert(1)",
            "file:///etc/passwd",
            "https://u:p@a.b",
            "x",
            "",
        ] {
            assert_eq!(web_address(bad), "", "{bad}");
        }
    }
}
