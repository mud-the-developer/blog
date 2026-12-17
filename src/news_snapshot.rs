use std::{collections::HashMap, fs, path::Path};

use serde::Deserialize;
use serde_json::{Value, json};

// These four sources have no live adapter. HF uses the same index only when its live lookup fails or is empty.
const SOURCES: [(&str, &str); 5] = [
    ("x", "x.com"),
    ("linkedin", "linkedin.com"),
    ("geeknews", "geeknews"),
    ("endigest", "endigest.dev"),
    ("huggingface-papers", "huggingface.co"),
];

pub(super) fn snapshot_only(source: &str) -> bool {
    source != "huggingface-papers" && SOURCES.iter().any(|(id, _)| *id == source)
}

#[derive(Deserialize)]
struct Feed {
    #[serde(rename = "generatedAt")]
    captured_at: Option<String>,
    all: Vec<Value>,
}

// Keep matching in step with snapshotMatchesQuery in the Pages function, including compound terms.
fn meaningful(word: &str) -> bool {
    word.chars().count() > 2
        && !matches!(
            word,
            "about"
                | "into"
                | "from"
                | "with"
                | "using"
                | "what"
                | "when"
                | "where"
                | "why"
                | "how"
                | "news"
                | "update"
                | "updates"
                | "release"
                | "releases"
                | "paper"
                | "papers"
                | "feature"
                | "features"
                | "model"
                | "models"
                | "agent"
                | "agents"
                | "tool"
                | "tools"
        )
}

fn matches_query(text: &str, phrase: &str) -> bool {
    if phrase.chars().count() > 3 && text.contains(phrase) {
        return true;
    }
    let tokens = phrase
        .split(|c: char| {
            !(c.is_ascii_alphanumeric() || ('가'..='힣').contains(&c) || c == '+' || c == '-')
        })
        .filter(|s| s.chars().count() > 1)
        .take(12);
    let mut compound = false;
    let mut terms = 0;
    let mut hits = 0;
    for word in tokens {
        if word.contains(['-', '+']) {
            compound = true;
            let mut part_count = 0;
            let all_parts_match = word.split(['-', '+']).filter(|p| meaningful(p)).all(|p| {
                part_count += 1;
                text.contains(p)
            });
            if text.contains(word) || part_count >= 2 && all_parts_match {
                return true;
            }
        } else if meaningful(word) {
            terms += 1;
            hits += usize::from(text.contains(word));
        }
    }
    !compound && hits >= 1 && hits >= terms.min(2)
}

struct Entry {
    text: String,
    card: Value,
}

pub(super) struct Snapshot {
    captured_at: Option<String>,
    sources: HashMap<&'static str, Vec<Entry>>,
}

fn first_text<'a>(row: &'a Value, keys: &[&str]) -> &'a str {
    keys.iter()
        .find_map(|key| row[*key].as_str().filter(|s| !s.is_empty()))
        .unwrap_or_default()
}

impl Snapshot {
    pub(super) fn load(path: &Path) -> Option<Self> {
        Self::parse(&fs::read(path).ok()?)
    }

    fn parse(raw: &[u8]) -> Option<Self> {
        let feed: Feed = serde_json::from_slice(raw).ok()?;
        let mut sources = HashMap::<_, Vec<Entry>>::new();
        for row in feed.all {
            let source = first_text(&row, &["source"]).trim();
            let Some(&(id, _)) = SOURCES
                .iter()
                .find(|(_, name)| source.eq_ignore_ascii_case(name))
            else {
                continue;
            };
            let title = first_text(&row, &["title"]);
            let summary = first_text(&row, &["summary", "description", "excerpt"]);
            let categories = row["categories"]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or_default();
            let mut text = format!(
                "{title} {} {} {source}",
                row["summary"].as_str().unwrap_or_default(),
                row["description"].as_str().unwrap_or_default()
            );
            for category in categories.iter().filter_map(Value::as_str) {
                text.push(' ');
                text.push_str(category);
            }
            sources.entry(id).or_default().push(Entry {
                text: text.to_lowercase(),
                card: json!({
                    "title": title, "summary": summary, "source": source, "url": first_text(&row, &["url"]),
                    "type": categories.first().and_then(Value::as_str).unwrap_or("news"),
                    "publishedAt": first_text(&row, &["publishedAt", "date"]),
                    "thumbnail": first_text(&row, &["image_url", "imageUrl"]),
                    "origin": "digest-snapshot"
                }),
            });
        }
        let captured_at = feed.captured_at.filter(|s| {
            time::OffsetDateTime::parse(s, &time::format_description::well_known::Rfc3339).is_ok()
        });
        Some(Self {
            sources,
            captured_at,
        })
    }
}

pub(super) fn search(
    snapshot: Option<&Snapshot>,
    id: &str,
    queries: &[String],
    limit: usize,
) -> (Value, Vec<Value>) {
    let Some(snapshot) = snapshot else {
        return (
            json!({"id":id,"provenance":"snapshot","status":"error","reason":"Published snapshot unavailable."}),
            Vec::new(),
        );
    };
    let entries = snapshot
        .sources
        .get(id)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let cards: Vec<_> = entries
        .iter()
        .filter(|entry| {
            queries
                .iter()
                .any(|query| matches_query(&entry.text, query))
        })
        .take(limit)
        .map(|entry| entry.card.clone())
        .collect();
    let status = if entries.is_empty() {
        "not-indexed"
    } else if cards.is_empty() {
        "no-matches"
    } else {
        "ok"
    };
    (
        json!({"id":id,"provenance":"snapshot","status":status,"count":cards.len(),"indexedCount":entries.len(),"capturedAt":snapshot.captured_at}),
        cards,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_distinguishes_no_source_no_match_and_unavailable_feed() {
        let feed = Snapshot::parse(br#"{"generatedAt":"2026-12-01T05:00:28Z","all":[{"source":"x.com","title":"Field experiment","url":"https://x.com/example"},{"source":"github.com","title":"Unrelated repository"}]}"#).unwrap();
        let experiment = ["experiment".into()];
        let (status, cards) = search(Some(&feed), "x", &experiment, 5);
        assert_eq!(status["capturedAt"], "2026-12-01T05:00:28Z");
        assert_eq!(cards[0]["origin"], "digest-snapshot");
        assert_eq!(cards[0]["title"], "Field experiment");
        let (status, cards) = search(Some(&feed), "x", &["repository".into()], 5);
        assert!(cards.is_empty());
        assert_eq!(status["status"], "no-matches");
        assert_eq!(status["indexedCount"], 1);
        assert_eq!(
            search(Some(&feed), "linkedin", &experiment, 5).0["status"],
            "not-indexed"
        );
        assert_eq!(search(None, "x", &experiment, 5).0["status"], "error");
        let undated = Snapshot::parse(br#"{"generatedAt":"unknown","all":[]}"#).unwrap();
        assert!(search(Some(&undated), "x", &experiment, 5).0["capturedAt"].is_null());
        assert!(Snapshot::parse(br#"{"generatedAt":"2026-12-01T05:00:28Z"}"#).is_none());
    }
}
