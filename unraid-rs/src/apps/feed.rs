//! Reads the feed into a small index.
//!
//! Templates are written by hand by thousands of people, so any field can be
//! missing or have an odd type. One bad entry must not lose the rest.

use chrono::DateTime;
use serde::de::{Deserialize, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize as DeriveDeserialize, Serialize};

use super::FeedError;

/// Longest description kept, in characters. It's searched and shown in part.
const MAX_OVERVIEW: usize = 1_000;
const MAX_SHORT: usize = 300;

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
    pub publisher: String,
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
    pub deprecated: bool,
    pub min_version: String,
    pub max_version: String,
    pub requires: String,
    pub comment: String,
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
                while let Some(Text(item)) = seq.next_element()? {
                    if !item.is_empty() {
                        out.push(clean(&item, MAX_SHORT));
                    }
                }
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
    min_ver: Text,
    max_ver: Text,
    requires: Text,
    #[serde(rename = "CAComment")]
    ca_comment: Text,
    project: Text,
    support: Text,
    #[serde(rename = "TemplateURL")]
    template_url: Text,
}

/// Turns each entry into an [`App`] as it's read, so the whole feed is never held
/// twice.
#[derive(DeriveDeserialize)]
#[serde(from = "RawApp")]
struct Entry(Option<App>);

impl From<RawApp> for Entry {
    fn from(raw: RawApp) -> Self {
        // Templates that failed to parse have no name, and language packs have no
        // repository.
        let name = clean(&raw.name.0, MAX_SHORT);
        let repository = clean(&raw.repository.0, MAX_SHORT);
        if name.is_empty() || repository.is_empty() {
            return Self(None);
        }
        Self(Some(App {
            name,
            repository,
            publisher: publisher(&clean(&raw.repo.0, MAX_SHORT)),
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
            min_version: clean(&raw.min_ver.0, MAX_SHORT),
            max_version: clean(&raw.max_ver.0, MAX_SHORT),
            requires: clean(&raw.requires.0, MAX_SHORT),
            comment: clean(&raw.ca_comment.0, MAX_SHORT),
            project: web_address(&raw.project.0),
            support: web_address(&raw.support.0),
            template_url: web_address(&raw.template_url.0),
        }))
    }
}

#[derive(DeriveDeserialize)]
struct RawFeed {
    applist: Vec<Entry>,
    #[serde(default)]
    last_updated_timestamp: Text,
}

impl Feed {
    pub(super) fn parse(body: &[u8]) -> Result<Self, FeedError> {
        let raw: RawFeed = serde_json::from_slice(body).map_err(|error| {
            tracing::warn!(%error, "the app feed did not parse");
            FeedError::Format
        })?;
        let apps: Vec<App> = raw
            .applist
            .into_iter()
            .filter_map(|entry| entry.0)
            .collect();
        // An empty list would answer every search with "nothing found".
        if apps.is_empty() {
            return Err(FeedError::Format);
        }
        let updated = raw
            .last_updated_timestamp
            .number()
            .and_then(|seconds| DateTime::from_timestamp(i64::try_from(seconds).ok()?, 0))
            .map(|time| time.to_rfc3339_opts(chrono::SecondsFormat::Secs, true));
        Ok(Self { apps, updated })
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
