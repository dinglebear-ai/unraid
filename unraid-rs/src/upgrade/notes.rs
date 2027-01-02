//! Reads release notes and the start-up script. Both are written for people or
//! for a shell, so this takes only the few shapes it knows and leaves the rest.

use crate::health::clean;

/// Names shorter than this turn up in text that isn't about the plugin.
const MIN_NAME: usize = 4;
/// How lines start that only say there is nothing to say, or where else to look.
/// The releases they point at are read too.
const NOTHING_NEW: &[&str] = &[
    "No new ",
    "No release-specific ",
    "No special ",
    "For previously reported ",
    "For rollback guidance",
];

#[derive(Debug, Default)]
pub(super) struct Notes {
    pub known_issues: Vec<String>,
    pub rolling_back: Vec<String>,
    /// Everything else except the lists of updated packages.
    changes: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    KnownIssues,
    RollingBack,
    Packages,
    Changes,
}

impl Notes {
    pub fn parse(text: &str) -> Self {
        let mut notes = Self::default();
        // The part that a heading opened, and how deep that heading was. A deeper
        // heading stays inside it.
        let (mut part, mut depth) = (Part::Changes, 0);
        for line in text.lines().map(str::trim) {
            let level = line.len() - line.trim_start_matches('#').len();
            if level > 0 {
                if part == Part::Changes || level <= depth {
                    depth = level;
                    part = part_of(&line.to_lowercase());
                }
                continue;
            }
            let line = clean(line.trim_start_matches(['*', '-', ' ']));
            if line.is_empty()
                || line.starts_with('<')
                || NOTHING_NEW.iter().any(|start| line.starts_with(start))
            {
                continue;
            }
            match part {
                Part::KnownIssues => notes.known_issues.push(line),
                Part::RollingBack => notes.rolling_back.push(line),
                Part::Changes => notes.changes.push(line),
                Part::Packages => {}
            }
        }
        notes
    }

    /// Lines that name one of `names` as a word of its own.
    pub fn mentions(&self, names: &[&str]) -> Vec<&str> {
        self.known_issues
            .iter()
            .chain(&self.changes)
            .filter(|line| names.iter().any(|name| names_it(line, name)))
            .map(String::as_str)
            .collect()
    }
}

fn part_of(heading: &str) -> Part {
    if heading.contains("known issues") {
        Part::KnownIssues
    } else if heading.contains("rolling back") {
        Part::RollingBack
    } else if heading.contains("base distro") || heading.contains(" packages") {
        Part::Packages
    } else {
        Part::Changes
    }
}

fn names_it(line: &str, name: &str) -> bool {
    if name.chars().count() < MIN_NAME {
        return false;
    }
    let (line, name) = (line.to_lowercase(), name.to_lowercase());
    line.match_indices(&name).any(|(start, found)| {
        let is_word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        !is_word(line[..start].chars().next_back())
            && !is_word(line[start + found.len()..].chars().next())
    })
}

/// Plugins that a release moves out of the way when it starts.
#[derive(Debug, Default)]
pub(super) struct Obsolete {
    always: Vec<String>,
    /// Name, and the newest version that is removed.
    up_to: Vec<(String, String)>,
}

impl Obsolete {
    pub fn parse(script: &str) -> Self {
        let mut out = Self::default();
        for line in script.lines() {
            if let Some(names) = line.strip_prefix("OBSOLETE=") {
                let names = names.trim().trim_matches('"').split_whitespace();
                out.always.extend(names.map(str::to_owned));
            } else if let Some(rest) = line.strip_prefix("obsolete ") {
                // obsolete "name" "version"
                let words: Vec<&str> = rest.split('"').collect();
                if let [_, name, _, version, ..] = words[..] {
                    out.up_to.push((name.to_owned(), version.to_owned()));
                }
            }
        }
        out
    }

    /// Whether the release removes the plugin, and if that is certain.
    pub fn about(&self, name: &str, installed: Option<&str>) -> Option<(bool, String)> {
        if self.always.iter().any(|obsolete| obsolete == name) {
            return Some((
                true,
                "The new version removes it when it starts.".to_owned(),
            ));
        }
        let (_, bad) = self.up_to.iter().find(|(obsolete, _)| obsolete == name)?;
        match installed {
            // The script compares them as text, so this does too.
            Some(installed) if installed <= bad.as_str() => Some((
                true,
                format!(
                    "The new version removes {installed} when it starts. Newer than {bad} stays."
                ),
            )),
            Some(_) => None,
            None => Some((
                false,
                format!("The new version removes it when it starts if it is {bad} or older."),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTES: &str = "# Version 7.9.0\n\nIntro about GPU Statistics.\n\n## Upgrading\n\n\
        ### Known issues {/* #known-issues */}\n\n#### Plugins\n\n- The Theme Engine plugin is removed.\n\n\
        ### Rolling back\n\n* Set the clock first.\n\n## Changes\n\n### WebGUI\n\n* Fix: nut-like names.\n\
        * New: NUT page.\n\n## Base distro updates\n\n### Updated packages (1)\n\n* nutty: version 1 -> 2\n\
        * theme engine: version 1\n\n<span hidden></span>\n";

    #[test]
    fn notes_are_split_by_their_headings() {
        let notes = Notes::parse(NOTES);
        assert_eq!(notes.known_issues, ["The Theme Engine plugin is removed."]);
        assert_eq!(notes.rolling_back, ["Set the clock first."]);
        assert_eq!(
            notes.mentions(&["theme.engine", "Theme Engine"]),
            ["The Theme Engine plugin is removed."]
        );
        assert_eq!(notes.mentions(&["gpu statistics"]).len(), 1);
        for silent in ["nut", "Engin", "nutty", "clock"] {
            assert!(notes.mentions(&[silent]).is_empty(), "{silent}");
        }
        for nothing in [
            "No new release-specific known issues are noted.",
            "For previously reported issues, see the 7.4.0 release notes.",
        ] {
            let notes = Notes::parse(&format!("## Known issues\n\n{nothing}"));
            assert!(notes.known_issues.is_empty(), "{nothing}");
        }
    }

    #[test]
    fn the_script_names_what_it_removes() {
        let script = "OBSOLETE=\"vfio.pci gui.search\"\nobsolete(){\n  local PLUGIN=$1\n}\n\
                      # old\nobsolete \"nut\" \"2022.03.20\"\n";
        let obsolete = Obsolete::parse(script);
        let sure = |name, installed| obsolete.about(name, installed).map(|(sure, _)| sure);
        assert_eq!(sure("gui.search", None), Some(true));
        assert_eq!(sure("nut", Some("2022.03.20")), Some(true));
        assert_eq!(sure("nut", Some("2022.03.20a")), None);
        assert_eq!(sure("nut", None), Some(false));
        assert_eq!(sure("other", None), None);
    }
}
