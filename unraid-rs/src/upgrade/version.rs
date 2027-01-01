//! Orders Unraid versions the way Unraid's own scripts do, with PHP's
//! `version_compare`: `7.4.0-rc.1` comes before `7.4.0`, and `7.4` before both.

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    /// A word that isn't a known stage comes before all of them.
    Word(String),
    Stage(u8),
    /// Where one version ends and the other goes on. Stages come before it and
    /// numbers after.
    End,
    Number(u64),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Version(Vec<Part>);

impl Version {
    pub fn parse(text: &str) -> Self {
        let mut parts = Vec::new();
        for piece in text
            .trim()
            .split(|c: char| !c.is_ascii_alphanumeric())
            .flat_map(split_digits)
        {
            parts.push(match piece.to_ascii_lowercase().as_str() {
                "dev" => Part::Stage(0),
                "alpha" | "a" => Part::Stage(1),
                "beta" | "b" => Part::Stage(2),
                "rc" => Part::Stage(3),
                word => match word.parse() {
                    Ok(number) => Part::Number(number),
                    Err(_) => Part::Word(word.to_owned()),
                },
            });
        }
        parts.push(Part::End);
        Self(parts)
    }
}

/// `rc2` is `rc` and `2`.
fn split_digits(piece: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = piece;
    while let Some(first) = rest.chars().next() {
        let end = rest
            .find(|c: char| c.is_ascii_digit() != first.is_ascii_digit())
            .unwrap_or(rest.len());
        let (head, tail) = rest.split_at(end);
        out.push(head);
        rest = tail;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_order_as_unraids_scripts_order_them() {
        let ordered = [
            "6.9.2",
            "6.12.0-beta.7",
            "6.12.0-rc.3",
            "6.12.0-rc10",
            "6.12.0",
            "6.12.15",
            "7.4",
            "7.4.0-rc.1",
            "7.4.0",
            "7.4.1",
            "7.99.99",
        ];
        for pair in ordered.windows(2) {
            assert!(
                Version::parse(pair[0]) < Version::parse(pair[1]),
                "{pair:?}"
            );
        }
        assert_eq!(Version::parse(" 7.4.1\n"), Version::parse("7.4.1"));
    }
}
