//! Finds and ranks apps. Every word has to match somewhere, and a match in the
//! name counts for more than one in the description.

use std::collections::{BTreeSet, HashMap};

use serde::Serialize;

use super::NotListed;
use super::feed::{App, Feed, Kind};

const MAX_WORDS: usize = 10;
/// Characters of the description to show.
const SHOWN_DESCRIPTION: usize = 300;
const SHOWN_PUBLISHERS: usize = 10;

#[derive(Debug, Serialize)]
pub struct Match {
    pub name: String,
    pub publisher: String,
    /// Other listed publishers with an app of this name.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub also_from: Vec<String>,
    /// How many more there are than `also_from` has room for.
    #[serde(skip_serializing_if = "is_zero")]
    pub also_from_more: usize,
    pub kind: Kind,
    /// Docker image, or the address of a plugin's `.plg` file.
    pub repository: String,
    /// The image comes from the project itself. The template's publisher may not.
    pub official_image: bool,
    pub description: String,
    pub categories: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub downloads: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stars: Option<u64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub beta: bool,
    /// Runs with full access to the server's hardware and kernel.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub privileged: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub min_unraid_version: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub max_unraid_version: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub requires: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub comment: String,
    /// A warning or note from Community Applications' moderators.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub moderator_comment: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub project: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub support: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub template_url: String,
}

fn is_zero(count: &usize) -> bool {
    *count == 0
}

pub(super) struct Found {
    pub matches: Vec<Match>,
    pub partial: bool,
    pub not_listed: NotListed,
}

/// Lowercase letters and digits only, so `Home Assistant`, `home-assistant` and
/// `HomeAssistant` are the same name.
fn squash(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Words that say nothing about an app.
const FILLER: &[&str] = &[
    "a", "an", "and", "app", "for", "in", "of", "on", "or", "that", "the", "to", "with",
];

fn words(text: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let all: Vec<String> = text
        .split_whitespace()
        .map(str::to_lowercase)
        .filter(|word| word.chars().any(char::is_alphanumeric) && seen.insert(word.clone()))
        .collect();
    let telling: Vec<String> = all
        .iter()
        .filter(|word| !FILLER.contains(&word.as_str()))
        .take(MAX_WORDS)
        .cloned()
        .collect();
    if telling.is_empty() {
        all.into_iter().take(MAX_WORDS).collect()
    } else {
        telling
    }
}

/// Words of up to this many letters have to match a whole word, or `ai` would
/// find `airsonic` and every `maintain`.
const SHORT_WORD: usize = 3;

/// Is `word` in `text`, given how strict its length makes the search?
fn has_word(text: &str, word: &str) -> bool {
    if word.chars().count() > SHORT_WORD {
        return text.contains(word);
    }
    text.split(|c: char| !c.is_alphanumeric())
        .any(|part| part == word)
}

/// How well one word matches, or 0 if it isn't there.
fn word_score(app: &Lowered, word: &str) -> u32 {
    let squashed = squash(word);
    let letters = squashed.chars().count();
    // Up to 10 more the closer the word comes to being the whole name.
    let share = (10 * letters / app.name.chars().count().max(1)).min(10) as u32;
    if app.name == squashed {
        60
    } else if letters > SHORT_WORD && app.name.starts_with(&squashed) {
        30 + share
    } else if has_word(&app.name_words, word) {
        25 + share
    } else if letters > SHORT_WORD && app.name.contains(&squashed) {
        20 + share
    } else if app.name.starts_with(&squashed) {
        15
    } else if has_word(&app.search_terms, word) {
        12
    } else if has_word(&app.categories, word) {
        10
    } else if has_word(&app.publisher, word) {
        8
    } else if has_word(&app.repository, word) {
        6
    } else if has_word(&app.overview, word) {
        5
    } else {
        0
    }
}

struct Lowered {
    name: String,
    name_words: String,
    search_terms: String,
    categories: String,
    publisher: String,
    repository: String,
    overview: String,
}

impl From<&App> for Lowered {
    fn from(app: &App) -> Self {
        Self {
            name: squash(&app.name),
            name_words: app.name.to_lowercase(),
            search_terms: app.search_terms.to_lowercase(),
            categories: app.categories.join(" ").to_lowercase(),
            publisher: app.publisher.to_lowercase(),
            repository: app.repository.to_lowercase(),
            overview: app.overview.to_lowercase(),
        }
    }
}

fn is_listed(app: &App) -> bool {
    !(app.blacklisted || app.deprecated || app.hidden)
}

pub(super) fn search(feed: &Feed, text: &str, kind: Option<Kind>) -> Found {
    let words = words(text);
    let whole = squash(text);
    let phrase = words.join(" ");
    let mut every_word: Vec<(u32, &App)> = Vec::new();
    let mut some_words: Vec<(u32, &App)> = Vec::new();
    for app in &feed.apps {
        if kind.is_some_and(|kind| kind != app.kind) {
            continue;
        }
        let lowered = Lowered::from(app);
        let scores: Vec<u32> = words
            .iter()
            .map(|word| word_score(&lowered, word))
            .collect();
        let hits = scores.iter().filter(|score| **score > 0).count();
        let mut score: u32 = scores.iter().sum();
        let is_name = !whole.is_empty() && lowered.name == whole;
        if is_name {
            score += 100;
        } else if words.len() > 1 && lowered.name.contains(&whole) {
            score += 40;
        } else if words.len() > 1
            && (lowered.overview.contains(&phrase) || lowered.search_terms.contains(&phrase))
        {
            // "password manager" as such beats a proxy manager with a password.
            score += 40;
        }
        if hits == words.len() || is_name {
            every_word.push((score, app));
        } else if hits > 0 {
            // Matching more words beats matching one of them better.
            some_words.push((score + 100 * hits as u32, app));
        }
    }

    // An app that can't be offered must not stand in the way of one that can.
    let any_listed = |apps: &[(u32, &App)]| apps.iter().any(|(_, app)| is_listed(app));
    let partial = !any_listed(&every_word)
        && (any_listed(&some_words) || every_word.is_empty() && !some_words.is_empty());
    let mut ranked = every_word;
    if partial {
        // Of the apps that can't be offered, count only the best kind of match.
        let count_all = ranked.is_empty();
        ranked.extend(
            some_words
                .into_iter()
                .filter(|(_, app)| count_all || is_listed(app)),
        );
    }
    let mut not_listed = NotListed::default();
    ranked.retain(|(_, app)| {
        if app.blacklisted {
            not_listed.blacklisted += 1;
        } else if app.deprecated {
            not_listed.deprecated += 1;
        } else if app.hidden {
            not_listed.hidden += 1;
        }
        is_listed(app)
    });
    // Popularity settles near ties. Its logarithm keeps it from drowning the match.
    let rank = |score: u32, app: &App| {
        f64::from(score) + (app.downloads.unwrap_or(0) as f64 + 1.0).log10()
    };
    ranked.sort_by(|(a_score, a), (b_score, b)| {
        rank(*b_score, b)
            .total_cmp(&rank(*a_score, a))
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.publisher.cmp(&b.publisher))
    });

    // Same names across the whole feed, so a publisher that ranks far down, or on
    // another page, is still mentioned.
    let mut publishers: HashMap<String, BTreeSet<&str>> = HashMap::new();
    for app in feed.apps.iter().filter(|app| is_listed(app)) {
        publishers
            .entry(squash(&app.name))
            .or_default()
            .insert(&app.publisher);
    }
    let matches = ranked
        .into_iter()
        .map(|(_, app)| {
            let others: Vec<&str> = publishers
                .get(&squash(&app.name))
                .into_iter()
                .flatten()
                .copied()
                .filter(|publisher| *publisher != app.publisher)
                .collect();
            present(app, &others)
        })
        .collect();
    Found {
        matches,
        partial,
        not_listed,
    }
}

fn present(app: &App, others: &[&str]) -> Match {
    let mut description: String = app.overview.chars().take(SHOWN_DESCRIPTION).collect();
    if app.overview.chars().count() > SHOWN_DESCRIPTION {
        description.push('…');
    }
    Match {
        name: app.name.clone(),
        publisher: app.publisher.clone(),
        also_from: others
            .iter()
            .take(SHOWN_PUBLISHERS)
            .map(|name| name.chars().take(60).collect())
            .collect(),
        also_from_more: others.len().saturating_sub(SHOWN_PUBLISHERS),
        kind: app.kind,
        repository: app.repository.clone(),
        official_image: app.official,
        description,
        categories: app.categories.clone(),
        downloads: app.downloads,
        stars: app.stars,
        beta: app.beta,
        privileged: app.privileged,
        min_unraid_version: app.min_version.clone(),
        max_unraid_version: app.max_version.clone(),
        requires: app.requires.clone(),
        comment: app.comment.clone(),
        moderator_comment: app.moderator_comment.clone(),
        project: app.project.clone(),
        support: app.support.clone(),
        template_url: app.template_url.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(applist: serde_json::Value) -> Feed {
        Feed::parse(
            serde_json::json!({ "applist": applist })
                .to_string()
                .as_bytes(),
        )
        .unwrap()
    }

    fn app(name: &str, repo: &str, overview: &str, downloads: u64) -> serde_json::Value {
        serde_json::json!({ "Name": name, "Repo": format!("{repo}'s Repository"),
            "Repository": format!("{repo}/{}", name.to_lowercase()), "Overview": overview,
            "downloads": downloads })
    }

    fn names(found: &Found) -> Vec<String> {
        found
            .matches
            .iter()
            .map(|m| format!("{}/{}", m.publisher, m.name))
            .collect()
    }

    #[test]
    fn the_name_beats_the_description_and_a_popular_neighbour() {
        let feed = feed(serde_json::json!([
            app("Jellyseerr", "a", "Requests for jellyfin", 900_000_000),
            app("jellyfin", "b", "Media server", 10),
        ]));
        assert_eq!(
            names(&search(&feed, "jellyfin", None)),
            ["b/jellyfin", "a/Jellyseerr"]
        );
    }

    #[test]
    fn every_publisher_of_a_name_is_shown() {
        let feed = feed(serde_json::json!([
            app("jellyfin", "linuxserver", "x", 5),
            app("Jellyfin", "hotio", "x", 1),
        ]));
        let found = search(&feed, "jellyfin", None);
        assert_eq!(found.matches[0].also_from, ["hotio"]);
        assert_eq!(found.matches[1].also_from, ["linuxserver"]);
    }

    #[test]
    fn spelling_of_the_name_does_not_matter() {
        let feed = feed(serde_json::json!([
            app("Home-Assistant-Container", "a", "x", 5),
            app("Notes", "b", "assistant at home", 5),
        ]));
        for text in ["home assistant", "HomeAssistant", "home-assistant"] {
            assert_eq!(
                names(&search(&feed, text, None))[0],
                "a/Home-Assistant-Container",
                "{text}"
            );
        }
    }

    #[test]
    fn some_words_are_enough_only_when_nothing_has_them_all() {
        let feed = feed(serde_json::json!([
            app("Mealie", "a", "A recipe manager", 5),
            app("Tandoor", "b", "Recipes", 5),
        ]));
        let all = search(&feed, "recipe manager", None);
        assert_eq!((names(&all).len(), all.partial), (1, false));
        let some = search(&feed, "recipe spaceship", None);
        assert_eq!((names(&some).len(), some.partial), (2, true));
        let none = search(&feed, "spaceship", None);
        assert_eq!((names(&none).len(), none.partial), (0, false));
    }

    #[test]
    fn an_app_that_is_not_offered_does_not_hide_partial_matches() {
        let mut old = app("Mealie", "a", "A recipe manager", 5);
        old["Deprecated"] = true.into();
        let mut other = app("Cookbook", "c", "Recipes", 5);
        other["Deprecated"] = true.into();
        let feed = feed(serde_json::json!([
            old,
            other,
            app("Tandoor", "b", "Recipes", 5)
        ]));
        let found = search(&feed, "recipe manager", None);
        assert_eq!(names(&found), ["b/Tandoor"]);
        assert!(found.partial);
        assert_eq!(found.not_listed.deprecated, 1);
    }

    #[test]
    fn a_high_score_is_no_match_of_every_word() {
        let feed = feed(serde_json::json!([app(
            "Plex Media Server",
            "a",
            "video music streaming",
            5
        )]));
        let text = "plex media server video music streaming offline";
        assert!(search(&feed, text, None).partial);
        assert!(!search(&feed, "plex media server", None).partial);
    }

    #[test]
    fn blacklisted_and_deprecated_apps_are_counted_not_offered() {
        let mut bad = app("jellyfin", "bad", "x", 5);
        bad["Blacklist"] = true.into();
        let mut old = app("jellyfin", "old", "x", 5);
        old["Deprecated"] = true.into();
        let mut hidden = app("jellyfin", "hidden", "x", 5);
        hidden["hideFromCA"] = "true".into();
        let feed = feed(serde_json::json!([
            bad,
            old,
            hidden,
            app("jellyfin", "ok", "x", 1)
        ]));
        let found = search(&feed, "jellyfin", None);
        assert_eq!(names(&found), ["ok/jellyfin"]);
        assert!(found.matches[0].also_from.is_empty());
        assert_eq!(
            (
                found.not_listed.blacklisted,
                found.not_listed.deprecated,
                found.not_listed.hidden
            ),
            (1, 1, 1)
        );
    }

    #[test]
    fn a_phrase_beats_scattered_words() {
        let feed = feed(serde_json::json!([
            app("Proxy-Manager", "a", "Set a password first", 900_000_000),
            app("Vaultwarden", "b", "A password manager", 5),
        ]));
        assert_eq!(
            names(&search(&feed, "a password manager", None))[0],
            "b/Vaultwarden"
        );
    }

    #[test]
    fn short_words_match_whole_words() {
        let feed = feed(serde_json::json!([
            app("Paperless-AI", "a", "x", 5),
            app("Lychee", "b", "Easy to maintain", 5),
        ]));
        assert_eq!(names(&search(&feed, "ai", None)), ["a/Paperless-AI"]);
    }

    #[test]
    fn kind_narrows_the_search() {
        let mut plugin = app("tool", "p", "x", 5);
        plugin["Plugin"] = true.into();
        let feed = feed(serde_json::json!([plugin, app("tool", "d", "x", 5)]));
        assert_eq!(
            names(&search(&feed, "tool", Some(Kind::Plugin))),
            ["p/tool"]
        );
        assert_eq!(
            names(&search(&feed, "tool", Some(Kind::Docker))),
            ["d/tool"]
        );
    }
}
