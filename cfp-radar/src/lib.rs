use std::{
    collections::{BTreeMap, HashSet},
    env,
    path::Path,
    sync::Arc,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use serde_json::json;
use time::{
    Date, Month, OffsetDateTime, Time, UtcOffset,
    format_description::well_known::Rfc3339,
    macros::{format_description, offset},
};
use tokio::fs;

pub mod markup;
mod report;
use markup::{html_link, xml_blocks, xml_tag};
pub use report::render_report;

pub type RadarResult<T> = Result<T, Box<dyn std::error::Error>>;

const BLOCKED_CFP_SOURCE_PATTERNS: &[&str] = &[
    "waset.org",
    "omics",
    "scirp.org",
    "longdom.org",
    "conferenceindex.org",
    "allconferencealert",
    "10times.com",
    "researchfora",
    "worldresearchlibrary",
    "eurasiaweb",
    "scientificfederation",
    "wi-opt.org/cfp.html",
];

const TRUSTED_DOMAINS: &str = include_str!("../config/trusted-domains.txt");

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CfpSource {
    pub title: String,
    pub acronym: String,
    #[serde(default = "default_venue_type", rename = "venueType")]
    pub venue_type: String,
    pub track: String,
    pub url: String,
    #[serde(default, rename = "conferenceDates")]
    pub conference_dates: String,
    #[serde(default)]
    pub location: String,
    #[serde(default, rename = "qualityTier")]
    pub quality_tier: String,
    #[serde(default, rename = "rankingSource")]
    pub ranking_source: String,
    #[serde(default, rename = "rankingYear")]
    pub ranking_year: String,
    #[serde(default, rename = "verifiedRank")]
    pub verified_rank: String,
    #[serde(default, rename = "verifiedRankSource")]
    pub verified_rank_source: String,
    #[serde(default, rename = "verifiedRankYear")]
    pub verified_rank_year: String,
    #[serde(default, rename = "impactFactor")]
    pub impact_factor: String,
    #[serde(default, rename = "impactFactorYear")]
    pub impact_factor_year: String,
    #[serde(default, rename = "publicNote")]
    pub public_note: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub deadline: Option<String>,
    #[serde(default)]
    pub edition: Option<i32>,
    #[serde(default, rename = "editionUrlTemplate")]
    pub edition_url_template: Option<String>,
    #[serde(default, rename = "eventMetadataEdition")]
    pub event_metadata_edition: Option<i32>,
}

fn default_venue_type() -> String {
    "Conference".to_string()
}

#[derive(Debug, Clone, Deserialize)]
struct CfpConfig {
    conferences: Vec<CfpSource>,
}

fn parse_config(bytes: &[u8]) -> RadarResult<CfpConfig> {
    let config: CfpConfig = serde_json::from_slice(bytes)?;
    if config.conferences.is_empty() {
        return Err("Configure at least one venue in conferences".into());
    }
    let mut acronyms = std::collections::BTreeSet::new();
    for source in &config.conferences {
        if [&source.acronym, &source.title, &source.track]
            .iter()
            .any(|s| s.trim().is_empty())
        {
            return Err("Each venue needs a nonempty acronym, title and track".into());
        }
        if !acronyms.insert(source.acronym.trim().to_ascii_lowercase()) {
            return Err(format!("Duplicate venue acronym: {}", source.acronym).into());
        }
        if !trusted_cfp_url(&source.url) {
            return Err(format!(
                "Untrusted official URL for {}: {}",
                source.acronym, source.url
            )
            .into());
        }
    }
    Ok(config)
}

#[derive(Debug, Clone, Deserialize)]
struct AiDeadlineFinding {
    #[serde(default)]
    deadline: Option<String>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    evidence: String,
    #[serde(default)]
    source_url: String,
}

#[derive(Debug, Clone)]
struct AiDeadlineSignal {
    deadline: Option<String>,
    source_url: String,
    signal: String,
}

/// A LaTeX template, and the official page that links to it.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct CfpTemplate {
    pub url: String,
    pub page: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CfpItem {
    pub title: String,
    pub acronym: String,
    pub venue_type: String,
    pub track: String,
    pub url: String,
    pub conference_dates: String,
    pub location: String,
    pub verified_rank: String,
    pub verified_rank_source: String,
    pub verified_rank_year: String,
    pub impact_factor: String,
    pub impact_factor_year: String,
    #[serde(default)]
    pub public_note: String,
    pub tags: Vec<String>,
    pub configured_deadline: Option<String>,
    #[serde(
        default,
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    pub deadline_cutoff: Option<OffsetDateTime>,
    pub days_until_deadline: Option<i64>,
    #[serde(deserialize_with = "read_deadline_status")]
    pub deadline_status: String,
    pub fetch_status: String,
    pub deadline_signals: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub structured_deadline_signals: bool,
    #[serde(default)]
    pub edition: Option<i32>,
    #[serde(default)]
    pub deadline_verified: bool,
    #[serde(default)]
    pub last_verified_at: Option<String>,
    #[serde(default)]
    pub evidence_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<CfpTemplate>,
}

// Normalize snapshots written before the singular label was fixed. Validation
// still requires the canonical status to agree with the date and cutoff.
fn read_deadline_status<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<String, D::Error> {
    let mut status = String::deserialize(deserializer)?;
    if status == "due in 1 days" {
        status.pop();
    }
    Ok(status)
}

impl CfpItem {
    fn is_closed(&self) -> bool {
        self.days_until_deadline.is_some_and(|days| days < 0)
            || (self.deadline_cutoff.is_some() && self.deadline_status == "closed")
    }

    fn is_confirmed_open(&self) -> bool {
        self.deadline_verified && self.days_until_deadline.is_some() && !self.is_closed()
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CfpIssue {
    pub generated_at: String,
    pub issue_date: String,
    pub source_count: usize,
    pub active_count: usize,
    pub conference_count: usize,
    pub workshop_count: usize,
    pub journal_count: usize,
    pub with_configured_deadline_count: usize,
    pub fetched_count: usize,
    pub tracks: BTreeMap<String, usize>,
    pub items: Vec<CfpItem>,
}

const KST: UtcOffset = offset!(+9);
const AOE: UtcOffset = offset!(-12);

fn parse_date(value: &str) -> Result<Date, time::error::Parse> {
    Date::parse(value, format_description!("[year]-[month]-[day]"))
}

fn timestamp(value: OffsetDateTime) -> String {
    value.format(&Rfc3339).expect("valid timestamp")
}

fn now_utc() -> OffsetDateTime {
    OffsetDateTime::now_utc().replace_nanosecond(0).unwrap()
}

fn today_kst() -> String {
    now_utc().to_offset(KST).date().to_string()
}

fn days_until(issue_date: &str, deadline: &str) -> Option<i64> {
    let issue = parse_date(issue_date).ok()?;
    let deadline = parse_date(deadline).ok()?;
    Some((deadline - issue).whole_days())
}

fn deadline_status(days: Option<i64>) -> String {
    match days {
        Some(days) if days < 0 => "closed".to_string(),
        Some(0) => "due today".to_string(),
        Some(1) => "due in 1 day".to_string(),
        Some(days) if days <= 14 => format!("due in {days} days"),
        Some(days) if days <= 45 => format!("upcoming in {days} days"),
        Some(days) => format!("watching: {days} days out"),
        None => "watching official CFP page".to_string(),
    }
}

fn cutoff_status(
    issue_date: &str,
    cutoff: OffsetDateTime,
    as_of: OffsetDateTime,
) -> (Option<i64>, String) {
    let days = parse_date(issue_date)
        .ok()
        .map(|issue| (cutoff.to_offset(KST).date() - issue).whole_days());
    let status = if as_of >= cutoff {
        "closed".to_string()
    } else {
        deadline_status(days)
    };
    (days, status)
}

fn html_without_comments(input: &str) -> String {
    let mut html = input.to_string();
    while let Some(start) = html.find("<!--") {
        let end = html[start..]
            .find("-->")
            .map(|end| start + end + 3)
            .unwrap_or(html.len());
        html.replace_range(start..end, " ");
    }
    html
}

fn strip_html(input: &str) -> String {
    let mut cleaned = html_without_comments(input);
    for tag in ["script", "style", "noscript", "del", "s", "strike"] {
        for block in crate::xml_blocks(input, tag) {
            cleaned = cleaned.replace(block, " ");
        }
    }
    let mut output = String::with_capacity(cleaned.len());
    let mut in_tag = false;
    for ch in cleaned.chars() {
        match ch {
            '<' => {
                in_tag = true;
                output.push(' ');
            }
            '>' => {
                in_tag = false;
                output.push(' ');
            }
            _ if !in_tag => output.push(ch),
            _ => {}
        }
    }
    output
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

fn compact_whitespace(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn floor_char_boundary(value: &str, mut index: usize) -> usize {
    index = index.min(value.len());
    while index > 0 && !value.is_char_boundary(index) {
        index -= 1;
    }
    index
}

fn ceil_char_boundary(value: &str, mut index: usize) -> usize {
    index = index.min(value.len());
    while index < value.len() && !value.is_char_boundary(index) {
        index += 1;
    }
    index
}

fn month_number(token: &str) -> Option<Month> {
    let normalized = token
        .trim_matches(|ch: char| !ch.is_ascii_alphabetic())
        .to_ascii_lowercase();
    match normalized.as_str() {
        "jan" | "january" => Some(Month::January),
        "feb" | "february" => Some(Month::February),
        "mar" | "march" => Some(Month::March),
        "apr" | "april" => Some(Month::April),
        "may" => Some(Month::May),
        "jun" | "june" => Some(Month::June),
        "jul" | "july" => Some(Month::July),
        "aug" | "august" => Some(Month::August),
        "sep" | "sept" | "september" => Some(Month::September),
        "oct" | "october" => Some(Month::October),
        "nov" | "november" => Some(Month::November),
        "dec" | "december" => Some(Month::December),
        _ => None,
    }
}

fn numeric_token(token: &str) -> Option<u8> {
    let token = token.trim_end_matches([',', '.']);
    let end = token
        .as_bytes()
        .iter()
        .take_while(|ch| ch.is_ascii_digit())
        .count();
    if !matches!(&token[end..], "" | "st" | "nd" | "rd" | "th") {
        return None;
    }
    token[..end].parse().ok()
}

fn year_token(token: &str) -> Option<i32> {
    let token = token.trim_matches([',', '.', ')', '(', ':', ';', '|']);
    (token.len() == 4).then(|| token.parse().ok()).flatten()
}

fn parse_iso_date_token(token: &str) -> Option<Date> {
    let cleaned = token.trim_matches(|ch: char| !(ch.is_ascii_digit() || ch == '-'));
    parse_date(cleaned).ok()
}

fn push_unique_date(dates: &mut Vec<Date>, date: Option<Date>) {
    match date {
        Some(date) if !dates.contains(&date) => dates.push(date),
        _ => {}
    }
}

fn date_mentions(text: &str) -> impl Iterator<Item = (Date, std::ops::Range<usize>)> + '_ {
    let mut tokens = text.split_whitespace().scan(0, |end, token| {
        let start = *end + text[*end..].find(token)?;
        *end = start + token.len();
        Some((start, token))
    });
    std::iter::from_fn(move || {
        while let Some((start, first)) = tokens.next() {
            if let Some(date) = parse_iso_date_token(first) {
                return Some((date, start..start + first.len()));
            }
            let mut following = tokens.clone();
            if let (Some((_, second)), Some((year_start, year))) =
                (following.next(), following.next())
                && let Some(year_number) = year_token(year)
                && let Some((month, day)) = month_number(first)
                    .zip(numeric_token(second))
                    .or_else(|| month_number(second).zip(numeric_token(first)))
                && let Ok(date) = Date::from_calendar_date(year_number, month, day)
            {
                return Some((date, start..year_start + year.len()));
            }
        }
        None
    })
}

fn candidate_dates_from_text(text: &str) -> Vec<Date> {
    let mut dates = Vec::new();
    for (date, _) in date_mentions(text) {
        push_unique_date(&mut dates, Some(date));
    }
    dates
}

const DEADLINE_CONTEXT_BYTES: usize = 100;
const ORGANIZER_MILESTONES: &[&str] = &[
    "call for papers due",
    "proposal submission",
    "proposal deadline",
    "proposal due",
    "proposals due",
];
const SUBMISSION_LABELS: &[&str] = &[
    "submission deadline",
    "paper submissions",
    "paper submission",
    "paper deadline",
    "papers deadline",
    "deadline for paper",
    "manuscript deadline",
    "manuscript submissions",
    "manuscript submission",
    "papers due",
    "full paper due",
    "paper-submission deadline",
];
const EXTENSION_LABELS: &[&str] = &[
    "final deadline",
    "extended deadline",
    "extended",
    "extension",
];
const LATER_MILESTONES: &[&str] = &[
    "notification",
    "acceptance",
    "camera",
    "registration",
    "travel grant",
    "workshop event",
    "event date",
    "conference begins",
    "conference dates",
    "conference date",
    "conference (",
    "conference:",
    "tutorial",
    "poster",
    "rebuttal",
    "grace period",
    "update window",
    "final papers",
    "final manuscript",
    "abstract",
];

fn before_next_milestone(text: &str) -> &str {
    let end = LATER_MILESTONES
        .iter()
        .chain(ORGANIZER_MILESTONES)
        .filter_map(|label| text.find(label))
        .min()
        .unwrap_or(text.len());
    &text[..end]
}

fn submission_is_pending(value: &str) -> bool {
    let mut words = value
        .split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '/'))
        .filter(|word| !word.is_empty())
        .skip_while(|word| matches!(*word, "date" | "deadline" | "is"));
    match words.next() {
        Some("tbd" | "tba" | "tbc" | "n/a" | "pending") => true,
        Some("coming") => words.next() == Some("soon"),
        Some("to") => {
            words.next() == Some("be")
                && matches!(words.next(), Some("announced" | "determined" | "confirmed"))
        }
        _ => false,
    }
}

fn has_pending_submission(text: &str) -> bool {
    let lowered = text.to_ascii_lowercase();
    SUBMISSION_LABELS.iter().any(|label| {
        lowered
            .match_indices(label)
            .any(|(start, _)| submission_is_pending(&lowered[start + label.len()..]))
    })
}

fn event_date_prefix(text: &str) -> bool {
    // These are schedule field labels immediately before a date, not venue names
    // occurring elsewhere in the surrounding call.
    let mut words = text
        .rsplit(|ch: char| !ch.is_ascii_alphabetic())
        .filter(|word| !word.is_empty())
        .skip_while(|word| {
            is_weekday(word)
                || matches!(
                    *word,
                    "date"
                        | "dates"
                        | "tentative"
                        | "begins"
                        | "starts"
                        | "held"
                        | "on"
                        | "will"
                        | "be"
                        | "take"
                        | "takes"
                        | "place"
                        | "from"
                        | "is"
                )
        });
    matches!(
        words.next(),
        Some("conference" | "symposium" | "meeting" | "event" | "workshop")
    )
}

fn range_date_prefix(text: &str) -> bool {
    let mut words = text.split_whitespace().rev();
    if !matches!(words.next(), Some("-" | "–" | "—" | "to" | "through")) {
        return false;
    }
    words.next().is_some_and(|word| {
        numeric_token(word).is_some()
            || year_token(word).is_some()
            || parse_iso_date_token(word).is_some()
    })
}

fn range_date_suffix(text: &str) -> bool {
    let text = text.trim_start();
    text.strip_prefix(['-', '–', '—'])
        .or_else(|| text.strip_prefix("to "))
        .or_else(|| text.strip_prefix("through "))
        .and_then(|rest| rest.split_whitespace().next())
        .is_some_and(|word| {
            month_number(word).is_some()
                || numeric_token(word).is_some()
                || parse_iso_date_token(word).is_some()
        })
}

fn is_weekday(word: &str) -> bool {
    matches!(
        word,
        "mon"
            | "monday"
            | "tue"
            | "tuesday"
            | "wed"
            | "wednesday"
            | "thu"
            | "thursday"
            | "fri"
            | "friday"
            | "sat"
            | "saturday"
            | "sun"
            | "sunday"
    )
}

fn date_label_value_prefix(value: &str) -> bool {
    // "Paper submission (including …)" is still the paper row. Other remarks may limit it to a side track.
    let value = value
        .trim_start()
        .strip_prefix('(')
        .and_then(|rest| rest.split_once(')'))
        .filter(|(remark, _)| remark.starts_with("including"))
        .map_or(value, |(_, rest)| rest);
    value
        .split(|ch: char| !ch.is_ascii_alphabetic())
        .filter(|word| !word.is_empty())
        .all(|word| {
            is_weekday(word)
                || matches!(
                    word,
                    "date"
                        | "deadline"
                        | "due"
                        | "is"
                        | "on"
                        | "at"
                        | "extended"
                        | "to"
                        | "final"
                        | "submission"
                        | "submissions"
                )
        })
}

fn candidate_deadline_dates_from_signal(signal: &str) -> Vec<Date> {
    let lowered = signal.to_ascii_lowercase();
    let mut dates = Vec::new();
    let mut has_extension = false;
    // Labels inside the same record can overlap (e.g. "paper submission deadline").
    for &keyword in SUBMISSION_LABELS.iter().chain(EXTENSION_LABELS) {
        let mut search_from = 0;
        while let Some(relative) = lowered[search_from..].find(keyword) {
            let position = search_from + relative;
            let keyword_end = position + keyword.len();
            search_from = keyword_end;
            let wide_context_start =
                floor_char_boundary(signal, position.saturating_sub(DEADLINE_CONTEXT_BYTES));
            let wide_context_end = ceil_char_boundary(signal, keyword_end + DEADLINE_CONTEXT_BYTES);
            let leading = &lowered[wide_context_start..keyword_end];
            let organizer_end = ORGANIZER_MILESTONES
                .iter()
                .filter_map(|label| {
                    leading
                        .rfind(label)
                        .map(|start| wide_context_start + start + label.len())
                })
                .max();
            let is_extension = EXTENSION_LABELS.contains(&keyword);
            if is_extension && !paper_extension_context(&lowered[..position], false) {
                continue;
            }
            // A call can itself be due from organizers. Only a subsequent submission label
            // can make an extension after that milestone relevant to authors.
            if organizer_end.is_some_and(|end| {
                end > position
                    || (is_extension
                        && contains_any(&lowered[end..position], SUBMISSION_LABELS).is_none())
            }) {
                continue;
            }
            let mut wide_context_start = organizer_end.unwrap_or(wide_context_start);
            // Flattened schedules can put a dated abstract registration immediately
            // before a paper deadline. Neither its label nor its date belongs to the paper.
            if !is_extension
                && let Some(offset) = last_label_end(
                    &lowered[wide_context_start..position],
                    &["abstract", "registration"],
                )
            {
                let start = wide_context_start + offset;
                if let Some((_, span)) = date_mentions(&signal[start..position]).next() {
                    wide_context_start = start + span.end;
                }
            }
            let context_start =
                floor_char_boundary(signal, position.saturating_sub(45)).max(wide_context_start);
            let context = &lowered[context_start..keyword_end];
            let wide_context = &lowered[wide_context_start..wide_context_end];
            if context.contains("camera")
                || context.contains("notification")
                || context.contains("acceptance")
                || context.contains("registration")
                || [
                    "travel grant",
                    "poster",
                    "demo",
                    "tutorial",
                    "artifact",
                    "proposal",
                    "revision",
                    "rebuttal",
                    "final version",
                    "final paper",
                    "final manuscript",
                ]
                .iter()
                .any(|word| context.contains(word))
                || non_submission_deadline_context(wide_context)
            {
                continue;
            }
            if context.contains("abstract") && !context.contains("full paper") {
                continue;
            }
            let before_start =
                floor_char_boundary(signal, position.saturating_sub(90)).max(wide_context_start);
            // An earlier organizer date cannot be the author date. Keep date-first
            // author records only when an explicit boundary separates the fields.
            let before_start = if organizer_end.is_some() && !is_extension {
                lowered[before_start..position]
                    .rfind(['.', ';', '|'])
                    .and_then(|offset| {
                        let start = before_start + offset + 1;
                        contains_any(&lowered[start..position], EXTENSION_LABELS)
                            .is_none()
                            .then_some(start)
                    })
                    .unwrap_or(position)
            } else {
                before_start
            };
            let before = &signal[before_start..position];
            let before_date = date_mentions(before).last().and_then(|(date, span)| {
                let prefix = &lowered[before_start..before_start + span.start];
                let suffix = before[span.end..].trim_start_matches([',', ')', ':']);
                (!event_date_prefix(prefix)
                    && !range_date_prefix(prefix)
                    && !before[span.clone()].ends_with('.')
                    && !suffix.contains(['.', ';', '|'])
                    && suffix.split_whitespace().all(|word| {
                        matches!(
                            word.trim_matches(|ch: char| !ch.is_ascii_alphabetic())
                                .to_ascii_lowercase()
                                .as_str(),
                            "" | "paper"
                                | "papers"
                                | "manuscript"
                                | "submission"
                                | "full"
                                | "technical"
                                | "regular"
                                | "workshop"
                                | "firm"
                                | "final"
                        )
                    }))
                .then_some(date)
            });
            let after_start = keyword_end;
            let after_end = ceil_char_boundary(signal, (after_start + 200).min(signal.len()));
            let after = &signal[after_start..after_end];
            let lowered_after = &lowered[after_start..after_end];
            if (keyword.ends_with("submission") && lowered_after.starts_with('s'))
                || (matches!(
                    keyword,
                    "paper submission"
                        | "paper submissions"
                        | "manuscript submission"
                        | "manuscript submissions"
                        | "extended"
                ) && lowered_after.trim_start().starts_with("deadline"))
            {
                continue;
            }
            if submission_is_pending(lowered_after) {
                continue;
            }
            let after_lowered = before_next_milestone(lowered_after);
            let after = &after[..after_lowered.len()];
            // In a date-first schedule the next date belongs to the next milestone,
            // even if the preceding label ended in “: Final Deadline”.
            let date_first = before_date.is_some()
                || (is_extension
                    && date_mentions(before).last().is_some_and(|(_, span)| {
                        let label = lowered[before_start + span.end..position].trim_start();
                        SUBMISSION_LABELS.iter().any(|key| label.starts_with(key))
                    }));
            let mut after_dates = date_mentions(after).take_while(|(_, span)| {
                let prefix = &after_lowered[..span.start];
                if date_first
                    && ["acceptance notification", "notification of acceptance"]
                        .iter()
                        .any(|label| lowered_after[span.end..].trim_start().starts_with(label))
                {
                    return false;
                }
                !event_date_prefix(prefix)
                    && !range_date_prefix(prefix)
                    && !range_date_suffix(&after_lowered[span.end..])
            });
            let first_after = after_dates
                .next()
                .filter(|(_, span)| {
                    !matches!(
                        keyword,
                        "paper submission"
                            | "paper submissions"
                            | "full paper due"
                            | "paper-submission deadline"
                    ) || date_label_value_prefix(&after_lowered[..span.start])
                })
                .map(|(date, _)| date);
            let prefer_after = before_date.is_none()
                || (first_after.is_some()
                    && (is_extension
                        || after.trim_start().starts_with(':')
                        || context.contains("regular paper submission")));
            let selected = if prefer_after {
                first_after
            } else {
                before_date
            };
            push_unique_date(&mut dates, selected);
            has_extension |= is_extension;
            if selected.is_some()
                && (after_lowered.contains("extended")
                    || after_lowered.contains("final deadline")
                    || after_lowered.contains("extension"))
                && !non_submission_deadline_context(after_lowered)
            {
                has_extension = true;
                push_unique_date(
                    &mut dates,
                    if prefer_after {
                        after_dates.next().map(|(date, _)| date)
                    } else {
                        first_after
                    },
                );
            }
        }
    }
    if has_extension && let Some(latest) = dates.iter().copied().max() {
        return vec![latest];
    }
    dates
}

fn non_submission_deadline_context(context: &str) -> bool {
    let lowered = context.to_ascii_lowercase();
    let positive_submission = [
        "paper submission",
        "papers due",
        "full paper",
        "technical paper",
        "manuscript",
        "abstract",
        "workshop paper",
        "call for workshop papers",
    ]
    .iter()
    .any(|needle| lowered.contains(needle));

    let negative_context = [
        "camera",
        "notification",
        "acceptance",
        "registration",
        "rebuttal",
        "travel grant",
        "student travel",
        "poster",
        "demo",
        "tutorial",
        "final version",
        "material due",
        "proposal",
        "revision",
    ]
    .iter()
    .any(|needle| lowered.contains(needle));

    negative_context && !positive_submission
}

fn select_deadline_date(dates: &[Date], issue: Date) -> Option<Date> {
    dates
        .iter()
        .copied()
        .filter(|date| *date >= issue)
        .min()
        .or_else(|| dates.iter().copied().max())
}

fn inferred_deadline_from_signals(signals: &[String], issue_date: &str) -> Option<String> {
    let issue = parse_date(issue_date).ok()?;
    let dates: Vec<Date> = signals
        .iter()
        .flat_map(|signal| candidate_deadline_dates_from_signal(signal))
        .collect();
    Some(select_deadline_date(&dates, issue)?.to_string())
}

fn last_label_end(text: &str, labels: &[&str]) -> Option<usize> {
    labels
        .iter()
        .filter_map(|label| text.rfind(label).map(|start| start + label.len()))
        .max()
}

fn paper_extension_context(prefix: &str, require_label: bool) -> bool {
    let label_end = last_label_end(prefix, SUBMISSION_LABELS);
    if require_label && label_end.is_none() {
        return false;
    }
    // Keep the qualifier before "submission deadline" (e.g. "Abstract"), even
    // when its original date and clock put it far from the word "extended".
    let start = prefix[..label_end.unwrap_or(0)]
        .rfind([';', '|', '.'])
        .map_or(0, |at| at + 1);
    let owner = &prefix[start..];
    before_next_milestone(owner) == owner
}

fn inline_aoe_cutoff(signal: &str, date: Date, icml_row: bool) -> Option<OffsetDateTime> {
    if signal.starts_with("AI-assisted ") {
        return None;
    }
    let lowered = signal.to_ascii_lowercase();
    if !(lowered.contains("aoe") || lowered.contains("anywhere on earth"))
        || candidate_deadline_dates_from_signal(signal).as_slice() != [date]
    {
        return None;
    }
    let mut matches = date_mentions(&lowered)
        .scan(0, |previous_end, (found, span)| {
            let start = *previous_end;
            *previous_end = span.end;
            Some((start, found, span))
        })
        .filter_map(|(record_start, found, span)| {
            if found != date {
                return None;
            }
            let before = &lowered[record_start..span.start];
            if before_next_milestone(before) != before {
                return None;
            }
            let label_end = last_label_end(before, SUBMISSION_LABELS).or_else(|| {
                // An extension inherits its paper label, never the original date's clock.
                if !paper_extension_context(&lowered[..record_start], true) {
                    return None;
                }
                last_label_end(before, EXTENSION_LABELS)
            })?;
            if !date_label_value_prefix(&before[label_end..]) {
                return None;
            }
            let value = before_next_milestone(&lowered[span.end..]).trim_matches(|ch: char| {
                ch.is_whitespace() || matches!(ch, ',' | '.' | ';' | ':' | ')' | '|')
            });
            let value = value
                .split_once("(aoe, utc-12). ")
                .map_or(value, |(clock, _)| clock.trim_end());
            // ICML's checked-in row has a dangling "or" after its complete clock.
            // Do not accept arbitrary alternative clocks or unknown zones.
            let value = if icml_row {
                value.strip_suffix(" or")?
            } else {
                value
            };
            let clock = value
                .strip_suffix("anywhere on earth (aoe, utc-12")
                .or_else(|| value.strip_suffix("anywhere on earth (aoe"))
                .or_else(|| value.strip_suffix("anywhere on earth"))
                .or_else(|| value.strip_suffix("aoe"))?
                .trim_matches(|ch: char| ch.is_whitespace() || matches!(ch, '(' | ')' | ','));
            let clock = clock.strip_prefix("at ").unwrap_or(clock);
            let time = Time::parse(clock, format_description!("[hour padding:none]:[minute]"))
                .or_else(|_| {
                    Time::parse(
                        clock,
                        format_description!("[hour padding:none]:[minute]:[second]"),
                    )
                })
                .or_else(|_| {
                    let normalized;
                    let clock = if clock.ends_with(".m.") {
                        normalized = clock.replace('.', "");
                        &normalized
                    } else {
                        clock
                    };
                    Time::parse(
                        clock,
                        format_description!(
                            "[hour repr:12 padding:none]:[minute][optional [ ]][period case:lower]"
                        ),
                    )
                })
                .ok()?;
            Some(date.with_time(time).assume_offset(AOE))
        });
    let first = matches.next()?;
    matches.all(|other| other == first).then_some(first)
}

fn deadline_cutoff_from_evidence(
    url: &str,
    edition: Option<i32>,
    signals: &[String],
    date: Date,
) -> Option<OffsetDateTime> {
    let edition = edition?;
    if !trusted_cfp_url(url)
        || edition_in_url(url).is_some_and(|year| year != edition)
        || (date.year() != edition && date.year() + 1 != edition)
    {
        return None;
    }
    let mut cutoffs = signals.iter().filter_map(|signal| {
        let icml_row = url == "https://icml.cc/Conferences/2027/CallForPapers"
            && signal == "Full paper submission deadline: January 22, 2027 11:59 PM AOE or";
        inline_aoe_cutoff(signal, date, icml_row)
    });
    let first = cutoffs.next()?;
    cutoffs.all(|other| other == first).then_some(first)
}

fn nearest_submission(
    source: &CfpSource,
    signals: &[String],
    issue_date: &str,
    as_of: OffsetDateTime,
) -> Option<(Date, Option<OffsetDateTime>)> {
    select_submission_round(
        signals
            .iter()
            .flat_map(|signal| candidate_deadline_dates_from_signal(signal)),
        |date| deadline_cutoff_from_evidence(&source.url, source.edition, signals, date),
        issue_date,
        as_of,
    )
}

fn select_submission_round(
    dates: impl Iterator<Item = Date>,
    cutoff_for: impl Fn(Date) -> Option<OffsetDateTime>,
    issue_date: &str,
    as_of: OffsetDateTime,
) -> Option<(Date, Option<OffsetDateTime>)> {
    let issue = parse_date(issue_date).ok()?;
    let mut next = None;
    let mut latest = None;
    for date in dates {
        let cutoff = cutoff_for(date);
        let open = cutoff.map_or(date >= issue, |cutoff| {
            as_of < cutoff && cutoff.to_offset(KST).date() >= issue
        });
        if open && next.is_none_or(|(selected, _)| date < selected) {
            next = Some((date, cutoff));
        }
        if latest.is_none_or(|(selected, _)| date > selected) {
            latest = Some((date, cutoff));
        }
    }
    next.or(latest)
}

fn google_api_key() -> Option<String> {
    ["GOOGLE_AI_API_KEY", "GOOGLE_API_KEY", "GEMINI_API_KEY"]
        .iter()
        .filter_map(|name| env::var(name).ok())
        .map(|value| value.trim().to_string())
        .find(|value| !value.is_empty())
}

fn cfp_ai_model_names() -> Vec<String> {
    let configured = env::var("CFP_AI_MODELS")
        .or_else(|_| env::var("GOOGLE_AI_FALLBACK_MODELS"))
        .unwrap_or_default();
    let primary = env::var("GOOGLE_AI_MODEL").unwrap_or_default();
    let defaults = if primary.trim().is_empty() && configured.trim().is_empty() {
        "models/gemini-2.5-flash-lite"
    } else {
        ""
    };
    let mut names = Vec::new();
    for raw in primary
        .split(',')
        .chain(configured.split(','))
        .chain(defaults.split(','))
    {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let model = if trimmed.starts_with("models/") {
            trimmed.to_string()
        } else {
            format!("models/{trimmed}")
        };
        if !names.contains(&model) {
            names.push(model);
        }
    }
    names
}

fn env_truthy(name: &str) -> bool {
    env::var(name).ok().is_some_and(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}

fn cfp_ai_fallback_enabled() -> bool {
    env_truthy("CFP_AI_FALLBACK_ENABLED") || env_truthy("CFP_AI_FALLBACK")
}

fn cfp_ai_max_requests() -> usize {
    env::var("CFP_AI_MAX_REQUESTS")
        .ok()
        .and_then(|value| value.trim().parse::<usize>().ok())
        .unwrap_or(3)
}

fn cfp_ai_target_tokens() -> Vec<String> {
    env::var("CFP_AI_TARGETS")
        .unwrap_or_default()
        .split(',')
        .map(|token| token.trim().to_ascii_lowercase())
        .filter(|token| !token.is_empty())
        .collect()
}

fn cfp_ai_target_matches(source: &CfpSource, targets: &[String]) -> bool {
    if targets.is_empty() {
        return true;
    }
    let acronym = source.acronym.to_ascii_lowercase();
    let title = source.title.to_ascii_lowercase();
    targets
        .iter()
        .any(|target| acronym == *target || title.contains(target))
}

fn strip_model_thinking(value: &str) -> String {
    let mut output = value.to_string();
    loop {
        let lowered = output.to_ascii_lowercase();
        let Some(start) = lowered.find("<think>") else {
            break;
        };
        let Some(relative_end) = lowered[start..].find("</think>") else {
            break;
        };
        let end = start + relative_end + "</think>".len();
        output.replace_range(start..end, "");
    }
    output.trim().to_string()
}

fn parse_ai_deadline_text(text: &str) -> Option<AiDeadlineFinding> {
    let stripped = strip_model_thinking(text);
    let candidate = if let Some(start) = stripped.find('{') {
        let end = stripped.rfind('}')?;
        &stripped[start..=end]
    } else {
        stripped.as_str()
    };
    serde_json::from_str(candidate).ok()
}

fn trusted_cfp_url(value: &str) -> bool {
    if value
        .chars()
        .any(|ch| ch.is_control() || ch.is_whitespace() || matches!(ch, '<' | '>' | '"' | '`'))
    {
        return false;
    }
    let Ok(url) = reqwest::Url::parse(value) else {
        return false;
    };
    let host = url.host_str().unwrap_or_default();
    matches!(url.scheme(), "https" | "http")
        // URLs allow `&` and `;` here, which Markdown and HTML read as a character reference.
        && host
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
        && url.username().is_empty()
        && url.password().is_none()
        && contains_any(&value.to_ascii_lowercase(), BLOCKED_CFP_SOURCE_PATTERNS).is_none()
        && TRUSTED_DOMAINS
            .lines()
            .filter(|d| !d.is_empty())
            .any(|domain| {
                if let Some(exact) = domain.strip_prefix('=') {
                    return host == exact && url.scheme() == "https" && url.port().is_none();
                }
                host == domain
                    || host
                        .strip_suffix(domain)
                        .is_some_and(|prefix| prefix.ends_with('.'))
            })
}

fn trusted_ai_source_url(source_url: &str, source: &CfpSource) -> bool {
    if !trusted_cfp_url(source_url) {
        return false;
    }
    let (Ok(found), Ok(configured)) = (
        reqwest::Url::parse(source_url),
        reqwest::Url::parse(&source.url),
    ) else {
        return false;
    };
    let host = found.host_str().unwrap_or_default();
    let venue = source.acronym.to_ascii_lowercase();
    for domain in [format!("ieee-{venue}.org"), format!("conf-{venue}.org")] {
        if host == domain || host.ends_with(&format!(".{domain}")) {
            return true;
        }
    }
    let normalize_path = |url: &reqwest::Url| {
        edition_in_url(url.as_str())
            .map(|year| url.path().replace(&year.to_string(), "{year}"))
            .unwrap_or_else(|| url.path().to_string())
    };
    host.trim_start_matches("www.")
        == configured
            .host_str()
            .unwrap_or_default()
            .trim_start_matches("www.")
        && normalize_path(&found) == normalize_path(&configured)
}

fn accepted_ai_deadline_signal(
    finding: AiDeadlineFinding,
    source: &CfpSource,
    model: &str,
) -> Option<AiDeadlineSignal> {
    let status = finding.status.to_ascii_lowercase();
    if !matches!(status.as_str(), "found" | "active" | "closed") {
        return None;
    }
    let deadline = finding.deadline.as_deref()?.trim();
    parse_date(deadline).ok()?;
    let evidence = compact_whitespace(&finding.evidence);
    if evidence.len() < 24 || !evidence.to_ascii_lowercase().contains("deadline") {
        return None;
    }
    let source_url = finding.source_url.trim();
    if !trusted_ai_source_url(source_url, source) {
        return None;
    }
    if !candidate_deadline_dates_from_signal(&evidence)
        .iter()
        .any(|date| date.to_string() == deadline)
    {
        return None;
    }
    Some(AiDeadlineSignal {
        deadline: Some(deadline.to_string()),
        source_url: source_url.to_string(),
        signal: format!(
            "AI-assisted official CFP lookup via {model}: {evidence} Source: {source_url}"
        ),
    })
}

fn cfp_ai_prompt(source: &CfpSource, issue_date: &str, fetch_status: &str) -> String {
    format!(
        "Find the official CFP paper or manuscript submission deadline for this research venue source. Use only official society, publisher, or venue pages. If the current URL is inaccessible, use Google Search grounding to find the official current page. Do not use WikiCFP, WASET, OMICS, SCIRP, conference-index, allconferencealert, or generic SEO deadline aggregators. Return JSON only with fields: status ('found' or 'not_found'), deadline (YYYY-MM-DD or null), evidence (one short quote containing the deadline wording), source_url (official URL used). Exclude deadlines for organizers to submit workshop proposals or publish calls for papers, as well as notification, camera-ready, registration, and event dates. Issue date: {issue_date}. Fetch status from crawler: {fetch_status}. Venue title: {}. Acronym: {}. Venue type: {}. Track: {}. Configured URL: {}.",
        source.title, source.acronym, source.venue_type, source.track, source.url
    )
}

async fn ai_deadline_signal(
    client: &reqwest::Client,
    source: &CfpSource,
    issue_date: &str,
    fetch_status: &str,
    remaining: &mut usize,
) -> Result<Option<AiDeadlineSignal>, BodyError> {
    let Some(mut api_key) =
        google_api_key().and_then(|key| reqwest::header::HeaderValue::from_str(&key).ok())
    else {
        return Ok(None);
    };
    api_key.set_sensitive(true);
    let prompt = cfp_ai_prompt(source, issue_date, fetch_status);
    for model in cfp_ai_model_names() {
        let endpoint =
            format!("https://generativelanguage.googleapis.com/v1beta/{model}:generateContent");
        let body = json!({
            "contents": [{"role": "user", "parts": [{"text": prompt}]}],
            "tools": [{"google_search": {}}],
            "generationConfig": {
                "temperature": 0.0,
                "maxOutputTokens": 1200
            }
        });
        let Ok(response) = client
            .post(&endpoint)
            .header("x-goog-api-key", api_key.clone())
            .json(&body)
            .send()
            .await
        else {
            continue;
        };
        if !response.status().is_success() {
            if matches!(
                response.status().as_u16(),
                400 | 404 | 429 | 500 | 502 | 503 | 504
            ) {
                continue;
            }
            return Ok(None);
        }
        let bytes = match bounded_body(response, AI_RESPONSE_LIMIT, remaining).await {
            Ok(bytes) => bytes,
            Err(BodyError::Read) => continue,
            Err(error) => return Err(error),
        };
        let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            continue;
        };
        let text = value["candidates"]
            .as_array()
            .and_then(|candidates| candidates.first())
            .and_then(|candidate| candidate["content"]["parts"].as_array())
            .map(|parts| {
                parts
                    .iter()
                    .filter_map(|part| part["text"].as_str())
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default();
        let Some(finding) = parse_ai_deadline_text(&text) else {
            continue;
        };
        if let Some(signal) = accepted_ai_deadline_signal(finding, source, &model) {
            return Ok(Some(signal));
        }
    }
    Ok(None)
}

fn should_use_ai_deadline_fallback(
    source: &CfpSource,
    fetch_status: &str,
    targets: &[String],
) -> bool {
    if !cfp_ai_fallback_enabled() || !cfp_ai_target_matches(source, targets) {
        return false;
    }
    env_truthy("CFP_AI_ASSIST_ALL_NO_DEADLINE") || fetch_status != "fetched"
}

fn signal_deadline_sort_key(signal: &str, issue: Date) -> (u8, i64) {
    let dates = candidate_deadline_dates_from_signal(signal);
    let Some(selected) = select_deadline_date(&dates, issue) else {
        return (2, i64::MAX);
    };
    if selected >= issue {
        (0, (selected - issue).whole_days())
    } else {
        (1, (issue - selected).whole_days())
    }
}

fn useful_deadline_signal(signal: &str) -> bool {
    let lowered = signal.to_ascii_lowercase();
    if lowered.contains("submission of camera-ready")
        || lowered.contains("submission of camera ready")
    {
        return false;
    }
    if !candidate_deadline_dates_from_signal(signal).is_empty() {
        return true;
    }
    let journal_deadline_evidence = (lowered.contains("special issue")
        || lowered.contains("feature topic")
        || lowered.contains("call for special issue proposals"))
        && (lowered.contains("deadline")
            || lowered.contains("manuscript")
            || lowered.contains("submission"));
    journal_deadline_evidence || lowered.contains("manuscript submission deadline")
}

fn contains_any<'a>(value: &str, patterns: &'a [&'a str]) -> Option<&'a str> {
    patterns
        .iter()
        .copied()
        .find(|pattern| value.contains(pattern))
}

fn validate_source_quality(items: &[CfpItem]) -> RadarResult<()> {
    for item in items {
        let url = item.url.to_ascii_lowercase();
        let haystack = format!(
            "{} {} {} {} {}",
            url,
            item.title.to_ascii_lowercase(),
            item.acronym.to_ascii_lowercase(),
            item.track.to_ascii_lowercase(),
            item.public_note.to_ascii_lowercase()
        );
        if let Some(pattern) = contains_any(&haystack, BLOCKED_CFP_SOURCE_PATTERNS) {
            return Err(format!(
                "CFP source quality gate rejected {}: blocked low-quality pattern `{}`",
                item.acronym, pattern
            )
            .into());
        }
        if !trusted_cfp_url(&item.url) {
            return Err(format!(
                "CFP source quality gate rejected {}: untrusted CFP domain `{}`; use an official society, publisher, or venue URL and extend the allowlist intentionally if needed",
                item.acronym, item.url
            )
            .into());
        }
    }
    Ok(())
}

fn element_text(element: scraper::ElementRef<'_>) -> String {
    visible_text(element, false)
}

fn visible_text(element: scraper::ElementRef<'_>, struck: bool) -> String {
    let text = element
        .descendants()
        .filter_map(|node| {
            let value = node.value().as_text()?;
            let excluded = node
                .ancestors()
                .filter_map(scraper::ElementRef::wrap)
                .any(|parent| match parent.value().name() {
                    "script" | "style" | "noscript" => true,
                    "del" | "s" | "strike" => !struck,
                    _ => false,
                });
            (!excluded).then_some(value.text.as_ref())
        })
        .collect::<Vec<_>>()
        .join(" ");
    compact_whitespace(&text)
}

struct DeadlineEvidence {
    signals: Vec<String>,
    from_records: bool,
    withdrawn: bool,
}

impl From<Vec<String>> for DeadlineEvidence {
    fn from(signals: Vec<String>) -> Self {
        Self {
            signals,
            from_records: false,
            withdrawn: false,
        }
    }
}

fn deadline_evidence_from_html(html: &str, issue_date: &str) -> DeadlineEvidence {
    evidence_from_html(html, issue_date, false)
}

/// The evidence every step must use for a source. A conference's co-located workshops
/// have their own deadlines, which are not the conference's.
fn source_evidence(source: &CfpSource, html: &str, issue_date: &str) -> DeadlineEvidence {
    evidence_from_html(html, issue_date, source.venue_type == "Conference")
}

fn evidence_from_html(html: &str, issue_date: &str, main_only: bool) -> DeadlineEvidence {
    let own = |text: String| {
        if main_only {
            without_workshop_rounds(&text)
        } else {
            text
        }
    };
    let document = scraper::Html::parse_document(html);
    let blocks = scraper::Selector::parse("tr, li, p, dd, .paragraph--type--cfp-date")
        .expect("static selector");
    let records = scraper::Selector::parse("tr, li, dd, .paragraph--type--cfp-date")
        .expect("static selector");
    let mut signals = Vec::new();
    let mut withdrawn = false;
    let mut parsed_records = std::collections::HashSet::new();
    for element in document.select(&blocks) {
        // A parsed record owns its dates; child paragraphs must not restore superseded ones.
        if element
            .ancestors()
            .any(|ancestor| parsed_records.contains(&ancestor.id()))
        {
            continue;
        }
        // Paragraphs may split a single record's label and date; only skip nested records.
        if element.select(&records).next().is_some() {
            continue;
        }
        let mut text = element_text(element);
        if element.value().name() == "dd"
            && let Some(label) = element
                .prev_siblings()
                .filter_map(scraper::ElementRef::wrap)
                .next()
            && label.value().name() == "dt"
        {
            text = format!("{} {text}", element_text(label));
        }
        // An unqualified date in a paper call's schedule is not a general submission label.
        if element.value().name() == "li"
            && text
                .split_once(':')
                .is_some_and(|(key, _)| key.trim().eq_ignore_ascii_case("submission date"))
            && crate::xml_tag(html, "title")
                .to_ascii_lowercase()
                .starts_with("call for papers |")
            && element
                .parent()
                .and_then(scraper::ElementRef::wrap)
                .is_some_and(|list| {
                    let schedule = element_text(list).to_ascii_lowercase();
                    schedule.contains("notification")
                        && schedule.contains("camera ready")
                        && ![
                            "proposal",
                            "workshop",
                            "poster",
                            "abstract",
                            "demo",
                            "short paper",
                        ]
                        .iter()
                        .any(|label| schedule.contains(label))
                })
        {
            text.insert_str(0, "Paper ");
        }
        let text = own(text);
        if !candidate_deadline_dates_from_signal(&text).is_empty() || has_pending_submission(&text)
        {
            parsed_records.insert(element.id());
            if !signals.contains(&text) {
                signals.push(text);
            }
        } else if !candidate_deadline_dates_from_signal(&own(visible_text(element, true)))
            .is_empty()
        {
            // The record had a submission date, and the venue struck it out.
            withdrawn = true;
        }
    }
    if signals.is_empty() {
        if withdrawn {
            // Never recover a struck date or borrow another milestone from flattened text.
            return DeadlineEvidence {
                signals,
                from_records: true,
                withdrawn,
            };
        }
        return deadline_signals_from_text(&own(element_text(document.root_element())), issue_date)
            .into();
    }
    if let Ok(issue) = parse_date(issue_date) {
        signals.sort_by_key(|signal| signal_deadline_sort_key(signal, issue));
    }
    signals.truncate(8);
    DeadlineEvidence {
        signals,
        from_records: true,
        withdrawn,
    }
}

/// Cuts each clause such as "Workshop paper submission: June 28", up to the next
/// submission label that is not a workshop's.
fn without_workshop_rounds(text: &str) -> String {
    let lowered = text.to_ascii_lowercase();
    let mut labels = SUBMISSION_LABELS
        .iter()
        .flat_map(|label| lowered.match_indices(label))
        .map(|(start, _)| {
            let owner = lowered[..start]
                .trim_end_matches(|ch: char| !ch.is_ascii_alphabetic())
                .trim_end_matches("paper")
                .trim_end_matches("full ")
                .trim_end();
            let owner = owner.strip_suffix('s').unwrap_or(owner);
            (start, owner.strip_suffix("workshop").map(str::len))
        })
        .collect::<Vec<_>>();
    labels.sort_unstable();
    let mut output = String::with_capacity(text.len());
    let mut from = 0;
    let mut skipping = false;
    for (start, workshop) in labels {
        match workshop {
            Some(owner) if !skipping => {
                output.push_str(&text[from..owner.max(from)]);
                skipping = true;
            }
            None if skipping => {
                from = start;
                skipping = false;
            }
            _ => {}
        }
    }
    if !skipping {
        output.push_str(&text[from..]);
    }
    output
}

/// Select a planning date from a saved official schedule, without a network request.
pub fn submission_date(html: &str, issue_date: &str) -> Option<String> {
    inferred_deadline_from_signals(
        &deadline_evidence_from_html(html, issue_date).signals,
        issue_date,
    )
}

fn deadline_signals_from_text(text: &str, issue_date: &str) -> Vec<String> {
    let compact = compact_whitespace(text);
    let text = compact.as_str();
    let lowered = text.to_ascii_lowercase();
    let keywords = [
        "deadline",
        "submission",
        "papers due",
        "full paper due",
        "manuscript",
        "important dates",
        "call for papers",
        "cfp",
    ];
    let mut signals = Vec::new();
    for keyword in keywords {
        let mut search_from = 0;
        while let Some(relative) = lowered[search_from..].find(keyword) {
            let position = search_from + relative;
            let context_before = if matches!(keyword, "important dates" | "call for papers" | "cfp")
            {
                0
            } else {
                90
            };
            let start = floor_char_boundary(text, position.saturating_sub(context_before));
            let start = text[..start].rfind(' ').map_or(0, |index| index + 1);
            // A clipped “call for papers due” would turn the organizer's deadline
            // into “papers due”, or leave its extension without an owner.
            let lookback = floor_char_boundary(text, start.saturating_sub(DEADLINE_CONTEXT_BYTES));
            let start = ORGANIZER_MILESTONES
                .iter()
                .filter_map(|label| {
                    let end = floor_char_boundary(text, start + label.len());
                    lowered[lookback..end].rfind(label)
                })
                .max()
                .map_or(start, |offset| lookback + offset);
            let end = ceil_char_boundary(text, position + 650);
            let snippet = text[start..end].trim();
            if snippet.len() > 24
                && useful_deadline_signal(snippet)
                && !signals.iter().any(|seen| seen == snippet)
            {
                signals.push(snippet.to_owned());
            }
            if signals.len() >= 40 {
                break;
            }
            search_from = (position + keyword.len()).min(lowered.len());
        }
        if signals.len() >= 40 {
            break;
        }
    }
    if let Ok(issue) = parse_date(issue_date) {
        signals.sort_by_key(|signal| signal_deadline_sort_key(signal, issue));
    } else {
        signals.sort_by_key(|signal| candidate_deadline_dates_from_signal(signal).is_empty());
    }
    signals.truncate(8);
    signals
}

const PAGE_LIMIT: usize = 8 * 1024 * 1024;
const SOURCE_LIMIT: usize = 16 * 1024 * 1024;
const AI_RESPONSE_LIMIT: usize = 1024 * 1024;
const OVERSIZED: &str = "response too large";
const UNDATED: &str = "primary CFP has no verified submission date";

/// Was there a page that has the last word on what an earlier run found?
fn was_read(status: &str) -> bool {
    status == "fetched" || status == UNDATED
}

#[derive(Debug, PartialEq)]
enum BodyError {
    Read,
    TooLarge,
}

async fn bounded_body(
    mut response: reqwest::Response,
    limit: usize,
    remaining: &mut usize,
) -> Result<Vec<u8>, BodyError> {
    let limit = limit.min(*remaining);
    if response.content_length().is_some_and(|n| n > limit as u64) {
        return Err(BodyError::TooLarge);
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| BodyError::Read)? {
        if chunk.len() > limit - bytes.len() {
            return Err(BodyError::TooLarge);
        }
        // A later read failure must not refund earlier chunks to another attempt.
        *remaining -= chunk.len();
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

async fn bounded_html(
    response: reqwest::Response,
    remaining: &mut usize,
) -> Result<String, BodyError> {
    let bytes = bounded_body(response, PAGE_LIMIT, remaining).await?;
    Ok(String::from_utf8(bytes)
        .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned()))
}

/// Where a link leads, what it says and the page it is on.
#[derive(Debug, Clone)]
struct PageLink {
    url: reqwest::Url,
    label: String,
    page: Arc<str>,
}

/// The first links of a page. No page of a venue needs more, and a hostile one costs no more.
const LINK_LIMIT: usize = 3000;

fn page_links(html: &str, page: &str) -> Vec<PageLink> {
    let Ok(base) = reqwest::Url::parse(page) else {
        return Vec::new();
    };
    let page: Arc<str> = page.into();
    let anchors = scraper::Selector::parse("a[href]").expect("valid selector");
    scraper::Html::parse_document(html)
        .select(&anchors)
        .take(LINK_LIMIT)
        .filter_map(|link| {
            let mut url = base.join(link.attr("href")?.trim()).ok()?;
            url.set_fragment(None);
            (url.as_str().len() <= 500).then(|| PageLink {
                url,
                label: element_text(link).chars().take(200).collect(),
                page: page.clone(),
            })
        })
        .collect()
}

#[derive(Debug)]
struct CfpPage {
    status: String,
    url: String,
    html: String,
    /// Those of every page that was read on the way here.
    links: Vec<PageLink>,
}

impl CfpPage {
    fn oversized(mut self) -> Self {
        self.status = OVERSIZED.into();
        self.html = String::new();
        self.links.clear();
        self
    }
}

#[derive(Clone)]
struct CfpHttpClient {
    primary: reqwest::Client,
    system: reqwest::Client,
}

impl CfpHttpClient {
    async fn get(&self, url: &str) -> Result<reqwest::Response, reqwest::Error> {
        match self.primary.get(url).send().await {
            Ok(response) => Ok(response),
            Err(error) if error.is_timeout() => Err(error),
            Err(_) => self.system.get(url).send().await,
        }
    }
}

fn cfp_http_client(
    system_tls: bool,
    user_agent: &str,
    redirects: bool,
) -> RadarResult<reqwest::Client> {
    let builder = reqwest::Client::builder()
        .timeout(Duration::from_secs(18))
        .user_agent(user_agent)
        .redirect(if redirects {
            reqwest::redirect::Policy::custom(|attempt| {
                if attempt.previous().len() >= 5 || !trusted_cfp_url(attempt.url().as_str()) {
                    attempt.stop()
                } else {
                    attempt.follow()
                }
            })
        } else {
            reqwest::redirect::Policy::none()
        });
    Ok(if system_tls {
        builder.use_native_tls()
    } else {
        builder.use_rustls_tls()
    }
    .build()?)
}

async fn fetch_cfp_page(client: &CfpHttpClient, url: &str, remaining: &mut usize) -> CfpPage {
    let mut page = CfpPage {
        status: "fetch failed".to_string(),
        url: url.to_string(),
        html: String::new(),
        links: Vec::new(),
    };
    if !trusted_cfp_url(url) {
        page.status = "untrusted URL".to_string();
        return page;
    }
    let Ok(response) = client.get(url).await else {
        return page;
    };
    if !response.status().is_success() {
        page.status = format!("http {}", response.status());
        return page;
    }
    page.url = response.url().to_string();
    match bounded_html(response, remaining).await {
        Ok(html) => {
            page.status = "fetched".to_string();
            let frames = cfp_frame_urls(&html, &page.url);
            let has_frames = !frames.is_empty();
            page.links = page_links(&html, &page.url);
            page.html = html;
            for url in frames {
                if let Ok(response) = client.get(&url).await
                    && response.status().is_success()
                {
                    let url = response.url().to_string();
                    match bounded_html(response, remaining).await {
                        Ok(html) => {
                            page.links.extend(page_links(&html, &url));
                            page.html.push_str(&html);
                        }
                        Err(BodyError::TooLarge) => return page.oversized(),
                        Err(BodyError::Read) => {}
                    }
                }
            }
            if has_frames {
                let base = reqwest::Url::parse(&page.url).expect("validated source URL");
                let call_url = crate::xml_blocks(&page.html, "a")
                    .into_iter()
                    .find_map(|link| {
                        let (href, label) = crate::html_link(link);
                        let label = label.to_ascii_lowercase();
                        if !label.contains("cfp") && !label.contains("call for paper") {
                            return None;
                        }
                        let url = base.join(&href).ok()?;
                        (trusted_cfp_url(url.as_str()) && !url.path().ends_with(".pdf"))
                            .then_some(url)
                    });
                if let Some(url) = call_url
                    && let Ok(response) = client.get(url.as_str()).await
                    && response.status().is_success()
                {
                    let url = response.url().to_string();
                    match bounded_html(response, remaining).await {
                        Ok(html) => {
                            page.links.extend(page_links(&html, &url));
                            page.html.push_str(&html);
                            page.url = url;
                        }
                        Err(BodyError::TooLarge) => return page.oversized(),
                        Err(BodyError::Read) => {}
                    }
                }
            }
        }
        Err(BodyError::TooLarge) => return page.oversized(),
        Err(BodyError::Read) => page.status = "decode failed".to_string(),
    }
    page
}

fn cfp_frame_urls(html: &str, base_url: &str) -> Vec<String> {
    let Ok(base) = reqwest::Url::parse(base_url) else {
        return Vec::new();
    };
    html.split("<frame")
        .skip(1)
        .filter_map(|part| {
            if !part.starts_with(char::is_whitespace) {
                return None;
            }
            let tag = part.split('>').next()?;
            let source = ["src=\"", "src='"].iter().find_map(|prefix| {
                let value = tag.get(tag.find(prefix)? + prefix.len()..)?;
                value.split(prefix.chars().last()?).next()
            })?;
            let url = base.join(source).ok()?;
            trusted_cfp_url(url.as_str()).then(|| url.to_string())
        })
        .take(4)
        .collect()
}

fn source_edition(source: &CfpSource) -> Option<i32> {
    source.edition.or_else(|| edition_in_url(&source.url))
}

fn edition_in_url(url: &str) -> Option<i32> {
    url.split(|ch: char| !ch.is_ascii_digit())
        .filter(|token| token.len() == 4)
        .filter_map(|token| token.parse::<i32>().ok())
        .filter(|year| (2020..=2100).contains(year))
        .max()
        .or_else(|| {
            ["nsdi", "atc", "usenixsecurity", "aaai-", "sec"]
                .iter()
                .find_map(|prefix| {
                    let suffix = url.split(prefix).nth(1)?;
                    let year = suffix.get(..2)?.parse::<i32>().ok()?;
                    (20..=99).contains(&year).then_some(2000 + year)
                })
        })
}

fn next_edition_url(source: &CfpSource, year: i32) -> Option<String> {
    let candidate = if let Some(template) = &source.edition_url_template {
        template.replace("{year}", &year.to_string())
    } else {
        let previous = source_edition(source)?;
        if source.url.contains(&previous.to_string()) {
            source.url.replace(&previous.to_string(), &year.to_string())
        } else {
            let old = format!("{:02}", previous % 100);
            let new = format!("{:02}", year % 100);
            let mut url = source.url.clone();
            for prefix in ["nsdi", "atc", "usenixsecurity", "aaai-", "sec"] {
                url = url.replace(&format!("{prefix}{old}"), &format!("{prefix}{new}"));
            }
            url
        }
    };
    (candidate != source.url && trusted_cfp_url(&candidate)).then_some(candidate)
}

/// A heading may spell the edition out or shorten it to an apostrophe and two digits.
fn names_edition(heading: &str, year: i32) -> bool {
    let short = format!("{:02}", year % 100);
    heading.contains(&year.to_string())
        || ["'", "’", "&#039;", "&#39;", "&apos;", "&rsquo;", "&#8217;"]
            .iter()
            .flat_map(|mark| heading.split(mark).skip(1))
            .filter_map(|rest| rest.strip_prefix(&short))
            .any(|rest| !rest.starts_with(|ch: char| ch.is_ascii_alphanumeric()))
}

/// A new edition's site can rename its pages. Read its front page, but accept only
/// the call that page links to on the same site, never the front page itself.
async fn moved_edition_page(
    client: &CfpHttpClient,
    source: &CfpSource,
    year: i32,
    issue_date: &str,
    remaining: &mut usize,
) -> Option<CfpPage> {
    let mut root = reqwest::Url::parse(&source.url).ok()?;
    let host = root.host_str()?.to_string();
    if !host.contains(&year.to_string()) || root.path() == "/" {
        return None;
    }
    root.set_path("/");
    root.set_query(None);
    root.set_fragment(None);
    let on_site = |url: &str| {
        reqwest::Url::parse(url).is_ok_and(|url| {
            url.host_str() == Some(host.as_str()) && !url.path().contains(&(year - 1).to_string())
        })
    };
    let front = fetch_cfp_page(client, root.as_str(), remaining).await;
    if front.status != OVERSIZED && !on_site(&front.url) {
        return None;
    }
    let page = resolve_primary_cfp_page(client, source, front, issue_date, remaining).await;
    (page.status == OVERSIZED || (is_cfp_document_url(&page.url) && on_site(&page.url)))
        .then_some(page)
}

fn confirms_edition(
    source: &CfpSource,
    page: &CfpPage,
    year: i32,
    issue_date: &str,
    previous_deadline: Option<&str>,
) -> bool {
    let heading = ["title", "h1", "h2"]
        .iter()
        .map(|tag| crate::xml_tag(&page.html, tag))
        .collect::<Vec<_>>()
        .join(" ");
    page.status == "fetched"
        && names_edition(&heading, year)
        && edition_in_url(&page.url).is_none_or(|edition| edition == year)
        && inferred_deadline_from_signals(
            &source_evidence(source, &page.html, issue_date).signals,
            issue_date,
        )
        .and_then(|deadline| parse_date(&deadline).ok())
        .is_some_and(|date| {
            (year - 1..=year).contains(&date.year())
                && previous_deadline.is_none_or(|previous| date.to_string().as_str() > previous)
        })
}

fn is_cfp_document_url(value: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(value) else {
        return false;
    };
    let path = url.path().to_ascii_lowercase();
    path.contains("cfp") || (path.contains("call") && path.contains("paper"))
}

fn same_venue_url(source: &CfpSource, base_url: &str, target: &str) -> bool {
    if trusted_ai_source_url(target, source) {
        return true;
    }
    let (Ok(base), Ok(target)) = (reqwest::Url::parse(base_url), reqwest::Url::parse(target))
    else {
        return false;
    };
    let Some((directory, _)) = base.path().rsplit_once('/') else {
        return false;
    };
    base.host_str().map(|host| host.trim_start_matches("www."))
        == target
            .host_str()
            .map(|host| host.trim_start_matches("www."))
        && target.path().starts_with(&format!("{directory}/"))
}

fn official_cfp_link(source: &CfpSource, page: &CfpPage) -> Option<String> {
    if is_cfp_document_url(&page.url) || source.venue_type.to_ascii_lowercase().contains("journal")
    {
        return None;
    }
    let base = reqwest::Url::parse(&page.url).ok()?;
    let edition = edition_in_url(&page.url).or(source.edition);
    let workshop = source.venue_type.to_ascii_lowercase().contains("workshop");
    crate::xml_blocks(&html_without_comments(&page.html), "a")
        .into_iter()
        .filter_map(|link| {
            let (href, label) = crate::html_link(link);
            let url = base.join(&href).ok()?;
            let label = label.to_ascii_lowercase();
            let path = url.path().to_ascii_lowercase();
            let context = format!("{label} {path}");
            let same_venue = same_venue_url(source, &page.url, url.as_str());
            if !trusted_cfp_url(url.as_str())
                || !same_venue
                || url.as_str() == page.url
                || path.ends_with(".pdf")
                || edition
                    .zip(edition_in_url(url.as_str()))
                    .is_some_and(|(expected, found)| expected != found)
                || ["proposal", "poster", "tutorial", "demo"]
                    .iter()
                    .any(|word| context.contains(word))
                || context.contains("workshop") != workshop
            {
                return None;
            }
            let priority = if (label.contains("call") && label.contains("paper"))
                || is_cfp_document_url(url.as_str())
            {
                0
            } else if label.contains("website") && url.host_str() != base.host_str() {
                1
            } else {
                return None;
            };
            Some((priority, url.to_string()))
        })
        .min_by_key(|(priority, _)| *priority)
        .map(|(_, url)| url)
}

fn same_host(a: &str, b: &str) -> bool {
    let host = |url: &str| {
        reqwest::Url::parse(url)
            .ok()
            .and_then(|url| url.host_str().map(str::to_string))
    };
    host(a).is_some_and(|name| host(b) == Some(name))
}

fn same_site(a: &str, b: &str) -> bool {
    let host = |url: &str| {
        reqwest::Url::parse(url)
            .ok()?
            .host_str()
            .map(|host| host.trim_start_matches("www.").to_string())
    };
    host(a).is_some_and(|name| host(b) == Some(name))
}

/// Is this the address of a repository, or of something in one?
fn github_repository(parts: &[&str]) -> bool {
    // Pages of GitHub itself, where others have the name of an owner
    const SERVICES: &[&str] = &[
        "about",
        "account",
        "apps",
        "codespaces",
        "collections",
        "contact",
        "copilot",
        "customer-stories",
        "dashboard",
        "enterprise",
        "events",
        "explore",
        "features",
        "issues",
        "join",
        "login",
        "logout",
        "marketplace",
        "new",
        "notifications",
        "organizations",
        "orgs",
        "pricing",
        "pulls",
        "search",
        "security",
        "sessions",
        "settings",
        "signup",
        "site",
        "solutions",
        "sponsors",
        "stars",
        "team",
        "topics",
        "trending",
        "users",
    ];
    let named = |name: &str, more: &str| {
        name.chars()
            .all(|ch| ch.is_ascii_alphanumeric() || more.contains(ch))
    };
    let [owner, repository, below @ ..] = parts else {
        return false;
    };
    !SERVICES.contains(owner)
        && named(owner, "-")
        && named(repository, "-_.")
        && below
            .first()
            .is_none_or(|kind| ["tree", "blob", "raw", "releases", "archive"].contains(kind))
}

/// A template may be on an official site, in a GitHub repository or in the Overleaf gallery.
fn template_url(value: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(value) else {
        return false;
    };
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || value.len() > 500
        || value
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace() || "<>\"'`()[]|\\*".contains(ch))
    {
        return false;
    }
    let parts: Vec<&str> = url
        .path()
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    match url.host_str() {
        Some("github.com") => github_repository(&parts),
        Some("www.overleaf.com") => matches!(parts.as_slice(), ["latex", "templates", _, ..]),
        _ => trusted_cfp_url(value),
    }
}

/// A call that is over needs no template, and a journal has the same one for all of its calls.
fn has_template_use(item: &CfpItem) -> bool {
    !item.is_closed() && !is_journal(item)
}

/// A page that could not be read says nothing about the template that the same call had before.
fn kept_template(item: &CfpItem, old: Option<&CfpItem>) -> Option<CfpTemplate> {
    let template = old?.template.clone()?;
    (!was_read(&item.fetch_status) && has_template_use(item) && valid_template(item, &template))
        .then_some(template)
}

fn valid_template(item: &CfpItem, template: &CfpTemplate) -> bool {
    !is_journal(item)
        && template_url(&template.url)
        && trusted_cfp_url(&template.page)
        && same_site(&template.page, &item.url)
}

/// Lowercase words, each after a space: "LaTeX_styleFiles" becomes " latex style files ".
fn spaced_words(text: &str) -> String {
    let mut words = String::from(" ");
    let mut lower = false;
    for ch in text.chars() {
        if (!ch.is_alphanumeric() || lower && ch.is_uppercase()) && !words.ends_with(' ') {
            words.push(' ');
        }
        if ch.is_alphanumeric() {
            words.extend(ch.to_lowercase());
        }
        lower = ch.is_lowercase();
    }
    if !words.ends_with(' ') {
        words.push(' ');
    }
    // Nobody writes "La TeX".
    words.replace(" la te x", " latex")
}

/// An address with spaces for what is escaped in it, which mostly is a space.
fn unescaped(address: &str) -> String {
    let mut parts = address.split('%');
    let first = parts.next().unwrap_or_default().to_string();
    parts.fold(first, |text, part| {
        text + " " + part.get(2..).unwrap_or_default()
    })
}

fn path_words(url: &str) -> String {
    reqwest::Url::parse(url).map_or_else(
        |_| String::new(),
        |url| spaced_words(&unescaped(url.path())),
    )
}

/// The host and the folders of an address, without those of a day: "/uploads/2026/08/", "/2026/12/05/".
fn folders(url: &str) -> Vec<&str> {
    let mut folders: Vec<_> = url.split('/').skip(2).collect();
    let digits = |folder: Option<&&str>, n: usize| {
        folder.is_some_and(|text| text.len() == n && text.bytes().all(|byte| byte.is_ascii_digit()))
    };
    while let Some(at) =
        (1..folders.len()).find(|&at| digits(folders.get(at), 4) && digits(folders.get(at + 1), 2))
    {
        let day = usize::from(digits(folders.get(at + 2), 2));
        folders.drain(at..=at + 1 + day);
    }
    folders
}

fn other_year(source: &CfpSource, text: &str) -> bool {
    let years = text
        .split(|ch: char| !ch.is_ascii_digit())
        .filter(|token| token.len() == 4)
        .filter_map(|token| token.parse::<i32>().ok())
        .filter(|year| (2000..=2100).contains(year));
    source.edition.is_some_and(|edition| {
        years
            .chain(edition_in_url(&text.to_ascii_lowercase()))
            .any(|year| year != edition)
    })
}

/// Many sites keep their earlier years, and some hosts serve many venues. `call`: the page of the call.
fn other_edition_or_venue(source: &CfpSource, call: &str, url: &str) -> bool {
    let (ours, theirs) = (folders(call), folders(url));
    if theirs
        .iter()
        .any(|folder| other_year(source, &unescaped(folder)))
    {
        return true;
    }
    // The folder with the name of the venue has those of others beside it: "/mobicom/2027/", "/conference/nsdi27/".
    let name = |text: &str| -> String {
        text.chars()
            .filter(char::is_ascii_alphabetic)
            .map(|ch| ch.to_ascii_lowercase())
            .collect()
    };
    let venue = name(&source.acronym);
    !venue.is_empty()
        && same_site(url, call)
        && !theirs
            .iter()
            .skip(1)
            .any(|folder| name(folder).contains(&venue))
        && ours
            .iter()
            .skip(1)
            .position(|folder| name(folder) == venue)
            .is_some_and(|at| theirs.len() > at + 1 && ours[1..=at] == theirs[1..=at])
}

/// Are these the words of something else than the papers of this call?
fn other_call(source: &CfpSource, words: &str) -> bool {
    has_any(
        words,
        &[" poster", " demo", " tutorial", " phd", " rebuttal"],
    ) || !is_workshop_source(source) && words.contains(" workshop")
}

fn is_workshop_source(source: &CfpSource) -> bool {
    source.venue_type.to_ascii_lowercase().contains("workshop")
}

fn has_any(words: &str, wanted: &[&str]) -> bool {
    contains_any(words, wanted).is_some()
}

fn path_ends_with(url: &reqwest::Url, endings: &[&str]) -> bool {
    let path = url.path().to_ascii_lowercase();
    endings.iter().any(|ending| path.ends_with(ending))
}

const OTHER_FILES: &[&str] = &[
    ".pdf", ".doc", ".docx", ".dotx", ".ppt", ".pptx", ".potx", ".png", ".jpg", ".jpeg", ".ics",
];

/// Finds the link to a LaTeX template that needs the least searching afterwards.
fn official_template(source: &CfpSource, page: &CfpPage) -> Option<CfpTemplate> {
    const TEMPLATE: &[&str] = &[
        " template",
        " style file",
        " stylefile",
        " author kit",
        " authorkit",
    ];
    const LATEX: &[&str] = &[" latex", " acmart", " ieeetran", " llncs"];
    const FILES: &[&str] = &[" style", " class", " kit", " package"];
    const OTHER: &[&str] = &[
        " response",
        " slide",
        " powerpoint",
        " cover letter",
        " checklist",
        " copyright",
        " artifact",
        " video",
        " newsletter",
        " proposal",
        " faq",
    ];
    let read: HashSet<&str> = page.links.iter().map(|link| &*link.page).collect();
    page.links
        .iter()
        .filter_map(|link| {
            let url = link.url.as_str();
            let words = spaced_words(&link.label) + &path_words(url);
            let latex = has_any(&words, LATEX);
            let archive = path_ends_with(&link.url, &[".zip"]);
            let file = archive || path_ends_with(&link.url, &[".cls", ".sty", ".tex"]);
            let named = has_any(&words, TEMPLATE) && (latex || !has_any(&words, &[" word "]))
                || latex && (file || has_any(&words, FILES));
            if !named
                || has_any(&words, OTHER)
                || other_call(source, &words)
                || path_ends_with(&link.url, OTHER_FILES)
                || read.contains(url)
                || !same_site(&link.page, &page.url)
                || !trusted_cfp_url(&link.page)
                || !template_url(url)
                || other_year(source, &link.label)
                || [url, &*link.page]
                    .iter()
                    .any(|url| other_edition_or_venue(source, &page.url, url))
                || *link.page != page.url && other_call(source, &path_words(&link.page))
            {
                return None;
            }
            let rank = match link.url.host_str() {
                Some("github.com") => 1,
                Some("www.overleaf.com") => 4,
                _ if archive => 0,
                _ if same_site(url, &page.url) => 3,
                _ => 2, // the general template of a publisher
            };
            Some((rank, link))
        })
        .min_by_key(|(rank, _)| *rank)
        .map(|(_, link)| CfpTemplate {
            url: link.url.to_string(),
            page: link.page.to_string(),
        })
}

/// Up to two pages of the same site that tell authors how to write a paper.
fn author_pages(source: &CfpSource, page: &CfpPage) -> Vec<String> {
    const WANTED: [&[&str]; 3] = [
        &[" template", " style", " format", " latex"],
        &[" instruction", " guideline", " author kit"],
        &[" author", " submission", " submit"],
    ];
    const OTHER: &[&str] = &[
        " call for",
        " registration",
        " visa",
        " hotel",
        " travel",
        " sponsor",
        " proposal",
        " reviewer",
        " chair",
        " committee",
        " camera",
        " accepted",
        " login",
        " sign in",
        " contact",
    ];
    let mut seen: HashSet<&str> = page.links.iter().map(|link| &*link.page).collect();
    let mut found: Vec<(usize, &str)> = Vec::new();
    for link in &page.links {
        let url = link.url.as_str();
        let name = url.trim_end_matches('/').rsplit_once('/');
        let name = name.map_or_else(String::new, |(_, name)| {
            path_words(&format!("https://x/{name}"))
        });
        let words = spaced_words(&link.label) + &name;
        let Some(rank) = WANTED.iter().position(|wanted| has_any(&words, wanted)) else {
            continue;
        };
        if !has_any(&words, OTHER)
            && !other_call(source, &(words + &path_words(url)))
            && !path_ends_with(&link.url, OTHER_FILES)
            && !path_ends_with(&link.url, &[".zip", ".tex", ".sty", ".cls"])
            && trusted_cfp_url(url)
            && same_site(url, &page.url)
            && !other_year(source, &link.label)
            && !other_edition_or_venue(source, &page.url, url)
            && seen.insert(url)
        {
            found.push((rank, url));
        }
    }
    found.sort_by_key(|(rank, _)| *rank);
    found.truncate(2);
    found.into_iter().map(|(_, url)| url.to_string()).collect()
}

/// Reads a page of the site that `page` is on. It may only lead on within that site, and to the same call.
async fn fetch_author_page(
    client: &CfpHttpClient,
    source: &CfpSource,
    page: &str,
    url: &str,
    remaining: &mut usize,
) -> Option<Vec<PageLink>> {
    let mut url = url.to_string();
    for _ in 0..3 {
        let response = client.get(&url).await.ok()?;
        if response.status().is_redirection() {
            let to = response
                .headers()
                .get(reqwest::header::LOCATION)?
                .to_str()
                .ok()?;
            url = response.url().join(to).ok()?.to_string();
            if !trusted_cfp_url(&url)
                || !same_site(&url, page)
                || other_edition_or_venue(source, page, &url)
                || other_call(source, &path_words(&url))
            {
                return None;
            }
            continue;
        }
        let html = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)?
            .to_str()
            .ok()?
            .contains("html");
        if !response.status().is_success() || !html {
            return None;
        }
        let html = bounded_html(response, remaining).await.ok()?;
        return Some(page_links(&html, &url));
    }
    None
}

/// Looks for the template of an open call on the pages that were read for it, then on two more.
/// The deadline is settled by now, and nothing that goes wrong here is an error.
async fn find_template(
    client: &CfpHttpClient,
    source: &CfpSource,
    page: &mut CfpPage,
    remaining: &mut usize,
) -> Option<CfpTemplate> {
    if let Some(found) = official_template(source, page) {
        return Some(found);
    }
    for url in author_pages(source, page) {
        if let Some(links) = fetch_author_page(client, source, &page.url, &url, remaining).await {
            page.links.extend(links);
        }
    }
    official_template(source, page)
}

/// Whether a call page has the last word: a date, a pending date or a struck-out one.
fn states_submission(source: &CfpSource, page: &CfpPage, issue_date: &str) -> bool {
    let evidence = source_evidence(source, &page.html, issue_date);
    evidence.withdrawn
        || inferred_deadline_from_signals(&evidence.signals, issue_date).is_some()
        || evidence
            .signals
            .iter()
            .any(|signal| has_pending_submission(signal))
}

fn has_edition_date(source: &CfpSource, page: &CfpPage, issue_date: &str) -> bool {
    let signals = source_evidence(source, &page.html, issue_date).signals;
    inferred_deadline_from_signals(&signals, issue_date)
        .and_then(|date| parse_iso_date_token(&date))
        .is_some_and(|date| {
            source
                .edition
                .is_none_or(|year| (year - 1..=year).contains(&date.year()))
        })
}

async fn resolve_primary_cfp_page(
    client: &CfpHttpClient,
    source: &CfpSource,
    mut page: CfpPage,
    issue_date: &str,
    remaining: &mut usize,
) -> CfpPage {
    if page.status == "fetched"
        && source
            .edition
            .zip(edition_in_url(&page.url))
            .is_some_and(|(expected, found)| expected != found)
    {
        page.status = "primary CFP unavailable — verify official link".to_string();
        page.html.clear();
        return page;
    }
    for _ in 0..2 {
        let Some(url) = official_cfp_link(source, &page) else {
            break;
        };
        let mut next = fetch_cfp_page(client, &url, remaining).await;
        if next.status == OVERSIZED {
            return next;
        }
        let same_edition = source
            .edition
            .is_none_or(|year| edition_in_url(&next.url).is_none_or(|found| found == year));
        if next.status != "fetched"
            || !same_edition
            || !same_venue_url(source, &page.url, &next.url)
        {
            page.status = "primary CFP unavailable — verify official link".to_string();
            page.html.clear();
            break;
        }
        // Some venues keep the dates on their front page and only the topics on the call page.
        if same_host(&page.url, &next.url)
            && has_edition_date(source, &page, issue_date)
            && !states_submission(source, &next, issue_date)
        {
            page.links.append(&mut next.links);
            break;
        }
        page.links.append(&mut next.links);
        next.links = page.links;
        page = next;
    }
    if is_cfp_document_url(&page.url)
        && page.status == "fetched"
        && let Some(year) = source.edition
    {
        let evidence = source_evidence(source, &page.html, issue_date);
        let signals = evidence.signals;
        let dated = inferred_deadline_from_signals(&signals, issue_date)
            .and_then(|date| parse_iso_date_token(&date));
        let matches_edition = dated.map_or_else(
            || evidence.withdrawn || signals.iter().any(|signal| has_pending_submission(signal)),
            |date| (year - 1..=year).contains(&date.year()),
        );
        if !matches_edition {
            page.status = UNDATED.to_string();
            page.html.clear();
        }
    }
    page
}

fn edition_note(source: &CfpSource, year: i32) -> String {
    format!(
        "Official {} {year} submission call. Automatically resolved from {}.",
        source.acronym, source.url
    )
}

async fn resolve_source_page(
    client: &CfpHttpClient,
    mut source: CfpSource,
    issue_date: &str,
    previous: Option<&CfpItem>,
    remaining: &mut usize,
) -> (CfpSource, CfpPage) {
    source.edition = source_edition(&source);
    if let Some(previous) = previous
        && previous.acronym == source.acronym
        && previous.venue_type == source.venue_type
        && (previous.edition > source.edition
            || (previous.edition == source.edition
                && is_cfp_document_url(&previous.url)
                && !is_cfp_document_url(&source.url)))
        && trusted_cfp_url(&previous.url)
    {
        if let Some(year) = previous.edition
            && previous.edition > source.edition
        {
            source.public_note = edition_note(&source, year);
        }
        source.url = previous.url.clone();
        source.edition = previous.edition;
        source.deadline = None;
        source.conference_dates = previous.conference_dates.clone();
        source.location = previous.location.clone();
    }
    let issue_year = parse_date(issue_date).expect("validated issue date").year();
    if let Some(edition) = source.edition
        && edition <= issue_year
        && !source.venue_type.to_ascii_lowercase().contains("journal")
        && let Some(url) = next_edition_url(&source, (edition + 1).max(issue_year))
    {
        let next_year = (edition + 1).max(issue_year);
        let mut next_source = source.clone();
        next_source.url = url.clone();
        next_source.edition = Some(next_year);
        let page = fetch_cfp_page(client, &url, remaining).await;
        let missing = ["http 404", "http 410"]
            .iter()
            .any(|status| page.status.starts_with(status));
        let mut page =
            resolve_primary_cfp_page(client, &next_source, page, issue_date, remaining).await;
        if missing
            && let Some(moved) =
                moved_edition_page(client, &next_source, next_year, issue_date, remaining).await
        {
            page = moved;
        }
        if page.status == OVERSIZED {
            return (source, page);
        }
        let previous_deadline = previous
            .and_then(|item| item.configured_deadline.as_deref())
            .or(source.deadline.as_deref());
        if confirms_edition(
            &next_source,
            &page,
            next_year,
            issue_date,
            previous_deadline,
        ) {
            source.public_note = edition_note(&source, next_year);
            source.url = page.url.clone();
            source.edition = Some(next_year);
            source.deadline = None;
            source.conference_dates = "TBD / official page".to_string();
            source.location = "TBD / official page".to_string();
            return (source, page);
        }
    }
    let page = fetch_cfp_page(client, &source.url, remaining).await;
    let page = resolve_primary_cfp_page(client, &source, page, issue_date, remaining).await;
    if page.status == "fetched" {
        source.url = page.url.clone();
    }
    (source, page)
}

fn journal_calls_from_html(source: &CfpSource, html: &str) -> Vec<CfpSource> {
    let mut calls = Vec::new();
    let Ok(base) = reqwest::Url::parse(&source.url) else {
        return calls;
    };
    let html = html_without_comments(html);
    for table in crate::xml_blocks(&html, "table") {
        let heading = strip_html(table).to_ascii_lowercase();
        if !heading.contains("submission") || !heading.contains("deadline") {
            continue;
        }
        for row in crate::xml_blocks(table, "tr") {
            let cells = crate::xml_blocks(row, "td");
            if cells.len() < 3 {
                continue;
            }
            let deadline_text = compact_whitespace(&strip_html(cells[cells.len() - 1]));
            if deadline_text.to_ascii_lowercase().contains("closed") {
                continue;
            }
            let dates = candidate_dates_from_text(&deadline_text);
            let deadline = if deadline_text.to_ascii_lowercase().contains("extend")
                || deadline_text.to_ascii_lowercase().contains("final")
            {
                dates.iter().copied().max()
            } else if dates.len() == 1 {
                dates.first().copied()
            } else {
                None
            };
            let Some(deadline) = deadline else {
                continue;
            };
            let (href, title) = crate::html_link(cells[0]);
            let Ok(url) = base.join(&href) else {
                continue;
            };
            if href.is_empty() || title.is_empty() || !trusted_cfp_url(url.as_str()) {
                continue;
            }
            let mut call = special_issue_source(source, &title, url.to_string(), deadline);
            call.conference_dates = compact_whitespace(&strip_html(cells[1]));
            calls.push(call);
        }
    }
    for block in crate::xml_blocks(&html, "li") {
        let text = compact_whitespace(&strip_html(block));
        if !text.to_ascii_lowercase().contains("submission deadline") {
            continue;
        }
        let signals = vec![text];
        let Some(deadline) = inferred_deadline_from_signals(&signals, "2000-01-01")
            .and_then(|date| parse_date(&date).ok())
        else {
            continue;
        };
        let (href, title) = crate::html_link(block);
        let Ok(url) = base.join(&href) else { continue };
        if href.is_empty() || title.is_empty() || !trusted_cfp_url(url.as_str()) {
            continue;
        }
        calls.push(special_issue_source(
            source,
            &title,
            url.to_string(),
            deadline,
        ));
    }
    calls.sort_by(|a, b| a.url.cmp(&b.url));
    calls.dedup_by(|a, b| a.url == b.url);
    calls
}

fn special_issue_source(source: &CfpSource, title: &str, url: String, deadline: Date) -> CfpSource {
    let mut call = source.clone();
    call.title = format!(
        "{} — {title}",
        source.title.split(" — ").next().unwrap_or(&source.title)
    );
    call.url = url;
    call.deadline = Some(deadline.to_string());
    call.public_note = format!(
        "Special issue: {title}. Manuscript submission deadline: {deadline}. Source hub: {}",
        source.url
    );
    call
}

fn has_dated_submission_evidence(item: &CfpItem) -> bool {
    let Some(deadline) = item
        .configured_deadline
        .as_deref()
        .and_then(|date| parse_date(date).ok())
    else {
        return false;
    };
    item.deadline_signals
        .iter()
        .flat_map(|signal| candidate_deadline_dates_from_signal(signal))
        .any(|date| date == deadline)
}

fn checked_stored_cutoff(item: &CfpItem) -> Option<OffsetDateTime> {
    let cutoff = item.deadline_cutoff?;
    if !item.structured_deadline_signals {
        return None;
    }
    let date = parse_iso_date_token(item.configured_deadline.as_deref()?)?;
    let expected = deadline_cutoff_from_evidence(
        &item.evidence_url,
        item.edition,
        &item.deadline_signals,
        date,
    )?;
    (expected == cutoff && expected.offset() == cutoff.offset()).then_some(cutoff)
}

const MAX_VERIFICATION_AGE_DAYS: i64 = 7;

fn verification_is_recent(timestamp: Option<&str>, now: OffsetDateTime) -> bool {
    timestamp
        .and_then(|value| OffsetDateTime::parse(value, &Rfc3339).ok())
        .is_some_and(|verified| {
            let age = now - verified;
            age >= time::Duration::minutes(-5)
                && age <= time::Duration::days(MAX_VERIFICATION_AGE_DAYS)
        })
}

fn legacy_round_date(signal: &str) -> Option<Date> {
    // Old snapshots have no record provenance. Only use a standalone label and date.
    let text = signal.trim().to_ascii_lowercase();
    let value = SUBMISSION_LABELS
        .iter()
        .find_map(|&label| text.strip_prefix(label))?;
    let (date, span) = date_mentions(value).next()?;
    let suffix = value[span.end..].trim_matches(|ch: char| ch.is_whitespace() || ch == '.');
    (date_label_value_prefix(&value[..span.start]) && suffix.is_empty()).then_some(date)
}

fn cached_submission(
    item: &CfpItem,
    issue_date: &str,
    now: OffsetDateTime,
) -> Option<(Date, Option<OffsetDateTime>)> {
    let previous = parse_iso_date_token(item.configured_deadline.as_deref()?)?;
    let stored_cutoff = checked_stored_cutoff(item);
    if item.deadline_signals.len() < 2
        || !verification_is_recent(item.last_verified_at.as_deref(), now)
    {
        return Some((previous, stored_cutoff));
    }
    let later = item.deadline_signals.iter().filter_map(|signal| {
        let date = if item.structured_deadline_signals {
            match candidate_deadline_dates_from_signal(signal).as_slice() {
                [date] => *date,
                _ => return None,
            }
        } else {
            legacy_round_date(signal)?
        };
        (date > previous).then_some(date)
    });
    select_submission_round(
        std::iter::once(previous).chain(later),
        |date| {
            if date == previous {
                stored_cutoff
            } else if item.structured_deadline_signals {
                deadline_cutoff_from_evidence(
                    &item.evidence_url,
                    item.edition,
                    &item.deadline_signals,
                    date,
                )
            } else {
                None
            }
        },
        issue_date,
        now,
    )
}

fn same_cfp_call(source: &CfpSource, previous: &CfpItem) -> bool {
    source.acronym == previous.acronym
        && source.venue_type == previous.venue_type
        && source_edition(source) == previous.edition.or_else(|| edition_in_url(&previous.url))
        && (!is_journal(previous) || source.url == previous.url || source.title == previous.title)
}

fn item_from_source(
    mut source: CfpSource,
    fetch_status: String,
    evidence: impl Into<DeadlineEvidence>,
    issue_date: &str,
    previous: Option<&CfpItem>,
    verified_deadline: Option<String>,
) -> CfpItem {
    let DeadlineEvidence {
        signals,
        from_records,
        withdrawn,
    } = evidence.into();
    let now = now_utc();
    let cached = previous.filter(|item| {
        !was_read(&fetch_status)
            && same_cfp_call(&source, item)
            && item.last_verified_at.is_some()
            && has_dated_submission_evidence(item)
    });
    if source.event_metadata_edition.is_some_and(|edition| {
        source.edition != Some(edition)
            || edition_in_url(&source.url) != Some(edition)
            || (fetch_status != "fetched"
                && !cached.is_some_and(|item| {
                    item.conference_dates == source.conference_dates
                        && item.location == source.location
                        && verification_is_recent(item.last_verified_at.as_deref(), now)
                }))
    }) {
        source.conference_dates.clear();
        source.location = "TBD / official page".to_string();
    }
    let (detected, current_cutoff) = if fetch_status == "fetched" && from_records {
        let selected = verified_deadline
            .as_deref()
            .and_then(parse_iso_date_token)
            .map(|date| {
                (
                    date,
                    deadline_cutoff_from_evidence(&source.url, source.edition, &signals, date),
                )
            })
            .or_else(|| nearest_submission(&source, &signals, issue_date, now));
        selected.map_or((None, None), |(date, cutoff)| {
            (Some(date.to_string()), cutoff)
        })
    } else {
        (
            verified_deadline.or_else(|| inferred_deadline_from_signals(&signals, issue_date)),
            None,
        )
    };
    let detected = detected.filter(|candidate| {
        cached
            .and_then(|item| item.configured_deadline.as_ref())
            .is_none_or(|confirmed| candidate >= confirmed)
    });
    let verified = detected.is_some();
    let (deadline, deadline_cutoff) = if let Some(date) = detected {
        (Some(date), current_cutoff)
    } else if withdrawn {
        // Venues also strike out dates that have simply passed. Those may still age out.
        let past = source.deadline.filter(|date| date.as_str() < issue_date);
        (past, None)
    } else if let Some((date, cutoff)) =
        cached.and_then(|item| cached_submission(item, issue_date, now))
    {
        (Some(date.to_string()), cutoff)
    } else {
        (source.deadline, None)
    };
    let (days, status) = match deadline_cutoff {
        Some(cutoff) => cutoff_status(issue_date, cutoff, now),
        None => {
            let days = deadline
                .as_deref()
                .and_then(|date| days_until(issue_date, date));
            (days, deadline_status(days))
        }
    };
    let last_verified_at = if verified {
        Some(timestamp(now))
    } else {
        cached.and_then(|item| item.last_verified_at.clone())
    };
    let evidence_url = if verified {
        source.url.clone()
    } else {
        cached
            .map(|item| {
                if item.evidence_url.is_empty() {
                    item.url.clone()
                } else {
                    item.evidence_url.clone()
                }
            })
            .unwrap_or_default()
    };
    let deadline_verified =
        (verified || cached.is_some()) && verification_is_recent(last_verified_at.as_deref(), now);
    CfpItem {
        title: source.title,
        acronym: source.acronym,
        venue_type: configured_or_tbd(&source.venue_type),
        track: source.track,
        url: source.url,
        conference_dates: configured_or_tbd(&source.conference_dates),
        location: source.location,
        verified_rank: source.verified_rank,
        verified_rank_source: source.verified_rank_source,
        verified_rank_year: source.verified_rank_year,
        impact_factor: configured_or_tbd(&source.impact_factor),
        impact_factor_year: source.impact_factor_year,
        public_note: source.public_note,
        tags: source.tags,
        configured_deadline: deadline,
        deadline_cutoff,
        days_until_deadline: days,
        deadline_status: status,
        fetch_status,
        structured_deadline_signals: if verified {
            from_records
        } else {
            cached.is_some_and(|item| item.structured_deadline_signals)
        },
        deadline_signals: if signals.is_empty() || (!verified && cached.is_some()) {
            cached
                .map(|item| item.deadline_signals.clone())
                .unwrap_or_default()
        } else {
            signals
        },
        edition: source.edition,
        deadline_verified,
        last_verified_at,
        evidence_url,
        template: None,
    }
}

fn markdown_escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('|', "\\|")
        .replace(['\r', '\n'], " ")
        .replace('[', "\\[")
        .replace(']', "\\]")
        .replace('*', "\\*")
        .replace('_', "\\_")
        .replace('`', "\\`")
}

fn configured_or_tbd(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        "TBD / official page".to_string()
    } else {
        trimmed.to_string()
    }
}

fn cutoff_label(cutoff: OffsetDateTime) -> String {
    let kst = cutoff.to_offset(KST);
    let display = |dt: OffsetDateTime| {
        let fmt = if dt.second() == 0 {
            format_description!("[year]-[month]-[day] [hour]:[minute]")
        } else {
            format_description!("[year]-[month]-[day] [hour]:[minute]:[second]")
        };
        dt.format(fmt).expect("valid cutoff")
    };
    format!("{} AoE (UTC−12) / {} KST", display(cutoff), display(kst))
}

fn deadline_status_label(item: &CfpItem) -> (&str, &str) {
    if !item.deadline_verified {
        if item.last_verified_at.is_some() {
            ("stale — recheck required", "")
        } else {
            ("unverified — check official page", "")
        }
    } else if item.fetch_status != "fetched" {
        (&item.deadline_status, " · cached; verify official page")
    } else {
        (&item.deadline_status, "")
    }
}

fn deadline_label(item: &CfpItem) -> String {
    if let Some(deadline) = &item.configured_deadline {
        let (status, suffix) = deadline_status_label(item);
        format!("{deadline} ({status}){suffix}")
    } else if item.fetch_status == "http 403 Forbidden" {
        "Access restricted — check official page".to_string()
    } else if item.fetch_status == "fetched" {
        "No dated CFP posted on official page".to_string()
    } else if item.fetch_status.starts_with("http")
        || item.fetch_status == "fetch failed"
        || item.fetch_status.starts_with("primary CFP")
    {
        "Fetch blocked — verify official link".to_string()
    } else {
        "TBD / official page".to_string()
    }
}

fn impact_label(item: &CfpItem) -> String {
    let impact = item.impact_factor.trim();
    let year = item.impact_factor_year.trim();
    match (impact.is_empty(), year.is_empty()) {
        (true, _) => "N/A / verify official metric source".to_string(),
        (false, true) => impact.to_string(),
        (false, false) => format!("{impact} ({year})"),
    }
}

fn verified_rank_label(item: &CfpItem) -> String {
    let rank = item.verified_rank.trim();
    if rank.is_empty() {
        "—".to_string()
    } else {
        rank.to_string()
    }
}

fn verified_rank_source_label(item: &CfpItem) -> String {
    if item.verified_rank.trim().is_empty() {
        return "—".to_string();
    }
    let source = item.verified_rank_source.trim();
    let year = item.verified_rank_year.trim();
    match (source.is_empty(), year.is_empty()) {
        (true, _) => "verified source needed".to_string(),
        (false, true) => source.to_string(),
        (false, false) => format!("{source} ({year})"),
    }
}

fn compact_metric_label(item: &CfpItem) -> String {
    let impact = item.impact_factor.trim();
    if impact.is_empty()
        || impact.starts_with("N/A")
        || impact.eq_ignore_ascii_case("TBD")
        || impact.eq_ignore_ascii_case("TBD / official page")
        || impact.contains("update from latest")
        || impact.contains("annual refresh")
        || impact.contains("verify")
    {
        "—".to_string()
    } else {
        impact_label(item)
    }
}

fn has_verified_rank_or_metric(item: &CfpItem) -> bool {
    verified_rank_label(item) != "—"
        || verified_rank_source_label(item) != "—"
        || compact_metric_label(item) != "—"
}

fn is_wireless_or_communications(item: &CfpItem) -> bool {
    let track = item.track.to_ascii_lowercase();
    let tags = item.tags.join(" ").to_ascii_lowercase();
    [
        "wireless",
        "communication",
        "ran",
        "6g",
        "spectrum",
        "vehicular",
    ]
    .iter()
    .any(|needle| track.contains(needle) || tags.contains(needle))
}

fn is_journal(item: &CfpItem) -> bool {
    item.venue_type.to_ascii_lowercase().contains("journal")
}

fn journal_special_issue_signal_evidence(item: &CfpItem) -> bool {
    item.deadline_signals.iter().any(|signal| {
        let lowered = signal.to_ascii_lowercase();
        lowered.contains("special issue")
            || lowered.contains("feature topic")
            || lowered.contains("manuscript submission deadline")
            || lowered.contains("submission deadline")
            || lowered.contains("call for special issue proposals")
    })
}

fn is_workshop(item: &CfpItem) -> bool {
    item.venue_type.to_ascii_lowercase().contains("workshop")
}

fn is_conference(item: &CfpItem) -> bool {
    !is_journal(item) && !is_workshop(item)
}

fn deadline_sort_value(item: &CfpItem) -> i64 {
    item.days_until_deadline.unwrap_or(i64::MAX)
}

fn sorted_item_refs<'a>(items: impl Iterator<Item = &'a CfpItem>) -> Vec<&'a CfpItem> {
    let mut refs: Vec<&CfpItem> = items.collect();
    refs.sort_by(|a, b| {
        deadline_sort_value(a)
            .cmp(&deadline_sort_value(b))
            .then_with(|| a.track.cmp(&b.track))
            .then_with(|| a.acronym.cmp(&b.acronym))
    });
    refs
}

fn deadline_cell(item: &CfpItem) -> String {
    let (timing, label) = if let Some(cutoff) = item.deadline_cutoff {
        let timestamp = timestamp(cutoff);
        let (status, suffix) = deadline_status_label(item);
        let status = markdown_escape(status);
        (
            format!(" data-cfp-cutoff=\"{timestamp}\""),
            format!(
                "<time datetime=\"{timestamp}\">{}</time> <span data-cfp-cutoff-status>({status}){suffix}</span>",
                cutoff_label(cutoff)
            ),
        )
    } else {
        (String::new(), markdown_escape(&deadline_label(item)))
    };
    format!(
        "<span data-cfp-deadline=\"{}\" data-cfp-verified=\"{}\" data-cfp-last-verified=\"{}\" data-cfp-cached=\"{}\"{timing}>{label}</span>",
        item.configured_deadline.as_deref().unwrap_or_default(),
        item.deadline_verified,
        item.last_verified_at.as_deref().unwrap_or_default(),
        item.fetch_status != "fetched"
    )
}

fn venue_cell(item: &CfpItem) -> String {
    let short = item
        .acronym
        .strip_suffix(" CFP")
        .or_else(|| item.acronym.strip_suffix(" SI"))
        .unwrap_or(&item.acronym);
    let short = match item.edition {
        Some(year) => format!("{short} {year}"),
        None => short.to_string(),
    };
    let escape = |text: &str| {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('|', "&#124;")
            .replace(['\r', '\n'], " ")
    };
    let (full, topic) = if is_journal(item) {
        item.title
            .split_once(" — ")
            .map(|(full, topic)| (full, Some(topic)))
            .unwrap_or((&item.title, None))
    } else {
        (item.title.as_str(), None)
    };
    let topic = topic
        .map(|topic| format!("<span class=\"cfp-venue-topic\">{}</span>", escape(topic)))
        .unwrap_or_default();
    let calendar = if item.is_confirmed_open() {
        google_calendar_url(item)
            .map(|url| format!(" · <a href=\"{}\">+ GCal</a>", escape(&url)))
            .unwrap_or_default()
    } else {
        String::new()
    };
    let template = item
        .template
        .as_ref()
        .map(|template| {
            format!(
                " · <a href=\"{}\">LaTeX template</a>",
                escape(&template.url)
            )
        })
        .unwrap_or_default();
    format!(
        "<details class=\"cfp-venue\"><summary><span class=\"cfp-venue-name\">{}</span>{topic}</summary><span class=\"cfp-venue-full\">{}</span><span class=\"cfp-mobile-details\">{} · {}<br>{}<br>{}<br><a href=\"{}\">Official CFP</a>{template}{calendar}</span></details>",
        escape(&short),
        escape(full),
        escape(&item.venue_type),
        escape(&item.track),
        escape(&item.conference_dates),
        escape(&item.location),
        escape(&item.url)
    )
}

/// On a line of its own, so the column with the links stays narrow.
fn template_link(item: &CfpItem) -> String {
    item.template
        .as_ref()
        .map(|template| {
            format!(
                "<br>[LaTeX template]({})",
                template.url.replace('&', "&amp;")
            )
        })
        .unwrap_or_default()
}

fn render_watchlist_table(output: &mut String, items: &[&CfpItem]) {
    if items.is_empty() {
        output.push_str(
            "No sources configured for this group yet.

",
        );
        return;
    }
    output.push_str("<div class=\"cfp-table-scroll cfp-watchlist-table\" role=\"region\" aria-label=\"CFP watchlist\" tabindex=\"0\">\n\n");
    let show_rank_columns = items.iter().any(|item| has_verified_rank_or_metric(item));
    if show_rank_columns {
        output.push_str(
            "| Venue | Deadline | Field | Dates | Location | Verified rank | Rank source | Metric | Link |
",
        );
        output.push_str(
            "| --- | --- | --- | --- | --- | --- | --- | --- | --- |
",
        );
    } else {
        output.push_str(
            "| Venue | Deadline | Field | Dates | Location | Link |
",
        );
        output.push_str(
            "| --- | --- | --- | --- | --- | --- |
",
        );
    }
    for item in items {
        let venue = venue_cell(item);
        let cfp_link = format!(
            "[<span class=\"ui-icon\" data-icon=\"external-link\"></span> CFP]({}){}",
            item.url,
            template_link(item)
        );
        if show_rank_columns {
            output.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
                venue,
                deadline_cell(item),
                markdown_escape(&item.track),
                markdown_escape(&item.conference_dates),
                markdown_escape(&item.location),
                markdown_escape(&verified_rank_label(item)),
                markdown_escape(&verified_rank_source_label(item)),
                markdown_escape(&compact_metric_label(item)),
                cfp_link
            ));
        } else {
            output.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} |\n",
                venue,
                deadline_cell(item),
                markdown_escape(&item.track),
                markdown_escape(&item.conference_dates),
                markdown_escape(&item.location),
                cfp_link
            ));
        }
    }
    output.push_str("\n<p data-cfp-empty hidden>No current calls in this group.</p>\n</div>\n\n");
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    out
}

fn calendar_day(date: Date) -> String {
    date.format(format_description!("[year][month][day]"))
        .expect("valid date")
}

fn calendar_instant(value: OffsetDateTime) -> String {
    value
        .to_offset(UtcOffset::UTC)
        .format(format_description!(
            "[year][month][day]T[hour][minute][second]Z"
        ))
        .expect("valid calendar timestamp")
}

enum CalendarDates {
    AllDay(Date, Date),
    Timed(OffsetDateTime, OffsetDateTime),
}

fn calendar_dates(item: &CfpItem) -> Option<CalendarDates> {
    if let Some(cutoff) = item.deadline_cutoff {
        // Both calendar formats get a one-minute marker at the cutoff.
        return Some(CalendarDates::Timed(
            cutoff,
            cutoff + time::Duration::minutes(1),
        ));
    }
    let deadline = item.configured_deadline.as_deref()?;
    let date = parse_date(deadline).ok()?;
    Some(CalendarDates::AllDay(date, date.next_day()?))
}

fn append_calendar_details(details: &mut String, item: &CfpItem) {
    if !item.public_note.is_empty() {
        details.push_str("\nNote: ");
        details.push_str(&item.public_note);
    }
    if let Some(cutoff) = item.deadline_cutoff {
        details.push_str("\nCutoff: ");
        details.push_str(&cutoff_label(cutoff));
    }
}

fn google_calendar_url(item: &CfpItem) -> Option<String> {
    let dates_param = match calendar_dates(item)? {
        CalendarDates::AllDay(start, end) => {
            format!("{}/{}", calendar_day(start), calendar_day(end))
        }
        CalendarDates::Timed(start, end) => {
            format!("{}/{}", calendar_instant(start), calendar_instant(end))
        }
    };
    let title = format!("[CFP] {} ({}) Submission", item.acronym, item.venue_type);
    let mut details = format!(
        "Track: {}\nDeadline Status: {}\nOfficial CFP Page: {}",
        item.track, item.deadline_status, item.url
    );
    append_calendar_details(&mut details, item);

    let mut url = String::from("https://calendar.google.com/calendar/render?action=TEMPLATE");
    url.push_str("&text=");
    url.push_str(&percent_encode(&title));
    url.push_str("&dates=");
    url.push_str(&dates_param);
    url.push_str("&details=");
    url.push_str(&percent_encode(&details));
    if !item.location.is_empty() && item.location != "TBD / official page" {
        url.push_str("&location=");
        url.push_str(&percent_encode(&item.location));
    }
    Some(url)
}

fn venue_label(item: &CfpItem) -> String {
    match item.edition {
        Some(year) => format!("{} ({} {year})", item.title, item.acronym),
        None => format!("{} ({})", item.title, item.acronym),
    }
}

fn ics_escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\r', "")
        .replace('\n', "\\n")
        .replace(';', "\\;")
        .replace(',', "\\,")
}

fn push_ics_line(output: &mut String, line: &str) {
    let mut rest = line;
    let mut width = 75;
    while rest.len() > width {
        let split = floor_char_boundary(rest, width);
        output.push_str(&rest[..split]);
        output.push_str("\r\n ");
        rest = &rest[split..];
        width = 74;
    }
    output.push_str(rest);
    output.push_str("\r\n");
}

/// Keep the publisher domain stable when a submission date is extended.
pub fn render_calendar(issue: &CfpIssue, product: &str, domain: &str) -> String {
    let mut out = String::new();
    out.push_str("BEGIN:VCALENDAR\r\n");
    out.push_str("VERSION:2.0\r\n");
    push_ics_line(
        &mut out,
        &format!("PRODID:-//{}//Call for Papers//EN", ics_escape(product)),
    );
    out.push_str("CALSCALE:GREGORIAN\r\n");
    out.push_str("METHOD:PUBLISH\r\n");
    out.push_str("X-WR-CALNAME:Call for Papers Deadlines\r\n");
    out.push_str("X-WR-TIMEZONE:Asia/Seoul\r\n");

    let now_stamp = calendar_instant(
        OffsetDateTime::parse(&issue.generated_at, &Rfc3339)
            .expect("validated generation timestamp"),
    );

    for item in &issue.items {
        if !item.is_confirmed_open() {
            continue;
        }
        if let Some(dates) = calendar_dates(item) {
            let uid = format!(
                "{}@{}",
                percent_encode(&format!(
                    "{}:{:?}:{}:{}",
                    item.acronym,
                    item.edition,
                    item.venue_type,
                    if is_journal(item) {
                        item.title.as_str()
                    } else {
                        ""
                    }
                )),
                percent_encode(domain)
            );

            out.push_str("BEGIN:VEVENT\r\n");
            push_ics_line(&mut out, &format!("UID:{uid}"));
            out.push_str(&format!("DTSTAMP:{now_stamp}\r\n"));
            match dates {
                CalendarDates::AllDay(start, end) => {
                    out.push_str(&format!("DTSTART;VALUE=DATE:{}\r\n", calendar_day(start)));
                    out.push_str(&format!("DTEND;VALUE=DATE:{}\r\n", calendar_day(end)));
                }
                CalendarDates::Timed(start, end) => {
                    out.push_str(&format!("DTSTART:{}\r\n", calendar_instant(start)));
                    out.push_str(&format!("DTEND:{}\r\n", calendar_instant(end)));
                }
            }
            push_ics_line(
                &mut out,
                &format!(
                    "SUMMARY:{}",
                    ics_escape(&format!("[CFP] {} Submission Deadline", venue_label(item)))
                ),
            );
            let mut details = format!(
                "Field: {}\nStatus: {}\nOfficial CFP: {}",
                item.track, item.deadline_status, item.url
            );
            append_calendar_details(&mut details, item);
            push_ics_line(&mut out, &format!("DESCRIPTION:{}", ics_escape(&details)));
            push_ics_line(&mut out, &format!("URL:{}", item.url));
            if !item.location.is_empty() && item.location != "TBD / official page" {
                push_ics_line(
                    &mut out,
                    &format!("LOCATION:{}", ics_escape(&item.location)),
                );
            }
            out.push_str("END:VEVENT\r\n");
        }
    }

    out.push_str("END:VCALENDAR\r\n");
    out
}

fn render_deadline_radar(output: &mut String, issue: &CfpIssue) {
    output.push_str("## Nearest submission deadlines\n\n");
    output.push_str("Configured or automatically detected open deadlines, sorted from the current issue date. Items without an official date signal stay in the grouped watchlists below.\n\n");
    let upcoming = sorted_item_refs(issue.items.iter().filter(|item| item.is_confirmed_open()));
    if upcoming.is_empty() {
        output.push_str("No open configured or detected submission deadlines are available yet; check the grouped watchlists below for official CFP pages being monitored.\n\n");
        return;
    }
    output.push_str("<div class=\"cfp-table-scroll cfp-radar-table\" role=\"region\" aria-label=\"Nearest CFP deadlines\" tabindex=\"0\">\n\n");
    output.push_str("| Deadline | Venue | Kind | Field | Link |\n");
    output.push_str("| --- | --- | --- | --- | --- |\n");
    for item in &upcoming {
        let venue = venue_cell(item);
        let link_col = match google_calendar_url(item) {
            Some(gcal) => format!(
                "[<span class=\"ui-icon\" data-icon=\"external-link\"></span> CFP]({}) · [<span class=\"ui-icon\" data-icon=\"calendar-plus\"></span> + GCal]({})",
                item.url, gcal
            ),
            None => format!(
                "[<span class=\"ui-icon\" data-icon=\"external-link\"></span> CFP]({})",
                item.url
            ),
        };
        output.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            deadline_cell(item),
            venue,
            markdown_escape(&item.venue_type),
            markdown_escape(&item.track),
            link_col + &template_link(item)
        ));
    }
    output.push_str(
        "\n<p data-cfp-empty hidden>No confirmed open submission deadlines.</p>\n</div>\n\n",
    );
}

fn render_type_preview(output: &mut String, title: &str, items: Vec<&CfpItem>) {
    output.push_str(&format!("### {title}\n\n"));
    let mut ranked: Vec<&CfpItem> = items.into_iter().filter(|item| !item.is_closed()).collect();
    ranked.sort_by(|a, b| {
        b.deadline_verified
            .cmp(&a.deadline_verified)
            .then_with(|| deadline_sort_value(a).cmp(&deadline_sort_value(b)))
            .then_with(|| a.acronym.cmp(&b.acronym))
    });
    output.push_str("<div class=\"cfp-preview\">\n\n");
    render_watchlist_table(output, &ranked);
    output.push_str("</div>\n\n");
}

/// Append the deadline, watchlist and evidence sections after a publisher's own introduction.
///
/// Pass the complete snapshot: warnings cover every source, the lists only `published` calls.
pub fn append_markdown(output: &mut String, snapshot: &CfpIssue) {
    let issue = &published(snapshot);
    let cached = issue
        .items
        .iter()
        .filter(|item| item.is_confirmed_open() && item.fetch_status != "fetched")
        .count();
    output.push_str(&format!("<p><strong>Last refreshed:</strong> <time data-cfp-generated-at=\"{}\">{}</time> · <strong><span data-cfp-open-count>{}</span> confirmed open</strong> (<span data-cfp-fresh-count>{}</span> checked this run, <span data-cfp-cached-count>{cached}</span> cached) · {}/{} sources fetched. Expand a venue for full details and links.</p>\n\n", issue.generated_at, issue.generated_at, issue.active_count, issue.active_count - cached, issue.fetched_count, issue.source_count));
    output.push_str("<p data-cfp-stale-warning role=\"status\" hidden>This snapshot is more than 36 hours old. Dates may have changed; verify the official CFP.</p>\n\n");
    for warning in collection_warnings(snapshot) {
        output.push_str(&format!(
            "<p class=\"cfp-warning\" role=\"status\">{}</p>\n\n",
            markdown_escape(&warning)
        ));
    }
    output.push_str("<details class=\"cfp-collection-details\">\n<summary>Collection status and source policy</summary>\n\n");
    let wireless_count = issue
        .items
        .iter()
        .filter(|item| is_wireless_or_communications(item))
        .count();
    output.push_str("## Snapshot\n\n");
    output.push_str(&format!("- Generated: `{}`\n", issue.generated_at));
    output.push_str(&format!("- Sources watched: **{}**\n", issue.source_count));
    let listed = acronyms(issue.items.iter());
    let waiting: Vec<&str> = acronyms(snapshot.items.iter())
        .difference(&listed)
        .copied()
        .collect();
    if !waiting.is_empty() {
        output.push_str(&format!(
            "- Still checked daily, but not listed because the last deadline passed more than {EXPIRED_AFTER_DAYS} days ago: {}\n",
            markdown_escape(&waiting.join(", "))
        ));
    }
    output.push_str(&format!(
        "- Confirmed open submission deadlines at collection time: **{}**\n",
        issue.active_count
    ));
    output.push_str(&format!("- Conferences: **{}**\n", issue.conference_count));
    output.push_str(&format!("- Workshops: **{}**\n", issue.workshop_count));
    output.push_str(&format!(
        "- Journal special-issue entries: **{}**\n",
        issue.journal_count
    ));
    output.push_str(&format!(
        "- Wireless / communications-heavy entries: **{}**\n",
        wireless_count
    ));
    output.push_str(&format!(
        "- Sources fetched this run: **{}**\n",
        issue.fetched_count
    ));
    output.push_str(&format!(
        "- Entries with configured or detected deadlines: **{}**\n\n",
        issue.with_configured_deadline_count
    ));

    output.push_str("## Source quality filters\n\n");
    output.push_str("- Sources are limited to official society, publisher, or venue domains; low-signal CFP aggregators are rejected during validation.\n");
    output.push_str("- Fetched journal-special rows must expose special-issue, feature-topic, or manuscript-deadline evidence on the official page.\n");
    output.push_str("- Next editions are adopted only after their official page and a submission date are confirmed. A failed candidate URL never replaces the last known edition.\n");
    output.push_str("- Configured dates without official evidence are marked unverified and excluded from the deadline radar and calendar. Fetch failures retain last-confirmed dates with a cached warning.\n\n");

    output.push_str("</details>\n\n");
    render_deadline_radar(output, issue);

    output.push_str("## Three-by-three quick view\n\n");
    output.push_str(
        "Three compact rows per venue type, keeping only the fields needed for quick scanning.\n\n",
    );
    render_type_preview(
        output,
        "Conferences",
        issue
            .items
            .iter()
            .filter(|item| is_conference(item))
            .collect(),
    );
    render_type_preview(
        output,
        "Workshops",
        issue
            .items
            .iter()
            .filter(|item| is_workshop(item))
            .collect(),
    );
    render_type_preview(
        output,
        "Journal special issues",
        issue.items.iter().filter(|item| is_journal(item)).collect(),
    );

    output.push_str("## Full grouped watchlists\n\n");
    output.push_str("### Conferences\n\n");
    let conferences = sorted_item_refs(
        issue
            .items
            .iter()
            .filter(|item| is_conference(item) && !item.is_closed()),
    );
    render_watchlist_table(output, &conferences);

    output.push_str("### Workshops\n\n");
    let workshops = sorted_item_refs(
        issue
            .items
            .iter()
            .filter(|item| is_workshop(item) && !item.is_closed()),
    );
    render_watchlist_table(output, &workshops);

    output.push_str("### Journal special issues\n\n");
    let journals = sorted_item_refs(
        issue
            .items
            .iter()
            .filter(|item| is_journal(item) && !item.is_closed()),
    );
    render_watchlist_table(output, &journals);

    output.push_str(
        "<details class=\"cfp-collection-details\">\n<summary>Ranking policy</summary>\n\n",
    );
    output.push_str("- **Verified-rank only:** table rank cells stay `—` unless a concrete source/year is recorded, such as CORE A*/A/B/C, CCF A/B/C, SCImago/JCR Q1/Q2, or an official society flagship statement.\n");
    output.push_str("- **No proxy levels:** conferences and workshops do not use journal Impact Factors or journal-style Q1/Q2 quartiles. Heuristic labels such as top-tier, flagship, or specialized are not shown as verified rank.\n");
    output.push_str("- **Annual refresh:** verified rank and journal metrics must be refreshed when new JCR/SJR/CORE/CCF releases are available.\n\n");

    output.push_str("</details>\n\n## Detailed source evidence\n\n");
    output.push_str(&format!("<details class=\"cfp-collection-details\">\n<summary>Inspect all {} source evidence records</summary>\n\n", issue.items.len()));
    output.push_str("Audit trail for the official-page snippets used by the crawler. Use this section for verification; the deadline radar and quick view above are the readable operating view.\n\n");
    for item in &issue.items {
        output.push_str(&format!("### {}\n\n", markdown_escape(&venue_label(item))));
        output.push_str(&format!("- Type: {}\n", item.venue_type));
        output.push_str(&format!("- Field: {}\n", item.track));
        output.push_str(&format!(
            "- Event / issue dates: {}\n",
            item.conference_dates
        ));
        output.push_str(&format!("- Location: {}\n", item.location));
        if has_verified_rank_or_metric(item) {
            output.push_str(&format!("- Verified rank: {}\n", verified_rank_label(item)));
            output.push_str(&format!(
                "- Rank source: {}\n",
                verified_rank_source_label(item)
            ));
            output.push_str(&format!("- Metric: {}\n", compact_metric_label(item)));
        }
        output.push_str(&format!("- Source: [{}]({})\n", item.url, item.url));
        output.push_str(&format!("- Fetch status: `{}`\n", item.fetch_status));
        if !item.evidence_url.is_empty() {
            output.push_str(&format!(
                "- Evidence source: [{}]({})\n",
                item.evidence_url, item.evidence_url
            ));
        }
        if let Some(deadline) = &item.configured_deadline {
            output.push_str(&format!(
                "- Configured deadline: `{deadline}` ({})\n",
                item.deadline_status
            ));
        }
        if let Some(cutoff) = item.deadline_cutoff {
            output.push_str(&format!("- Official cutoff: {}\n", cutoff_label(cutoff)));
        }
        output.push_str(&format!(
            "- Date verified: **{}**\n",
            item.deadline_verified
        ));
        if let Some(verified) = &item.last_verified_at {
            output.push_str(&format!("- Last verified: `{verified}`\n"));
        }
        if !item.public_note.is_empty() {
            output.push_str(&format!("- Note: {}\n", markdown_escape(&item.public_note)));
        }
        if item.deadline_signals.is_empty() {
            output.push_str(
                "- Page signal: no compact deadline snippet was detected in this run.\n\n",
            );
        } else {
            output.push_str("- Page signals:\n");
            for signal in &item.deadline_signals {
                output.push_str(&format!("  - {}\n", markdown_escape(signal)));
            }
            output.push('\n');
        }
    }

    output.push_str("</details>\n\n## Track coverage\n\n");
    for (track, count) in &issue.tracks {
        output.push_str(&format!("- **{}**: {} source(s)\n", track, count));
    }
}

/// What has come to its end while the other pages were read.
fn settle(item: &mut CfpItem, issue_date: &str, now: OffsetDateTime) {
    if let Some(cutoff) = item.deadline_cutoff {
        (item.days_until_deadline, item.deadline_status) = cutoff_status(issue_date, cutoff, now);
    }
    item.deadline_verified &= verification_is_recent(item.last_verified_at.as_deref(), now);
    if !has_template_use(item) {
        item.template = None;
    }
}

fn sort_items(items: &mut [CfpItem]) {
    items.sort_by(|a, b| {
        let a_days = a.days_until_deadline.unwrap_or(i64::MAX);
        let b_days = b.days_until_deadline.unwrap_or(i64::MAX);
        a_days
            .cmp(&b_days)
            .then_with(|| a.track.cmp(&b.track))
            .then_with(|| a.acronym.cmp(&b.acronym))
    });
}

/// Collect and validate a new issue. Nothing is written if collection fails.
pub async fn collect(
    config_path: &Path,
    snapshot_path: &Path,
    date: Option<&str>,
    user_agent: &str,
) -> RadarResult<CfpIssue> {
    let issue_date = date.map(str::to_string).unwrap_or_else(today_kst);
    parse_date(&issue_date)?;
    let config = parse_config(&fs::read(config_path).await?)?;
    let previous: Option<CfpIssue> = match fs::read(snapshot_path).await {
        Ok(json) => Some(serde_json::from_slice(&json)?),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    let [client, plain_client] = [true, false].map(|redirects| -> RadarResult<_> {
        Ok(CfpHttpClient {
            primary: cfp_http_client(false, user_agent, redirects)?,
            system: cfp_http_client(true, user_agent, redirects)?,
        })
    });
    let (client, plain_client) = (client?, plain_client?);
    let source_count = config.conferences.len();
    let mut pending = tokio::task::JoinSet::new();
    let mut sources = config.conferences.into_iter();
    let mut items = Vec::new();
    let mut searches = Vec::new();
    let mut tracks = BTreeMap::new();
    let mut fetched_count = 0;
    let ai_targets = cfp_ai_target_tokens();
    let mut ai_requests_remaining = cfp_ai_max_requests();
    let ai_client = if ai_requests_remaining > 0 && cfp_ai_fallback_enabled() {
        Some(
            reqwest::Client::builder()
                .use_rustls_tls()
                .timeout(Duration::from_secs(18))
                .user_agent(user_agent)
                .redirect(reqwest::redirect::Policy::none())
                .build()?,
        )
    } else {
        None
    };
    loop {
        while pending.len() < 8 {
            let Some(source) = sources.next() else { break };
            let previous = previous
                .as_ref()
                .and_then(|issue| {
                    issue
                        .items
                        .iter()
                        .find(|item| item.acronym == source.acronym)
                })
                .cloned();
            let client = client.clone();
            let date = issue_date.clone();
            pending.spawn(async move {
                let mut remaining = SOURCE_LIMIT;
                let (source, page) =
                    resolve_source_page(&client, source, &date, previous.as_ref(), &mut remaining)
                        .await;
                (source, page, remaining)
            });
        }
        let Some(result) = pending.join_next().await else {
            break;
        };
        let (mut source, mut page, mut remaining) = result?;
        *tracks.entry(source.track.clone()).or_insert(0) += 1;
        let mut previous_items: Vec<&CfpItem> = previous
            .as_ref()
            .map(|issue| {
                issue
                    .items
                    .iter()
                    .filter(|item| item.acronym == source.acronym)
                    .collect()
            })
            .unwrap_or_default();
        if source.venue_type.to_ascii_lowercase().contains("journal") {
            let calls = journal_calls_from_html(&source, &page.html);
            if !calls.is_empty() {
                fetched_count += 1;
                for call in calls {
                    let deadline = call.deadline.clone();
                    // Only the generated hub excerpt is evidence, never a configured note.
                    let signals = vec![call.public_note.clone()];
                    items.push(item_from_source(
                        call,
                        page.status.clone(),
                        signals,
                        &issue_date,
                        None,
                        deadline,
                    ));
                }
                continue;
            }
            // Only an evidenced, previously checked topic can outlive a failed journal fetch.
            // An unverified date from an old hub configuration must not survive a correction.
            previous_items.retain(|item| {
                item.last_verified_at.is_some() && has_dated_submission_evidence(item)
            });
            if page.status != "fetched" && !previous_items.is_empty() {
                for old in previous_items {
                    let mut item = old.clone();
                    // Keep the per-call evidence, not a previous manually entered annotation.
                    if !item.deadline_signals.contains(&item.public_note) {
                        item.public_note.clone_from(&source.public_note);
                    }
                    item.fetch_status = page.status.clone();
                    item.days_until_deadline = item
                        .configured_deadline
                        .as_deref()
                        .and_then(|date| days_until(&issue_date, date));
                    item.deadline_status = deadline_status(item.days_until_deadline);
                    item.deadline_verified = item.deadline_verified
                        && verification_is_recent(item.last_verified_at.as_deref(), now_utc());
                    items.push(item);
                }
                continue;
            }
        }
        let mut evidence = source_evidence(&source, &page.html, &issue_date);
        let mut detected = None;
        if ai_requests_remaining > 0
            && page.status != OVERSIZED
            && let Some(ai_client) = &ai_client
            && should_use_ai_deadline_fallback(&source, &page.status, &ai_targets)
            && !evidence.withdrawn
            && !evidence
                .signals
                .iter()
                .any(|signal| has_pending_submission(signal))
            && inferred_deadline_from_signals(&evidence.signals, &issue_date).is_none()
        {
            ai_requests_remaining -= 1;
            let finding = ai_deadline_signal(
                ai_client,
                &source,
                &issue_date,
                &page.status,
                &mut remaining,
            )
            .await;
            if finding.is_err() {
                page = page.oversized();
                evidence = Vec::new().into();
            }
            if let Ok(Some(ai)) = finding
                && edition_in_url(&ai.source_url).is_none_or(|edition| {
                    source
                        .edition
                        .is_none_or(|configured| edition >= configured)
                })
            {
                source.edition = edition_in_url(&ai.source_url).or(source.edition);
                source.url = ai.source_url;
                detected = ai.deadline;
                evidence.signals.push(ai.signal);
            }
        }
        if page.status == "fetched" {
            fetched_count += 1;
        }
        let old = previous_items
            .into_iter()
            .find(|item| same_cfp_call(&source, item));
        let mut item = item_from_source(
            source.clone(),
            page.status.clone(),
            evidence,
            &issue_date,
            old,
            detected,
        );
        if has_template_use(&item) && was_read(&page.status) {
            page.html = String::new();
            searches.push((items.len(), source, page, remaining));
        } else {
            item.template = kept_template(&item, old);
        }
        items.push(item);
    }
    // Templates come last: they only get what the search for deadlines has left.
    let mut searches = searches.into_iter();
    let mut pending = tokio::task::JoinSet::new();
    loop {
        while pending.len() < 8 {
            let Some((index, source, mut page, mut remaining)) = searches.next() else {
                break;
            };
            let client = plain_client.clone();
            pending.spawn(async move {
                let found = find_template(&client, &source, &mut page, &mut remaining).await;
                (index, found)
            });
        }
        let Some(result) = pending.join_next().await else {
            break;
        };
        let (index, found) = result?;
        let item: &mut CfpItem = &mut items[index];
        item.template = found.filter(|template| valid_template(item, template));
    }
    if fetched_count == 0 {
        return Err("No official CFP pages could be fetched; keeping the previous radar".into());
    }
    let completed_at = now_utc();
    for item in &mut items {
        settle(item, &issue_date, completed_at);
    }
    sort_items(&mut items);
    let issue = CfpIssue {
        generated_at: timestamp(completed_at),
        issue_date,
        source_count,
        active_count: items.iter().filter(|item| item.is_confirmed_open()).count(),
        conference_count: items.iter().filter(|item| is_conference(item)).count(),
        workshop_count: items.iter().filter(|item| is_workshop(item)).count(),
        journal_count: items.iter().filter(|item| is_journal(item)).count(),
        with_configured_deadline_count: items
            .iter()
            .filter(|item| item.configured_deadline.is_some())
            .count(),
        fetched_count,
        tracks,
        items,
    };
    validate_issue(&issue)?;
    validate_fetch_coverage(&issue, previous.as_ref())?;
    for warning in collection_warnings(&issue) {
        if env_truthy("GITHUB_ACTIONS") {
            eprintln!("::warning::{warning}");
        } else {
            eprintln!("CFP warning: {warning}");
        }
    }
    Ok(issue)
}

fn validate_fetch_coverage(issue: &CfpIssue, previous: Option<&CfpIssue>) -> RadarResult<()> {
    let sources = issue.source_count as u128;
    let fetched = issue.fetched_count as u128;
    if sources == 0 || fetched * 5 < sources * 3 || fetched > sources {
        return Err(
            "CFP fetch coverage is below 60% or invalid; preserving the previous snapshot".into(),
        );
    }
    if let Some(previous) = previous
        && previous.source_count > 0
    {
        let previous_sources = previous.source_count as u128;
        let lost =
            (previous.fetched_count as u128 * sources).saturating_sub(fetched * previous_sources);
        // Exact 20-point comparison; division avoids both floating-point error and overflow.
        if lost > sources * previous_sources / 5 {
            return Err("CFP fetch coverage dropped by more than 20 percentage points; preserving the previous snapshot".into());
        }
    }
    Ok(())
}

/// Calls stay published for this long after their deadline.
const EXPIRED_AFTER_DAYS: i64 = 90;
/// An annual venue has normally announced its next deadline by now.
const OVERDUE_EDITION_DAYS: i64 = 300;

/// The entries to publish: every call except those more than 90 days past their deadline.
///
/// Keep the complete snapshot for the next `collect`, which reads the last known edition of
/// each venue from it. Source, fetch and track counts still describe the whole watchlist.
pub fn published(issue: &CfpIssue) -> CfpIssue {
    let items: Vec<CfpItem> = issue
        .items
        .iter()
        .filter(|item| {
            item.days_until_deadline
                .is_none_or(|days| days >= -EXPIRED_AFTER_DAYS)
        })
        .cloned()
        .collect();
    let count = |matches: fn(&CfpItem) -> bool| items.iter().filter(|item| matches(item)).count();
    CfpIssue {
        generated_at: issue.generated_at.clone(),
        issue_date: issue.issue_date.clone(),
        source_count: issue.source_count,
        active_count: count(CfpItem::is_confirmed_open),
        conference_count: count(is_conference),
        workshop_count: count(is_workshop),
        journal_count: count(is_journal),
        with_configured_deadline_count: count(|item| item.configured_deadline.is_some()),
        fetched_count: issue.fetched_count,
        tracks: issue.tracks.clone(),
        items,
    }
}

fn acronyms<'a>(items: impl Iterator<Item = &'a CfpItem>) -> std::collections::BTreeSet<&'a str> {
    items.map(|item| item.acronym.as_str()).collect()
}

fn collection_warnings(issue: &CfpIssue) -> Vec<String> {
    let failed: std::collections::BTreeSet<&str> = issue
        .items
        .iter()
        .filter(|item| item.fetch_status != "fetched")
        .map(|item| item.acronym.as_str())
        .collect();
    let stale = issue
        .items
        .iter()
        .filter(|item| item.last_verified_at.is_some() && !item.deadline_verified)
        .count();
    let mut warnings = Vec::new();
    if !failed.is_empty() {
        warnings.push(format!(
            "{} {} not freshly checked: {}",
            failed.len(),
            if failed.len() == 1 {
                "source was"
            } else {
                "sources were"
            },
            failed.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    if stale > 0 {
        let label = if stale == 1 {
            "date needs"
        } else {
            "dates need"
        };
        warnings.push(format!("{stale} previously confirmed {label} rechecking; excluded from open counts and calendars"));
    }
    let overdue = acronyms(issue.items.iter().filter(|item| {
        !is_journal(item)
            && item
                .days_until_deadline
                .is_some_and(|days| days < -OVERDUE_EDITION_DAYS)
    }));
    if !overdue.is_empty() {
        warnings.push(format!(
            "No newer call found more than {OVERDUE_EDITION_DAYS} days after the last deadline; check the source list: {}",
            overdue.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    warnings
}

pub fn validate_issue(issue: &CfpIssue) -> RadarResult<()> {
    parse_date(&issue.issue_date)?;
    let generated = OffsetDateTime::parse(&issue.generated_at, &Rfc3339)?;
    let age = now_utc() - generated;
    if age > time::Duration::hours(36) || age < time::Duration::minutes(-5) {
        return Err("CFP latest.json generation timestamp is stale or in the future".into());
    }
    if issue.source_count == 0 || issue.tracks.is_empty() || issue.items.is_empty() {
        return Err("CFP source coverage is too low".into());
    }
    validate_source_quality(&issue.items)?;
    validate_fetch_coverage(issue, None)?;
    let active = issue
        .items
        .iter()
        .filter(|item| item.is_confirmed_open())
        .count();
    if issue.active_count != active
        || issue.conference_count
            != issue
                .items
                .iter()
                .filter(|item| is_conference(item))
                .count()
        || issue.workshop_count != issue.items.iter().filter(|item| is_workshop(item)).count()
        || issue.journal_count != issue.items.iter().filter(|item| is_journal(item)).count()
        || issue.with_configured_deadline_count
            != issue
                .items
                .iter()
                .filter(|item| item.configured_deadline.is_some())
                .count()
        || issue.source_count
            != issue
                .items
                .iter()
                .map(|item| &item.acronym)
                .collect::<std::collections::BTreeSet<_>>()
                .len()
        || issue.tracks.values().sum::<usize>() != issue.source_count
    {
        return Err("CFP snapshot counts do not match its entries".into());
    }
    let mut urls = std::collections::BTreeSet::new();
    for item in &issue.items {
        if !urls.insert((&item.url, &item.title)) {
            return Err(format!("Duplicate CFP entry: {}", item.url).into());
        }
        let (expected_days, expected_status) = if let Some(cutoff) = item.deadline_cutoff {
            if checked_stored_cutoff(item).is_none() {
                return Err(
                    format!("CFP cutoff lacks official clock evidence: {}", item.acronym).into(),
                );
            }
            cutoff_status(&issue.issue_date, cutoff, generated)
        } else {
            let days = item
                .configured_deadline
                .as_deref()
                .map(|deadline| {
                    days_until(&issue.issue_date, deadline)
                        .ok_or_else(|| format!("Invalid CFP deadline: {deadline}"))
                })
                .transpose()?;
            (days, deadline_status(days))
        };
        if item.days_until_deadline != expected_days || item.deadline_status != expected_status {
            return Err(format!(
                "CFP deadline status does not match its date: {}",
                item.acronym
            )
            .into());
        }
        if (item.last_verified_at.is_some() && !has_dated_submission_evidence(item))
            || (item.deadline_verified
                && !verification_is_recent(item.last_verified_at.as_deref(), generated))
        {
            return Err(format!("Verified CFP lacks dated evidence: {}", item.acronym).into());
        }
        if let Some(verified) = &item.last_verified_at {
            OffsetDateTime::parse(verified, &Rfc3339)?;
        }
        if !item.evidence_url.is_empty() && !trusted_cfp_url(&item.evidence_url) {
            return Err(format!("Untrusted CFP evidence URL: {}", item.acronym).into());
        }
        if item
            .template
            .as_ref()
            .is_some_and(|template| !valid_template(item, template))
        {
            return Err(format!("Untrusted CFP template URL: {}", item.acronym).into());
        }
        if is_journal(item)
            && item.deadline_verified
            && !journal_special_issue_signal_evidence(item)
        {
            return Err(
                format!("Journal CFP lacks special-issue evidence: {}", item.acronym).into(),
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_day_is_singular_in_the_report_and_calendar() {
        let issue = test_issue("2026-10-29");
        assert!(render_report(&issue).contains("2026-10-30 (due in 1 day)"));
        assert!(
            render_ics(&issue)
                .replace("\r\n ", "")
                .contains("Status: due in 1 day\\n")
        );
        assert_eq!(deadline_status(Some(2)), "due in 2 days");
    }

    #[test]
    fn legacy_singular_status_is_only_valid_for_a_one_day_deadline() {
        let mut value = serde_json::to_value(test_issue("2026-10-29")).unwrap();
        value["items"][0]["deadlineStatus"] = json!("due in 1 days");
        let mut issue: CfpIssue = serde_json::from_value(value).unwrap();
        validate_issue(&issue).unwrap();
        assert!(render_report(&issue).contains("due in 1 day)"));
        issue.issue_date = "2026-10-28".into();
        issue.items[0].days_until_deadline = Some(2);
        assert!(validate_issue(&issue).is_err());
    }

    #[test]
    fn dated_schedules_keep_the_paper_date_and_ignore_author_notifications() {
        let schedule = "Important Dates 06 Jun 2026 Paper Submission Deadline : Final Deadline 10 Jul 2026 Acceptance Notification 04 Sep 2026 Camera-ready Due : Deadline Extended 07 Sep 2026 Conference Begins";
        assert_eq!(
            submission_date(schedule, "2026-12-17").as_deref(),
            Some("2026-06-06")
        );
        let mut wrong = quality_test_item("Test", "https://www.ieee.org/");
        wrong.deadline_signals = vec![schedule.to_owned()];
        wrong.configured_deadline = Some("2026-07-10".into());
        assert!(!has_dated_submission_evidence(&wrong));
        let list = "<ul><li>Submission Date : June 28, 2026 (23:59 New York time - firm)</li><!--<li>Submission Date : June 1, 2026</li>--><li>Notifications Date: July 30, 2026</li><li>Camera ready Date: September 1, 2026</li></ul>";
        let html = format!("<title>Call for Papers | Example 2026</title>{list}");
        assert_eq!(
            submission_date(&html, "2026-12-17").as_deref(),
            Some("2026-06-28")
        );
        assert_eq!(submission_date(list, "2026-12-17"), None);
        assert_eq!(
            submission_date(
                &html.replace("Submission Date", "Final submission date"),
                "2026-12-17"
            ),
            None
        );
        assert_eq!(
            submission_date(
                &html.replace("Submission Date", "Proposal submission date"),
                "2026-12-17"
            ),
            None
        );
        let workshop = "<div class='paragraph--type--cfp-date'>Extended Submission Deadline: <time>19 August 2026</time></div>";
        assert_eq!(
            submission_date(workshop, "2026-12-17").as_deref(),
            Some("2026-08-19")
        );
    }

    #[test]
    fn withdrawn_paper_date_never_revives_from_the_cache_or_next_row() {
        let html = "<table><tr><td><del>April 20, 2026</del></td><td>Paper Submission Deadline (11:59pm AoE)</td></tr><tr><td>July 20, 2026</td><td>Rebuttal</td></tr></table>";
        let evidence = deadline_evidence_from_html(html, "2026-04-10");
        assert!(evidence.withdrawn);
        assert!(evidence.signals.is_empty());
        let mut source =
            quality_test_source("Wireless", "https://www.sigmobile.org/test/2026/cfp.html");
        source.deadline = Some("2026-04-20".into());
        let previous = item_from_source(
            source.clone(),
            "fetched".into(),
            vec!["Paper submission deadline April 20, 2026".into()],
            "2026-04-10",
            None,
            None,
        );
        let item = item_from_source(
            source,
            "fetched".into(),
            evidence,
            "2026-04-10",
            Some(&previous),
            None,
        );
        assert!(!item.is_confirmed_open());
        assert!(item.configured_deadline.is_none());
    }

    #[test]
    fn merged_conference_uses_actual_submission_instant_not_update_grace_period() {
        let mut source = quality_test_source(
            "CPS",
            "https://hscc-iccps2027.taylortjohnson.com/call-for-papers/",
        );
        source.edition = Some(2027);
        let html = "<p>The initial paper-submission deadline is November 5, 2026, at 23:59:59 Anywhere on Earth (AoE, UTC-12). Upload the complete paper.</p><p>Papers already submitted by the paper deadline may be updated during a one-day grace period, through November 6, 2026, at 23:59:59 AoE.</p><ul><li>Paper submission: <strong>5 November 2026</strong></li></ul>";
        assert_eq!(
            submission_date(html, "2026-12-17").as_deref(),
            Some("2026-11-05")
        );
        let evidence = deadline_evidence_from_html(html, "2026-10-17");
        let item = item_from_source(source, "fetched".into(), evidence, "2026-10-17", None, None);
        assert_eq!(item.configured_deadline.as_deref(), Some("2026-11-05"));
        let cutoff = item.deadline_cutoff.unwrap();
        assert_eq!(timestamp(cutoff), "2026-11-05T23:59:59-12:00");
        assert_eq!(calendar_instant(cutoff), "20261106T115959Z");
        assert!(cutoff_label(cutoff).contains("20:59:59 KST"));
    }

    fn render_ics(issue: &CfpIssue) -> String {
        render_calendar(issue, "CFP Radar", "cfp-radar.local")
    }

    fn render_markdown(issue: &CfpIssue) -> String {
        let mut output = String::new();
        append_markdown(&mut output, issue);
        output
    }

    #[test]
    fn a_single_source_is_enough_but_duplicate_or_untrusted_sources_are_rejected() {
        let mut config = parse_config(include_bytes!("../config/sources.json")).unwrap();
        config.conferences.truncate(1);
        let encode =
            |sources: &[CfpSource]| serde_json::to_vec(&json!({"conferences": sources})).unwrap();
        let mut sources = config.conferences;
        assert_eq!(
            parse_config(&encode(&sources)).unwrap().conferences[0].acronym,
            sources[0].acronym
        );
        sources.push(sources[0].clone());
        assert!(
            parse_config(&encode(&sources))
                .unwrap_err()
                .to_string()
                .contains("Duplicate venue")
        );
        sources[1].acronym = "OTHER".into();
        sources[1].url = "https://ieee.org.example.org/".into();
        assert!(
            parse_config(&encode(&sources))
                .unwrap_err()
                .to_string()
                .contains("Untrusted")
        );
        assert!(parse_config(&encode(&[])).is_err());
    }

    fn quality_test_item(acronym: &str, url: &str) -> CfpItem {
        CfpItem {
            title: format!("{acronym} test venue"),
            acronym: acronym.to_string(),
            venue_type: "Conference".to_string(),
            track: "Wireless / Communications".to_string(),
            url: url.to_string(),
            conference_dates: "TBD / official page".to_string(),
            location: "TBD / official page".to_string(),
            verified_rank: String::new(),
            verified_rank_source: String::new(),
            verified_rank_year: String::new(),
            impact_factor: String::new(),
            impact_factor_year: String::new(),
            public_note: "Official source quality test item".to_string(),
            tags: vec!["wireless".to_string()],
            configured_deadline: None,
            deadline_cutoff: None,
            days_until_deadline: None,
            deadline_status: "watching official CFP page".to_string(),
            fetch_status: "not fetched".to_string(),
            deadline_signals: Vec::new(),
            structured_deadline_signals: false,
            edition: None,
            deadline_verified: false,
            last_verified_at: None,
            evidence_url: String::new(),
            template: None,
        }
    }

    fn quality_test_source(acronym: &str, url: &str) -> CfpSource {
        CfpSource {
            title: format!("{acronym} test venue"),
            acronym: acronym.to_string(),
            venue_type: "Conference".to_string(),
            track: "Wireless / Communications".to_string(),
            url: url.to_string(),
            conference_dates: "TBD / official page".to_string(),
            location: "TBD / official page".to_string(),
            quality_tier: String::new(),
            ranking_source: String::new(),
            ranking_year: String::new(),
            verified_rank: String::new(),
            verified_rank_source: String::new(),
            verified_rank_year: String::new(),
            impact_factor: String::new(),
            impact_factor_year: String::new(),
            public_note: "Official source quality test item".to_string(),
            tags: vec!["wireless".to_string()],
            deadline: None,
            edition: None,
            edition_url_template: None,
            event_metadata_edition: None,
        }
    }

    fn generated_at_utc() -> String {
        timestamp(now_utc())
    }

    fn deadline_signals_from_html(html: &str, issue_date: &str) -> Vec<String> {
        deadline_evidence_from_html(html, issue_date).signals
    }

    const CONEXT_2027_CFP: &str = "https://conferences2.sigcomm.org/co-next/2027/partials/cfp.html";
    const CONEXT_SCHEDULE: &str = include_str!("../tests/fixtures/cfp/conext2027-dates.html");

    #[test]
    fn conext_rounds_are_date_only_and_roll_over_after_the_kst_planning_day() {
        let mut source = quality_test_source("CoNEXT", CONEXT_2027_CFP);
        source.edition = Some(2027);
        let test_cases = [
            ("2026-12-04", "2026-12-04T14:59:59Z", "2026-12-04"),
            ("2026-12-05", "2026-12-04T15:00:00Z", "2027-06-04"),
            ("2027-06-04", "2027-06-04T14:59:59Z", "2027-06-04"),
            ("2027-06-05", "2027-06-04T15:00:00Z", "2027-06-04"),
        ];
        for (issue_date, now, expected) in test_cases {
            let evidence = deadline_evidence_from_html(CONEXT_SCHEDULE, issue_date);
            assert_eq!(evidence.signals.len(), 2);
            let selected = nearest_submission(
                &source,
                &evidence.signals,
                issue_date,
                OffsetDateTime::parse(now, &Rfc3339).unwrap(),
            );
            assert_eq!(
                selected,
                Some((parse_iso_date_token(expected).unwrap(), None))
            );
        }
        let issue_date = "2026-12-04";
        let item = item_from_source(
            source,
            "fetched".into(),
            deadline_evidence_from_html(CONEXT_SCHEDULE, issue_date),
            issue_date,
            None,
            None,
        );
        assert_eq!(item.deadline_status, "due today");
        assert!(item.deadline_cutoff.is_none());
        assert!(!deadline_cell(&item).contains("data-cfp-cutoff"));
        assert!(
            google_calendar_url(&item)
                .unwrap()
                .contains("&dates=20261204/20261205")
        );
        let mut issue = test_issue(issue_date);
        issue.items[0] = item;
        let calendar = render_ics(&issue);
        assert!(
            calendar
                .contains("\r\nUID:CoNEXT%3ASome%282027%29%3AConference%3A@cfp-radar.local\r\n")
        );
        assert!(
            calendar.contains("\r\nDTSTART;VALUE=DATE:20261204\r\nDTEND;VALUE=DATE:20261205\r\n")
        );
        assert!(!calendar.contains("Cutoff:"));
    }

    #[test]
    fn conext_accepts_a_future_inline_clock_without_lending_it_to_other_dates() {
        let mut source = quality_test_source("CoNEXT", CONEXT_2027_CFP);
        source.edition = Some(2027);
        let html = CONEXT_SCHEDULE.replace(
            "Paper Submission: December 4, 2026",
            "Paper Submission: December 4, 2026, 23:59 Anywhere on Earth (AoE)",
        );
        let issue_date = "2026-12-05";
        let signals = deadline_signals_from_html(&html, issue_date);
        let close = time::macros::datetime!(2026-12-05 11:59 UTC);
        let selected_before = nearest_submission(
            &source,
            &signals,
            issue_date,
            close - time::Duration::seconds(1),
        )
        .unwrap();
        assert_eq!(
            selected_before.0,
            parse_iso_date_token("2026-12-04").unwrap()
        );
        assert_eq!(selected_before.1.unwrap(), close);
        assert_eq!(
            nearest_submission(&source, &signals, issue_date, close),
            Some((parse_iso_date_token("2027-06-04").unwrap(), None))
        );

        let updated = html.replace(
            "December 4, 2026, 23:59 Anywhere on Earth (AoE)",
            "December 4, 2026, 23:59 Anywhere on Earth (AoE); extended deadline: December 18, 2026",
        );
        let extended = item_from_source(
            source.clone(),
            "fetched".into(),
            deadline_evidence_from_html(&updated, issue_date),
            issue_date,
            None,
            None,
        );
        assert_eq!(extended.configured_deadline.as_deref(), Some("2026-12-18"));
        assert!(extended.deadline_verified);
        assert!(extended.deadline_cutoff.is_none());

        let updated = updated.replace("December 18, 2026", "December 18, 2026 23:59 AoE");
        let signals = deadline_signals_from_html(&updated, issue_date);
        let close = time::macros::datetime!(2026-12-19 11:59 UTC);
        let (date, cutoff) = nearest_submission(
            &source,
            &signals,
            "2026-12-19",
            close - time::Duration::seconds(1),
        )
        .unwrap();
        assert_eq!(date, parse_iso_date_token("2026-12-18").unwrap());
        assert_eq!(cutoff.unwrap(), close);
        assert_eq!(
            nearest_submission(&source, &signals, "2026-12-19", close),
            Some((parse_iso_date_token("2027-06-04").unwrap(), None))
        );
    }

    #[test]
    fn an_abstract_extension_cannot_supply_the_paper_date_or_clock() {
        let mut source = quality_test_source("CoNEXT", CONEXT_2027_CFP);
        source.edition = Some(2027);
        for (paper_date, expected) in [
            ("December 18, 2026", "2026-12-18"),
            ("December 21, 2026", "2026-12-21"),
        ] {
            let html = format!(
                "<ul><li>Abstract submission deadline: December 4, 2026 23:59 AoE; \
                 extended deadline: December 18, 2026 17:00 AoE</li>\
                 <li>Paper Submission: {paper_date}</li></ul>"
            );
            let item = item_from_source(
                source.clone(),
                "fetched".into(),
                deadline_evidence_from_html(&html, "2026-12-01"),
                "2026-12-01",
                None,
                None,
            );
            assert!(item.deadline_verified);
            assert_eq!(item.configured_deadline.as_deref(), Some(expected));
            assert!(item.deadline_cutoff.is_none());
        }
    }

    #[test]
    fn legacy_conext_cutoff_is_not_restored_from_the_date_cache() {
        let mut source = quality_test_source("CoNEXT", CONEXT_2027_CFP);
        source.edition = Some(2027);
        let issue_date = "2026-12-04";
        let mut previous = item_from_source(
            source.clone(),
            "fetched".into(),
            deadline_evidence_from_html(CONEXT_SCHEDULE, issue_date),
            issue_date,
            None,
            None,
        );
        previous.deadline_cutoff = Some(time::macros::datetime!(2026-12-04 23:59 -12));
        previous.structured_deadline_signals = false; // Snapshot predates stored record boundaries.
        previous
            .deadline_signals
            .push("All deadline times are at 23:59 Anywhere on Earth (AoE).".into());
        let same_day = item_from_source(
            source.clone(),
            "fetch failed".into(),
            vec![],
            issue_date,
            Some(&previous),
            None,
        );
        assert_eq!(same_day.configured_deadline, previous.configured_deadline);
        assert!(same_day.deadline_cutoff.is_none());
        for (age, verified) in [(1, true), (8, false)] {
            previous.last_verified_at = Some(timestamp(now_utc() - time::Duration::days(age)));
            let cached = item_from_source(
                source.clone(),
                "fetch failed".into(),
                vec![],
                "2026-12-05",
                Some(&previous),
                None,
            );
            let expected = if verified { "2027-06-04" } else { "2026-12-04" };
            assert_eq!(cached.configured_deadline.as_deref(), Some(expected));
            assert_eq!(cached.deadline_verified, verified);
            assert_eq!(cached.last_verified_at, previous.last_verified_at);
            assert_eq!(cached.evidence_url, previous.evidence_url);
            assert_eq!(cached.is_confirmed_open(), verified);
            assert_eq!(cached.is_closed(), !verified);
            assert!(cached.deadline_cutoff.is_none());
        }
    }

    #[test]
    fn a_cached_later_round_keeps_only_its_own_verified_clock() {
        let mut source = quality_test_source("CoNEXT", CONEXT_2027_CFP);
        source.edition = Some(2027);
        let html = CONEXT_SCHEDULE.replace("June 4, 2027", "June 4, 2027 19:30 AoE");
        let mut previous = item_from_source(
            source,
            "fetched".into(),
            deadline_evidence_from_html(&html, "2026-12-02"),
            "2026-12-02",
            None,
            None,
        );
        let now = time::macros::datetime!(2026-12-05 00:00 UTC);
        previous.last_verified_at = Some("2026-12-02T13:38:32Z".into());
        let selected = cached_submission(&previous, "2026-12-05", now).unwrap();
        assert_eq!(selected.0, parse_iso_date_token("2027-06-04").unwrap());
        assert_eq!(
            selected.1,
            Some(time::macros::datetime!(2027-06-04 19:30 -12))
        );
        // An old flattened snippet cannot establish a new timestamp on a failed fetch.
        previous.structured_deadline_signals = false;
        assert_eq!(
            cached_submission(&previous, "2026-12-05", now),
            Some((parse_iso_date_token("2026-12-04").unwrap(), None))
        );
    }

    #[test]
    fn flattened_text_cannot_add_or_restore_a_cutoff() {
        let mut source = quality_test_source("CoNEXT", CONEXT_2027_CFP);
        source.edition = Some(2027);
        let issue_date = "2026-12-04";
        let timed = item_from_source(
            source.clone(),
            "fetched".into(),
            deadline_evidence_from_html(
                "<p>Paper Submission: December 4, 2026 23:59 AoE</p>",
                issue_date,
            ),
            issue_date,
            None,
            None,
        );
        assert!(timed.deadline_cutoff.is_some());
        let mut legacy = timed.clone();
        legacy.structured_deadline_signals = false;
        let cached_legacy = item_from_source(
            source.clone(),
            "fetch failed".into(),
            vec![],
            issue_date,
            Some(&legacy),
            None,
        );
        assert_eq!(cached_legacy.configured_deadline, timed.configured_deadline);
        assert!(cached_legacy.deadline_cutoff.is_none());
        let date_only = item_from_source(
            source.clone(),
            "fetched".into(),
            deadline_evidence_from_html(
                "<div>Paper Submission: December 4, 2026</div><div>23:59 AoE</div>",
                issue_date,
            ),
            issue_date,
            Some(&timed),
            None,
        );
        assert!(date_only.deadline_verified);
        assert_eq!(date_only.configured_deadline, timed.configured_deadline);
        assert!(date_only.deadline_cutoff.is_none());
        let cached = item_from_source(
            source,
            "fetch failed".into(),
            vec![],
            issue_date,
            Some(&date_only),
            None,
        );
        assert!(cached.deadline_verified);
        assert_eq!(cached.configured_deadline, date_only.configured_deadline);
        assert_eq!(cached.last_verified_at, date_only.last_verified_at);
        assert!(cached.deadline_cutoff.is_none());
    }

    #[test]
    fn dyspan_event_metadata_is_scoped_to_the_verified_2027_edition() {
        let mut source =
            quality_test_source("DySPAN", "https://dyspan2027.ieee-dyspan.org/call-papers");
        source.edition = Some(2027);
        source.event_metadata_edition = source.edition;
        source.conference_dates = "May 17–20, 2027".into();
        source.location = "Ottawa, Canada".into();
        let issue_date = "2026-12-02";
        let html = include_str!("../tests/fixtures/cfp/dyspan2027-dates.html");
        let item = item_from_source(
            source.clone(),
            "fetched".into(),
            deadline_evidence_from_html(html, issue_date),
            issue_date,
            None,
            None,
        );
        assert_eq!(item.configured_deadline.as_deref(), Some("2026-12-07"));
        assert!(item.deadline_verified);
        assert!(item.deadline_cutoff.is_none());
        assert_eq!(item.conference_dates, "May 17–20, 2027");
        assert_eq!(item.location, "Ottawa, Canada");
        let mut issue = test_issue(issue_date);
        issue.items[0] = item.clone();
        let calendar = render_ics(&issue);
        assert!(calendar.contains("\r\nDTSTART;VALUE=DATE:20261207\r\n"));
        assert!(calendar.contains("\r\nLOCATION:Ottawa\\, Canada\r\n"));

        let cached = item_from_source(
            source.clone(),
            "fetch failed".into(),
            vec![],
            issue_date,
            Some(&item),
            None,
        );
        assert!(cached.deadline_verified);
        assert_eq!(cached.configured_deadline, item.configured_deadline);
        assert_eq!(cached.last_verified_at, item.last_verified_at);
        assert_eq!(cached.conference_dates, item.conference_dates);
        assert_eq!(cached.location, item.location);
        issue.items[0] = cached;
        assert!(render_ics(&issue).contains("\r\nLOCATION:Ottawa\\, Canada\r\n"));

        let unconfirmed = item_from_source(
            source.clone(),
            "fetch failed".into(),
            vec![],
            issue_date,
            None,
            None,
        );
        assert_eq!(unconfirmed.location, "TBD / official page");

        let mut next = source;
        next.url = next_edition_url(&next, 2028).unwrap();
        assert_eq!(next.url, "https://dyspan2028.ieee-dyspan.org/call-papers");
        next.edition = Some(2028);
        let next = item_from_source(
            next,
            "fetched".into(),
            deadline_evidence_from_html("<p>Paper submission: December 4, 2027</p>", issue_date),
            issue_date,
            Some(&item),
            None,
        );
        assert_eq!(next.conference_dates, "TBD / official page");
        assert_eq!(next.location, "TBD / official page");
        assert_eq!(next.configured_deadline.as_deref(), Some("2027-12-04"));
    }

    #[test]
    fn reviewed_paper_cutoffs_keep_the_official_date_and_calendar_instant() {
        let issue_date = "2026-12-01";
        for (acronym, url, row, local_date, kst_date, utc_marker) in [
            (
                "INFOCOM",
                "https://infocom2027.ieee-infocom.org/call-papers",
                "Full Paper Due: Friday, 31 July 2026 (11:59 p.m. AOE)",
                "2026-07-31",
                "2026-08-01",
                "20260801T115900Z",
            ),
            (
                "MobiSys",
                "https://www.sigmobile.org/mobisys/2027/",
                "Paper Submission December 4, 2026 23:59 AoE",
                "2026-12-04",
                "2026-12-05",
                "20261205T115900Z",
            ),
            (
                "MobiSys",
                "https://www.sigmobile.org/mobisys/2027/",
                "Paper Submission Deadline: December 4, 2026 (11:59pm AoE)",
                "2026-12-04",
                "2026-12-05",
                "20261205T115900Z",
            ),
            (
                "ISIT",
                "https://2027.ieee-isit.org/call-papers",
                "Paper submission deadline: January 10, 2027 (23:59 AoE) Acceptance notification : March 27, 2027 Final manuscript submission : April 17, 2027 (23:59 AoE) Early registration deadline : April 17, 2027",
                "2027-01-10",
                "2027-01-11",
                "20270111T115900Z",
            ),
            (
                "ICML",
                "https://icml.cc/Conferences/2027/CallForPapers",
                "Full paper submission deadline: January 22, 2027 11:59 PM AOE or",
                "2027-01-22",
                "2027-01-23",
                "20270123T115900Z",
            ),
        ] {
            let mut source = quality_test_source(acronym, url);
            source.edition = Some(2027);
            let mut item = item_from_source(
                source,
                "fetched".into(),
                deadline_evidence_from_html(&format!("<p>{row}</p>"), issue_date),
                issue_date,
                None,
                None,
            );
            assert_eq!(item.configured_deadline.as_deref(), Some(local_date));
            let cutoff = item.deadline_cutoff.unwrap();
            assert_eq!(timestamp(cutoff), format!("{local_date}T23:59:00-12:00"));
            assert_eq!(checked_stored_cutoff(&item), Some(cutoff));
            let close = cutoff.to_offset(UtcOffset::UTC);
            let before = close - time::Duration::seconds(1);
            assert_eq!(
                cutoff_status(kst_date, cutoff, before),
                (Some(0), "due today".into())
            );
            assert_eq!(
                cutoff_status(kst_date, cutoff, close),
                (Some(0), "closed".into())
            );
            assert!(deadline_cell(&item).contains(&format!("{kst_date} 20:59 KST")));
            assert!(
                google_calendar_url(&item)
                    .unwrap()
                    .contains(&format!("&dates={utc_marker}/"))
            );

            let mut issue = test_issue(kst_date);
            (item.days_until_deadline, item.deadline_status) =
                cutoff_status(kst_date, cutoff, before);
            issue.items[0] = item;
            let timed = render_ics(&issue);
            assert!(timed.contains(&format!("\r\nDTSTART:{utc_marker}\r\n")));
            issue.items[0].deadline_cutoff = None;
            let all_day = render_ics(&issue);
            assert!(all_day.contains(&format!(
                "\r\nDTSTART;VALUE=DATE:{}\r\n",
                local_date.replace('-', "")
            )));
            assert_eq!(
                timed.lines().find(|line| line.starts_with("UID:")),
                all_day.lines().find(|line| line.starts_with("UID:"))
            );
        }
    }

    #[test]
    fn cutoff_needs_unambiguous_clock_evidence_from_the_selected_submission() {
        let url = "https://2027.ieee-isit.org/call-papers";
        let date = parse_iso_date_token("2027-01-10").unwrap();
        for row in [
            "Paper submission deadline: January 10, 2027",
            "Paper submission deadline: January 10, 2027 (AoE)",
            "Paper submission deadline: January 10, 2027 23:59 local time",
            "Paper submission deadline: January 10, 2027 23:59 AoE or 17:59 ET",
            "Paper submission deadline: January 10, 2027 11:59 PM AoE or",
            "Paper submission deadline: January 10, 2027 Abstract deadline: January 9, 2027 23:59 AoE",
            "Paper submission deadline: January 10, 2027 Acceptance notification: January 10, 2027 23:59 AoE",
            "Paper submission deadline: January 10, 2027 Camera-ready: January 10, 2027 23:59 AoE",
            "Paper submission deadline: January 10, 2027 Final manuscript submission: January 10, 2027 23:59 AoE",
            "Paper submission deadline: January 10, 2027 23:59 AoE; extended deadline: January 12, 2027",
        ] {
            let signals = vec![row.to_string()];
            assert_eq!(
                deadline_cutoff_from_evidence(url, Some(2027), &signals, date),
                None,
                "{row}"
            );
        }

        let original = "Paper submission deadline: January 10, 2027 23:59 AoE".to_string();
        assert!(
            deadline_cutoff_from_evidence(url, Some(2028), std::slice::from_ref(&original), date)
                .is_none()
        );
        assert!(
            deadline_cutoff_from_evidence(
                url,
                Some(2027),
                &[original.clone(), original.replace("23:59", "22:59")],
                date,
            )
            .is_none()
        );

        let mut source = quality_test_source("ISIT", url);
        source.edition = Some(2027);
        let item = item_from_source(
            source.clone(),
            "fetched".into(),
            deadline_evidence_from_html(&format!("<p>{original}</p>"), "2026-12-01"),
            "2026-12-01",
            None,
            None,
        );
        let cached = item_from_source(
            source.clone(),
            "http 406 Not Acceptable".into(),
            vec![],
            "2026-12-01",
            Some(&item),
            None,
        );
        assert!(cached.deadline_cutoff.is_some());
        assert_eq!(cached.deadline_cutoff, item.deadline_cutoff);
        assert_eq!(cached.last_verified_at, item.last_verified_at);
        let changed = item_from_source(
            source,
            "fetched".into(),
            vec!["Paper submission deadline: January 12, 2027".into()],
            "2026-12-01",
            Some(&item),
            None,
        );
        assert_eq!(changed.configured_deadline.as_deref(), Some("2027-01-12"));
        assert!(changed.deadline_cutoff.is_none());
    }

    #[test]
    fn sec_tbd_schedule_cannot_promote_or_restore_an_event_date() {
        let html = include_str!("../tests/fixtures/cfp/sec2027-schedule.html");
        let url = "https://acm-ieee-sec.org/2027/call_for_papers.php";
        let issue_date = "2026-12-01";
        let signals = deadline_signals_from_html(html, issue_date);
        assert_eq!(signals, ["Paper submission TBD"]);
        for text in [
            strip_html(html).as_str(),
            "nce (tentative) Dec 7–10, 2027 Paper submission Submissions are handled through HotCRP.",
            "Conference (tentative) December 7, 2027 Paper submission Submission link coming soon.",
            "Conference December 7, 2027 Paper Submission",
            "Paper submission deadline TBD Conference takes place on Friday December 7, 2027 Paper submission",
            "Paper submission: TBD Conference 2027-12-07 to 2027-12-10",
            "Paper submission 7 to 10 Dec 2027 (event dates)",
            "Paper submission 7 December 2027 – 10 December 2027",
        ] {
            assert!(
                candidate_deadline_dates_from_signal(text).is_empty(),
                "{text}"
            );
        }
        for (text, expected) in [
            ("Paper submission December 7, 2027", "2027-12-07"),
            ("December 7, 2027 Paper submission", "2027-12-07"),
            (
                "Conference dates: Dec 7–10, 2027 Paper submission deadline: September 22, 2027",
                "2027-09-22",
            ),
            (
                "Paper submission: September 22, 2027 Extended to September 29, 2027",
                "2027-09-29",
            ),
        ] {
            assert_eq!(
                candidate_deadline_dates_from_signal(text),
                [parse_iso_date_token(expected).unwrap()],
                "{text}"
            );
        }

        let mut source = quality_test_source("SEC", url);
        source.edition = Some(2027);
        let mut issue = test_issue(issue_date);
        let mut old = issue.items[0].clone();
        old.acronym = source.acronym.clone();
        old.url = "https://acm-ieee-sec.org/2027/".into();
        old.edition = Some(2027);
        old.configured_deadline = Some("2027-12-07".into());
        old.days_until_deadline = days_until(issue_date, "2027-12-07");
        old.deadline_status = deadline_status(old.days_until_deadline);
        old.deadline_signals = vec![
            strip_html(html),
            "nce (tentative) Dec 7–10, 2027 Paper submission Submissions are handled through HotCRP."
                .into(),
        ];
        issue.items[0] = old.clone();
        issue.active_count = 1;
        assert_eq!(
            validate_issue(&issue).unwrap_err().to_string(),
            "Verified CFP lacks dated evidence: SEC"
        );

        let blocked = item_from_source(
            source.clone(),
            "http 406 Not Acceptable".into(),
            vec![],
            issue_date,
            Some(&old),
            None,
        );
        assert_eq!(blocked.url, url);
        assert_eq!(blocked.edition, Some(2027));
        assert!(blocked.configured_deadline.is_none());
        assert!(blocked.last_verified_at.is_none());
        let reviewed = item_from_source(
            source,
            "fetched".into(),
            signals,
            issue_date,
            Some(&old),
            None,
        );
        assert!(!reviewed.is_confirmed_open());
        assert!(google_calendar_url(&reviewed).is_none());
        issue.items[0] = reviewed;
        issue.active_count = 0;
        issue.with_configured_deadline_count = 0;
        validate_issue(&issue).unwrap();
        assert!(!render_ics(&issue).contains("BEGIN:VEVENT"));
        let page = render_markdown(&issue);
        assert!(page.contains(url));
        assert!(page.contains("No dated CFP posted on official page"));
    }

    #[test]
    fn extracts_nearest_open_deadline_from_official_page_signals() {
        let signals = vec![
            "Special Issue on Low-Altitude Wireless Networks Deadline: 1 Mar 2026 (Extended)"
                .to_string(),
            "Integrated Sensing and Communication for IoT Networking in 6G and Beyond Submission Deadline: August 15th, 2026 Guest Editors"
                .to_string(),
            "06 Jun 2026 Paper Submission Deadline : Final Deadline 30 Jun 2026 Acceptance Notification"
                .to_string(),
        ];
        assert_eq!(
            inferred_deadline_from_signals(&signals, "2026-07-03"),
            Some("2026-08-15".to_string())
        );
        assert_eq!(
            inferred_deadline_from_signals(&signals[2..], "2026-07-03"),
            Some("2026-06-06".to_string())
        );
    }

    #[test]
    fn ignores_non_submission_operational_milestones() {
        let signals = vec![
            "Important Dates 15 May 2026 Call for Posters & Demos - Final Version Submission : Deadline Closed 01 Jun 2026 Call for Tutorials - Tutorial Material Due : Deadline Closed 09 Jun 2026 Apply for a Travel Grant : Deadline Closed 17 Jun 2026 Conference Begins".to_string(),
        ];

        assert_eq!(inferred_deadline_from_signals(&signals, "2026-07-03"), None);
        assert!(deadline_signals_from_text(&signals[0], "2026-07-03").is_empty());
    }

    #[test]
    fn workshop_organizer_milestones_are_not_author_submission_evidence() {
        let issue_date = "2026-12-01";
        let html = include_str!("../tests/fixtures/cfp/ifip-networking2027-workshop-dates.html");
        let paper = "Workshop papers submission deadline: March 22, 2027";
        let organizer = "Workshop call for papers due: January 27, 2027";
        assert_eq!(deadline_signals_from_html(html, issue_date), [paper]);
        for text in [
            organizer,
            "Workshop call for papers due (extended deadline: February 3, 2027)",
            "Workshop proposal submission: December 20, 2026",
            "Workshop proposal submission deadline: December 20, 2026; extended to January 2, 2027",
            "Workshop papers submission deadline TBD. Workshop call for papers due: January 27, 2027",
            "Workshop call for papers due: January 27, 2027; extended to February 3, 2027. Workshop papers submission deadline TBD",
        ] {
            assert!(
                candidate_deadline_dates_from_signal(text).is_empty(),
                "{text}"
            );
            assert!(
                deadline_signals_from_text(text, issue_date).is_empty(),
                "{text}"
            );
        }
        for (text, expected) in [
            (
                "Workshop call for papers due: January 27, 2027 Workshop papers submission deadline March 22, 2027",
                "2027-03-22",
            ),
            (
                "Workshop call for papers due: January 27, 2027; extended to February 3, 2027 Workshop papers submission deadline March 22, 2027",
                "2027-03-22",
            ),
            (
                "Workshop call for papers due: January 27, 2027. March 22, 2027 Papers due",
                "2027-03-22",
            ),
            (
                "Workshop proposal submission: 2026-12-20 Papers due: March 22, 2027",
                "2027-03-22",
            ),
            (
                "Read our Call for Papers: Papers due: March 22, 2027",
                "2027-03-22",
            ),
            (
                "Call for Workshop Papers Deadline: Extended to 31 January 2026 (FIRM)",
                "2026-01-31",
            ),
            (
                "Workshop call for papers due: January 27, 2027; Workshop papers submission deadline: March 22, 2027 (extended to March 29, 2027)",
                "2027-03-29",
            ),
        ] {
            let signals = deadline_signals_from_text(text, issue_date);
            assert_eq!(
                inferred_deadline_from_signals(&signals, issue_date).as_deref(),
                Some(expected),
                "{text}"
            );
        }
    }

    #[test]
    fn workshop_deadline_correction_invalidates_bad_cache_and_preserves_calendar_uid() {
        let issue_date = "2026-12-01";
        let html = include_str!("../tests/fixtures/cfp/ifip-networking2027-workshop-dates.html");
        let mut source = quality_test_source(
            "IFIP Networking Workshops",
            "https://networking.ifip.org/2027/index.php/author-info/call-for-workshops",
        );
        source.venue_type = "Workshop".into();
        source.edition = Some(2027);
        let corrected = item_from_source(
            source.clone(),
            "fetched".into(),
            deadline_signals_from_html(html, issue_date),
            issue_date,
            None,
            None,
        );
        assert_eq!(corrected.configured_deadline.as_deref(), Some("2027-03-22"));
        assert!(corrected.deadline_verified);

        let mut issue = test_issue(issue_date);
        issue.conference_count -= 1;
        issue.workshop_count += 1;
        issue.active_count = 1;
        let mut old = corrected.clone();
        old.configured_deadline = Some("2027-01-27".into());
        old.days_until_deadline = days_until(issue_date, "2027-01-27");
        old.deadline_status = deadline_status(old.days_until_deadline);
        old.deadline_signals
            .insert(0, "Workshop call for papers due: January 27, 2027".into());
        issue.items[0] = old.clone();
        assert_eq!(
            validate_issue(&issue).unwrap_err().to_string(),
            "Verified CFP lacks dated evidence: IFIP Networking Workshops"
        );
        old.deadline_signals.truncate(1);
        let stale = item_from_source(
            source.clone(),
            "fetch failed".into(),
            vec![],
            issue_date,
            Some(&old),
            None,
        );
        assert!(!stale.deadline_verified);
        assert!(stale.configured_deadline.is_none());
        assert!(stale.last_verified_at.is_none());

        let cached = item_from_source(
            source,
            "fetch failed".into(),
            vec![],
            issue_date,
            Some(&corrected),
            None,
        );
        assert!(cached.deadline_verified);
        assert_eq!(cached.configured_deadline, corrected.configured_deadline);
        assert_eq!(cached.last_verified_at, corrected.last_verified_at);

        let previous_ics = render_ics(&issue).replace("\r\n ", "");
        issue.items[0] = corrected;
        validate_issue(&issue).unwrap();
        let corrected_ics = render_ics(&issue).replace("\r\n ", "");
        assert!(previous_ics.contains("DTSTART;VALUE=DATE:20270127"));
        assert!(corrected_ics.contains("DTSTART;VALUE=DATE:20270322\r\nDTEND;VALUE=DATE:20270323"));
        assert!(!corrected_ics.contains("DTSTART;VALUE=DATE:20270127"));
        assert_eq!(
            previous_ics.lines().find(|line| line.starts_with("UID:")),
            corrected_ics.lines().find(|line| line.starts_with("UID:"))
        );
        let markdown = render_markdown(&issue);
        assert!(markdown.lines().any(|line| {
            line.contains("IFIP Networking Workshops 2027")
                && line.contains("data-cfp-deadline=\"2027-03-22\"")
                && line.contains("dates=20270322/20270323")
        }));
        assert!(!markdown.contains("dates=20270127/20270128"));
    }

    #[test]
    fn filters_navigation_only_cfp_signal_snippets() {
        let text = "Important Dates Call for Papers Call for Posters & Demos Call for Workshop Proposals Call for Tutorials";

        assert!(deadline_signals_from_text(text, "2026-07-03").is_empty());
    }

    #[test]
    fn keeps_latest_closed_deadline_when_no_open_signal_exists() {
        let signals = vec![
            "Important Dates 06 Jun 2026 Paper Submission Deadline : Final Deadline".to_string(),
            "30 Jun 2026 Acceptance Notification".to_string(),
        ];

        assert_eq!(
            inferred_deadline_from_signals(&signals, "2026-07-03"),
            Some("2026-06-06".to_string())
        );
    }

    #[test]
    fn accepts_ai_deadline_only_with_official_source_and_evidence() {
        let source = quality_test_source(
            "INFOCOM",
            "https://infocom2026.ieee-infocom.org/call-papers",
        );
        let mut finding = AiDeadlineFinding {
            deadline: Some("2026-07-24".to_string()),
            status: "found".to_string(),
            evidence: "Paper submission deadline: 24 July 2026".to_string(),
            source_url: "https://infocom2026.ieee-infocom.org/call-papers".to_string(),
        };

        let signal =
            accepted_ai_deadline_signal(finding.clone(), &source, "models/gemini-2.5-flash")
                .expect("official AI finding should be accepted");
        assert_eq!(signal.deadline.as_deref(), Some("2026-07-24"));
        assert!(signal.signal.contains("AI-assisted official CFP lookup"));
        assert!(signal.signal.contains("Paper submission deadline"));
        finding.source_url = "https://wcnc2026.ieee-wcnc.org/call-papers".to_string();
        assert!(
            accepted_ai_deadline_signal(finding.clone(), &source, "models/gemini-2.5-flash")
                .is_none()
        );
        finding.source_url = source.url.clone();
        finding.evidence = "Registration deadline: 24 July 2026".to_string();
        assert!(
            accepted_ai_deadline_signal(finding.clone(), &source, "models/gemini-2.5-flash")
                .is_none()
        );
        finding.evidence = "Paper submission deadline: 24 July 2026".to_string();
        finding.status = "not_found".to_string();
        assert!(
            accepted_ai_deadline_signal(finding.clone(), &source, "models/gemini-2.5-flash")
                .is_none()
        );
        finding.status = "found".to_string();
        finding.evidence = "Paper submission deadline: 1 July 2026".to_string();
        assert!(accepted_ai_deadline_signal(finding, &source, "models/gemini-2.5-flash").is_none());
    }

    #[test]
    fn rejects_ai_deadline_from_blocked_aggregator() {
        let source = quality_test_source(
            "INFOCOM",
            "https://infocom2026.ieee-infocom.org/call-papers",
        );
        let finding = AiDeadlineFinding {
            deadline: Some("2026-07-24".to_string()),
            status: "found".to_string(),
            evidence: "Paper submission deadline: 24 July 2026".to_string(),
            source_url: "https://conferenceindex.org/event/infocom".to_string(),
        };

        assert!(accepted_ai_deadline_signal(finding, &source, "models/gemini-2.5-flash").is_none());
    }

    #[test]
    fn parses_ai_deadline_json_wrapped_in_model_text() {
        let text = r#"```json
        {"status":"found","deadline":"2026-08-31","evidence":"Workshop Paper Submission Deadline August 31, 2026","source_url":"https://www.sigmobile.org/mobihoc/2026/workshop-ai-ran.html"}
        ```"#;
        let parsed = parse_ai_deadline_text(text).expect("JSON object should parse");
        assert_eq!(parsed.deadline.as_deref(), Some("2026-08-31"));
        assert!(
            parsed
                .evidence
                .contains("Workshop Paper Submission Deadline")
        );
    }

    #[test]
    fn ai_fallback_target_filter_limits_which_sources_can_spend_quota() {
        let icc = quality_test_source("ICC", "https://www.ieee-icc.org/2026/authors/");
        let tmlcn = quality_test_source(
            "IEEE TMLCN CFP",
            "https://www.comsoc.org/publications/journals/ieee-tmlcn/cfp",
        );
        let targets = vec!["icnc".to_string(), "icc".to_string(), "wiopt".to_string()];

        assert!(cfp_ai_target_matches(&icc, &targets));
        assert!(!cfp_ai_target_matches(&tmlcn, &targets));
    }

    #[test]
    fn journal_special_issue_evidence_rejects_generic_cfp_rows() {
        let mut generic = quality_test_item(
            "IEEE TWC CFP",
            "https://www.comsoc.org/publications/journals/ieee-transactions-wireless-communications/cfp",
        );
        generic.venue_type = "Journal special issue".to_string();
        generic.fetch_status = "fetched".to_string();
        generic.deadline_signals = Vec::new();

        let mut special = quality_test_item(
            "IEEE JSAC CFP",
            "https://www.comsoc.org/publications/journals/ieee-jsac/cfp",
        );
        special.venue_type = "Journal special issue".to_string();
        special.fetch_status = "fetched".to_string();
        special.deadline_signals = vec![
            "Special Issue Paper Topic Publication Date Manuscript Submission Deadline 1 October 2026"
                .to_string(),
        ];

        assert!(!journal_special_issue_signal_evidence(&generic));
        assert!(journal_special_issue_signal_evidence(&special));
    }

    #[test]
    fn source_quality_gate_allows_official_society_and_publisher_sources() {
        let items = vec![
            quality_test_item("AAAI", "https://aaai.org/conference/aaai/aaai-26/"),
            quality_test_item(
                "TVT",
                "https://vtsociety.org/publication/ieee-transactions-vehicular-technology",
            ),
            quality_test_item(
                "COMNET",
                "https://www.sciencedirect.com/journal/computer-networks/about/call-for-papers",
            ),
        ];

        assert!(validate_source_quality(&items).is_ok());
    }

    #[test]
    fn source_quality_gate_rejects_predatory_aggregators() {
        let items = vec![quality_test_item(
            "FAKE",
            "https://waset.org/wireless-communications-conference",
        )];

        let error = validate_source_quality(&items)
            .expect_err("WASET-style aggregator source should be rejected")
            .to_string();
        assert!(error.contains("blocked low-quality pattern"));
        assert!(error.contains("waset.org"));
    }

    #[test]
    fn source_quality_gate_rejects_known_stale_official_pages() {
        let items = vec![quality_test_item("WiOpt", "https://wi-opt.org/cfp.html")];

        let error = validate_source_quality(&items)
            .expect_err("stale WiOpt 2022 CFP page should not be reintroduced")
            .to_string();
        assert!(error.contains("blocked low-quality pattern"));
        assert!(error.contains("wi-opt.org/cfp.html"));
    }

    #[test]
    fn source_quality_gate_rejects_untrusted_domains_by_default() {
        let items = vec![quality_test_item(
            "UNKNOWN",
            "https://example-conference-hub.test/cfp",
        )];

        let error = validate_source_quality(&items)
            .expect_err("unknown CFP domains should require explicit allowlisting")
            .to_string();
        assert!(error.contains("untrusted CFP domain"));
    }

    #[test]
    fn official_url_validation_checks_the_host_not_substrings() {
        assert!(trusted_cfp_url("https://icc2027.ieee-icc.org/cfp"));
        assert!(trusted_cfp_url(
            "https://hscc-iccps2027.taylortjohnson.com/call-for-papers/"
        ));
        for url in [
            "https://www.taylortjohnson.com/",
            "https://hscc-iccps2027.taylortjohnson.com.example.org/",
            "https://foo.hscc-iccps2027.taylortjohnson.com/",
            "http://hscc-iccps2027.taylortjohnson.com/",
            "https://hscc-iccps2027.taylortjohnson.com:444/",
            "https://hscc-iccps2028.taylortjohnson.com/",
            "https://ieee-icc.org.evil.example/cfp",
            "https://evil.example/?source=https://www.comsoc.org/cfp",
            "https://www.comsoc.org@evil.example/cfp",
            "javascript:https://www.comsoc.org/cfp",
            "https://www.comsoc.org/cfp\nBEGIN:VEVENT",
            "https://www.comsoc.org/cfp\"<script>",
        ] {
            assert!(!trusted_cfp_url(url), "{url}");
        }
    }

    #[test]
    fn next_editions_need_a_real_matching_page_and_submission_date() {
        let source = quality_test_source("ICC", "https://icc2026.ieee-icc.org/cfp");
        assert_eq!(
            next_edition_url(&source, 2027).as_deref(),
            Some("https://icc2027.ieee-icc.org/cfp")
        );
        let mut page = CfpPage {
            links: Vec::new(),
            status: "fetched".to_string(),
            url: "https://icc2027.ieee-icc.org/cfp".to_string(),
            html: "<title>IEEE ICC 2027</title><p>Paper submission deadline: October 2, 2026</p>"
                .to_string(),
        };
        assert!(confirms_edition(
            &quality_test_source("ICC", "https://icc2027.ieee-icc.org/cfp"),
            &page,
            2027,
            "2026-10-15",
            Some("2025-11-10")
        ));
        assert!(!confirms_edition(
            &quality_test_source("ICC", "https://icc2027.ieee-icc.org/cfp"),
            &page,
            2027,
            "2026-10-15",
            Some("2026-10-02")
        ));
        page.html = "<title>IEEE ICC 2027</title><p>Conference May 30, 2027</p>".to_string();
        assert!(!confirms_edition(
            &quality_test_source("ICC", "https://icc2027.ieee-icc.org/cfp"),
            &page,
            2027,
            "2026-10-15",
            None
        ));
        page.html = "<title>IEEE ICC 2026</title><a href='/2027'>Next year</a><p>Paper submission deadline: October 2, 2025</p>".to_string();
        assert!(!confirms_edition(
            &quality_test_source("ICC", "https://icc2027.ieee-icc.org/cfp"),
            &page,
            2027,
            "2026-10-15",
            None
        ));
        page.status = "http 404 Not Found".to_string();
        assert!(!confirms_edition(
            &quality_test_source("ICC", "https://icc2027.ieee-icc.org/cfp"),
            &page,
            2027,
            "2026-10-15",
            None
        ));
    }

    #[test]
    fn short_edition_years_are_whole_tokens() {
        for heading in [
            "NSDI '27 Call for Papers",
            "NSDI ’27",
            "NSDI &#039;27 Call",
            "ICC 2027",
        ] {
            assert!(names_edition(heading, 2027), "{heading}");
        }
        for heading in ["NSDI '26", "NSDI 27", "room '275", "'27th edition", ""] {
            assert!(!names_edition(heading, 2027), "{heading}");
        }
    }

    async fn renamed_call_page(front: &str, call: Option<&str>) -> (CfpSource, String) {
        let mut pages = vec![(404, "Missing".to_string()), (200, front.to_string())];
        pages.extend(call.map(|html| (200, html.to_string())));
        // The last known edition stays reachable when the new one is not accepted.
        pages.push((200, "<h1>IEEE ICC 2026</h1>".to_string()));
        let (client, root, server) = mock_icc_pages(pages).await;
        let source = quality_test_source(
            "ICC",
            &format!("{}call-papers", root.replace("icc2027", "icc2026")),
        );
        let mut remaining = SOURCE_LIMIT;
        let (source, _) =
            resolve_source_page(&client, source, "2026-10-15", None, &mut remaining).await;
        server.abort();
        (source, root)
    }

    #[tokio::test]
    async fn a_renamed_call_page_is_found_from_the_new_front_page() {
        let (source, root) = renamed_call_page(
            "<h1>IEEE ICC 2027</h1><a href='/authors/call-technical-papers'>Call for Technical Papers</a>",
            Some("<h1>IEEE ICC 2027</h1><p>Paper submission deadline: October 2, 2026</p>"),
        )
        .await;
        assert_eq!(source.edition, Some(2027));
        assert_eq!(source.url, format!("{root}authors/call-technical-papers"));
    }

    #[tokio::test]
    async fn a_front_page_alone_never_starts_a_new_edition() {
        let dated = "<h1>IEEE ICC 2027</h1><p>Paper submission deadline: October 2, 2026</p>";
        for link in [
            "",
            "<a href='/call-workshop-papers'>Call for Workshop Papers</a>",
            "<a href='https://www.usenix.org/call-for-papers'>Call for Papers</a>",
            "<a href='/2026/call-for-papers'>Call for Papers</a>",
        ] {
            let (source, _) = renamed_call_page(&format!("{dated}{link}"), None).await;
            assert_eq!(source.edition, Some(2026), "{link}");
        }
    }

    #[test]
    fn expired_calls_leave_the_publication_but_not_the_snapshot() {
        let mut issue = test_issue("2026-10-15");
        let template = issue.items[1].clone();
        issue.items = [
            ("KEPT", Some(-90)),
            ("GONE", Some(-91)),
            ("OVERDUE", Some(-301)),
            ("UNDATED", None),
        ]
        .map(|(acronym, days)| CfpItem {
            acronym: acronym.into(),
            configured_deadline: days.map(|_| "2026-01-01".into()),
            days_until_deadline: days,
            deadline_status: deadline_status(days),
            ..template.clone()
        })
        .into();
        issue.source_count = 4;
        let public = published(&issue);
        let names: Vec<_> = public.items.iter().map(|item| &item.acronym).collect();
        assert_eq!(names, ["KEPT", "UNDATED"]);
        assert_eq!(public.conference_count, 2);
        assert_eq!(public.with_configured_deadline_count, 1);
        assert_eq!(public.source_count, 4);

        let page = render_markdown(&issue);
        assert!(page.contains("days ago: GONE, OVERDUE\n"));
        assert!(page.contains("check the source list: OVERDUE</p>"));
        assert!(page.contains("Inspect all 2 source evidence records"));
    }

    fn icc_page(html: &str) -> CfpPage {
        let url = "https://icc2027.ieee-icc.org/authors/call-papers";
        CfpPage {
            status: "fetched".into(),
            url: url.into(),
            html: html.into(),
            links: page_links(html, url),
        }
    }

    #[test]
    fn links_are_read_as_browsers_do_and_belong_to_their_own_page() {
        let html = "<A class=x HREF=kit.zip#top>LaTeX\n <b>Template</b></A><!-- <a href='old.zip'>LaTeX</a> --><a name='x'>LaTeX</a>";
        let links = page_links(html, "https://icc2027.ieee-icc.org/authors/frame.html");
        assert_eq!(links.len(), 1);
        assert_eq!(
            links[0].url.as_str(),
            "https://icc2027.ieee-icc.org/authors/kit.zip"
        );
        assert_eq!(links[0].label, "LaTeX Template");
        assert_eq!(
            &*links[0].page,
            "https://icc2027.ieee-icc.org/authors/frame.html"
        );
        // A page full of links costs no more than a long one.
        let many = "<a href=x>x</a>".repeat(LINK_LIMIT + 1);
        assert_eq!(page_links(&many, "https://www.ieee.org/").len(), LINK_LIMIT);
        let long = format!("https://www.ieee.org/{}/", "x".repeat(500));
        assert!(page_links("<a href=x>x</a>", &long).is_empty());
    }

    #[test]
    fn words_begin_where_a_reader_sees_them_begin() {
        for (text, words) in [
            ("LaTeX_styleFiles", " latex style files "),
            ("General information", " general information "),
            ("ICC2027-IEEEtran.zip", " icc2027 ieeetran zip "),
            ("", " "),
        ] {
            assert_eq!(spaced_words(text), words, "{text}");
        }
    }

    #[test]
    fn templates_come_from_official_links_of_this_edition() {
        let mut source = quality_test_source("ICC", "https://icc2027.ieee-icc.org/cfp");
        source.edition = Some(2027);
        let found = |html: &str| official_template(&source, &icc_page(html)).map(|t| t.url);
        let general = "<a href='https://www.ieee.org/conferences/publishing/templates.html'>IEEE Templates</a>";
        assert_eq!(
            found(general).as_deref(),
            Some("https://www.ieee.org/conferences/publishing/templates.html")
        );
        for (link, url) in [
            (
                "<a href='../files/icc-kit.zip#top'>LaTeX style files</a>",
                "https://icc2027.ieee-icc.org/files/icc-kit.zip",
            ),
            (
                "<a href='IEEEtran.cls'>LaTeX</a>",
                "https://icc2027.ieee-icc.org/authors/IEEEtran.cls",
            ),
            // Uploaded in 2026, for 2027
            (
                "<a href='/wp-content/uploads/2026/08/kit.zip'>LaTeX</a>",
                "https://icc2027.ieee-icc.org/wp-content/uploads/2026/08/kit.zip",
            ),
        ] {
            assert_eq!(found(link).as_deref(), Some(url));
        }
        let zip = "<a href='latex.zip'>LaTeX template</a>";
        assert_eq!(
            found(&format!("{general}{zip}")),
            found(zip),
            "a ZIP file comes first"
        );
        for other in [
            "<a href='/files/word.docx'>Word template</a>",
            "<a href='/files/word.zip'>Word template</a>",
            "<a href='/files/template.pdf'>Sample PDF</a>",
            "<a href='/files/rebuttal.zip'>LaTeX template for the rebuttal</a>",
            "<a href='files/LaTeX Poster.zip'>Download</a>",
            "<a href='files/ICC 2026 LaTeX.zip'>Download</a>",
            "<a href='/demos/latex.zip'>LaTeX template</a>",
            "<a href='/help/latex-faq.html'>LaTeX FAQ</a>",
            "<a href='/help/latex.html'>LaTeX</a>",
            "<a href='#latex'>LaTeX template</a>",
            "<a href='/workshops/latex.zip'>LaTeX template</a>",
            "<a href='/files/icc2026-latex.zip'>LaTeX template</a>",
            "<a href='/uploads/icc2026/latex.zip'>LaTeX template</a>",
            "<a href='/2027/files/icc2026-latex.zip'>LaTeX template</a>",
            "<a href='/files/icc2019-latex.zip'>LaTeX template</a>",
            "<a href='/files/latex.zip'>LaTeX template 2026</a>",
            "<a href='https://icc2026.ieee-icc.org/files/latex.zip'>LaTeX template</a>",
            "<a href='http://www.ieee.org/latex.zip'>LaTeX template</a>",
            "<a href='https://www.ieee.org:8443/latex.zip'>LaTeX template</a>",
            "<a href='https://user@www.ieee.org/latex.zip'>LaTeX template</a>",
            "<a href='https://evil.example/latex.zip'>LaTeX template</a>",
            "<a href='https://evil.example&amp;sol;.ieee.org/latex.zip'>LaTeX template</a>",
            "<a href='https://www.overleaf.com/read/abcdef'>LaTeX template</a>",
            "<a href='https://github.com/someone'>LaTeX template</a>",
            "<a href='https://github.com/orgs/example/people'>LaTeX template</a>",
            "<a href='https://github.com/trending/rust'>LaTeX template</a>",
            "<a href='https://github.com/some%20one/latex'>LaTeX template</a>",
            "<a href='https://github.com/login/oauth/authorize?client_id=x'>LaTeX template</a>",
            "<a href='https://www.ieee.org/latex)](https://evil.example/).zip'>LaTeX template</a>",
            "<!-- <a href='/files/latex.zip'>LaTeX template</a> -->",
            "<a href='/authors/call-papers'>Call for Papers</a>",
        ] {
            assert_eq!(found(other), None, "{other}");
        }
        for url in [
            "https://github.com/acl-org/acl-style-files",
            "https://github.com/acl-org/acl-style-files/tree/master/latex",
            "https://www.overleaf.com/latex/templates/icc/abcdef",
        ] {
            assert!(template_url(url), "{url}");
        }
        // What this venue says of its papers is not on another site, nor on a page of another year or of its workshops.
        for other in [
            "https://www.ieee.org/conferences/",
            "https://icc2027.ieee-icc.org/2026/authors",
            "https://icc2027.ieee-icc.org/workshops/authors",
            "https://icc2027.ieee-icc.org/rebuttal/authors",
        ] {
            let mut page = icc_page("");
            page.links = page_links(general, other);
            assert_eq!(official_template(&source, &page), None, "{other}");
        }
    }

    #[test]
    fn venues_on_one_host_keep_their_own_templates() {
        let general = "<a href='https://github.com/someone/kit'>LaTeX template</a>";
        for (acronym, call, own, other) in [
            (
                "MobiCom",
                "https://www.sigmobile.org/mobicom/2027/cfp.html",
                ["mobicom/2027/latex.zip", "files/mobicom2027-latex.zip"],
                ["mobisys/2027/latex.zip", "latex.zip"],
            ),
            (
                "NSDI",
                "https://www.usenix.org/conference/nsdi27/call-for-papers",
                [
                    "sites/default/files/latex.zip",
                    "conference/nsdi27/latex.zip",
                ],
                ["conference/osdi27/latex.zip", "conference/nsdi26/latex.zip"],
            ),
        ] {
            let mut source = quality_test_source(acronym, call);
            source.edition = Some(2027);
            let root = reqwest::Url::parse(call).unwrap().join("/").unwrap();
            for (path, wanted) in own
                .map(|path| (path, true))
                .into_iter()
                .chain(other.map(|path| (path, false)))
            {
                let url = root.join(path).unwrap().to_string();
                let guide = url.replace("latex.zip", "guide");
                let html = format!(
                    "<a href='{url}'>LaTeX template</a><a href='{guide}'>Author guidelines</a>"
                );
                let mut page = CfpPage {
                    status: "fetched".into(),
                    url: call.into(),
                    links: page_links(&html, call),
                    html: String::new(),
                };
                let found = official_template(&source, &page).map(|t| t.url);
                assert_eq!(found, wanted.then_some(url));
                assert_eq!(author_pages(&source, &page).len(), usize::from(wanted));
                // Nor is it for this venue what a page in the folder of another one links to.
                page.links = page_links(general, &guide);
                assert_eq!(
                    official_template(&source, &page).is_some(),
                    wanted,
                    "{guide}"
                );
            }
        }
    }

    #[test]
    fn what_ends_during_a_run_is_told_by_the_clock_at_its_end() {
        let now = time::macros::datetime!(2026-12-05 12:00 UTC);
        let mut item = quality_test_item("ICC", "https://www.ieee.org/cfp/2027");
        item.configured_deadline = Some("2026-12-20".into());
        item.days_until_deadline = Some(15);
        item.deadline_verified = true;
        item.last_verified_at = Some("2026-11-28T12:00:05Z".into());
        item.template = Some(CfpTemplate {
            url: "https://www.ieee.org/latex.zip".into(),
            page: "https://www.ieee.org/authors".into(),
        });
        settle(&mut item, "2026-12-05", now);
        assert!(item.is_confirmed_open());
        settle(&mut item, "2026-12-05", now + Duration::from_secs(10));
        assert!(!item.deadline_verified);
        assert!(item.template.is_some());
        item.deadline_cutoff = Some(now);
        settle(&mut item, "2026-12-05", now);
        assert_eq!(
            (item.deadline_status.as_str(), item.template),
            ("closed", None)
        );
    }

    #[tokio::test]
    async fn templates_are_also_looked_for_on_two_author_pages_of_the_same_site() {
        let call = "<a href='/general'>General information</a><a href='/local'>Local information</a><a href='/authors/call-tutorials'>Tutorial submission</a><a href='/workshops/guidelines'>Author Guidelines</a><a href='/authors/submission'>Paper Submission</a><a href='/authors/guidelines'>Author Guidelines</a><a href='/authors/guidelines#more'>Author Guidelines</a>";
        let guide = "<a href='templates.zip'>LaTeX template</a>";
        let redirect = |to: &str| {
            format!(
                "HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            )
        };
        let (_, root, server) = mock_icc_responses(vec![
            redirect("/authors/new/guidelines"),
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{guide}",
                guide.len()
            ),
            redirect("https://www.usenix.org/authors"),
        ])
        .await;
        let client = plain_mock_client(&root);
        // Requests in these tests need the port, which a published link must not have.
        let source = quality_test_source("ICC", &format!("{root}authors/call-papers"));
        let mut page = CfpPage {
            status: "fetched".into(),
            url: source.url.clone(),
            links: page_links(call, &source.url),
            html: String::new(),
        };
        assert_eq!(
            author_pages(&source, &page),
            [
                format!("{root}authors/guidelines"),
                format!("{root}authors/submission")
            ]
        );
        let mut remaining = SOURCE_LIMIT;
        find_template(&client, &source, &mut page, &mut remaining).await;
        server.await.unwrap();
        assert_eq!(remaining, SOURCE_LIMIT - guide.len());
        let last = page.links.last().unwrap();
        assert_eq!(
            last.url.as_str(),
            format!("{root}authors/new/templates.zip")
        );
        assert_eq!(&*last.page, format!("{root}authors/new/guidelines"));
    }

    #[tokio::test]
    async fn a_template_on_the_call_page_or_an_empty_budget_ends_the_search() {
        let (_, root, server) = mock_icc_pages(vec![(200, "<a href=x.zip>LaTeX</a>".into())]).await;
        let client = plain_mock_client(&root);
        let source = quality_test_source("ICC", &format!("{root}authors/call-papers"));
        let guide = "<a href='/authors/guidelines'>Author Guidelines</a>";
        let page = |html: &str| CfpPage {
            status: "fetched".into(),
            url: source.url.clone(),
            links: page_links(html, &source.url),
            html: String::new(),
        };
        let kit = "<a href='https://www.ieee.org/latex.zip'>LaTeX template</a>";
        let mut remaining = 0;
        let found = find_template(
            &client,
            &source,
            &mut page(&format!("{guide}{kit}")),
            &mut remaining,
        )
        .await;
        assert_eq!(found.unwrap().url, "https://www.ieee.org/latex.zip");
        assert!(!server.is_finished());
        // The one page that is asked for is too large for what is left.
        let mut asked = page(guide);
        assert_eq!(
            find_template(&client, &source, &mut asked, &mut remaining).await,
            None
        );
        server.await.unwrap();
        assert_eq!(asked.links.len(), 1);
    }

    /// Reads the pages of a mock server as they are, without following redirects.
    fn plain_mock_client(root: &str) -> CfpHttpClient {
        let port = reqwest::Url::parse(root).unwrap().port().unwrap();
        let client = reqwest::Client::builder()
            .no_proxy()
            .resolve("icc2027.ieee-icc.org", ([127, 0, 0, 1], port).into())
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(2))
            .build()
            .unwrap();
        CfpHttpClient {
            primary: client.clone(),
            system: client,
        }
    }

    #[test]
    fn templates_go_with_a_call_that_is_over_and_outlive_only_a_failed_fetch() {
        let template = CfpTemplate {
            url: "https://www.ieee.org/latex.zip".into(),
            page: "https://www.ieee.org/authors".into(),
        };
        let source = quality_test_source("ICC", "https://www.ieee.org/cfp/2027");
        let read = |status: &str, signal: &str, old: Option<&CfpItem>| {
            let signals = [signal].map(String::from).to_vec();
            item_from_source(
                source.clone(),
                status.into(),
                signals,
                "2026-10-15",
                old,
                None,
            )
        };
        let dated = "Paper submission deadline: November 9, 2026";
        let mut old = read("fetched", dated, None);
        assert!(has_template_use(&old));
        old.template = Some(template.clone());
        let failed = read("http 503", "", Some(&old));
        assert_eq!(kept_template(&failed, Some(&old)), Some(template));
        assert_eq!(kept_template(&failed, None), None);
        // A page that was read has the last word, on the template as on the date.
        for (status, signal) in [("fetched", dated), (UNDATED, "")] {
            assert_eq!(
                kept_template(&read(status, signal, Some(&old)), Some(&old)),
                None
            );
        }
        let mut moved = failed.clone();
        moved.url = "https://icc2027.ieee-icc.org/cfp".into();
        assert_eq!(kept_template(&moved, Some(&old)), None);

        let over = "Paper submission deadline: September 9, 2026";
        assert!(!has_template_use(&read("fetched", over, None)));
        assert!(has_template_use(&read("fetched", "No date yet", None)));
        let mut journal = failed;
        journal.venue_type = "Journal special issue".into();
        assert!(!has_template_use(&journal));
        // The last day in Korea, before it has ended everywhere
        old.deadline_cutoff = Some(time::macros::datetime!(2026-12-04 23:59:59 -12));
        (old.days_until_deadline, old.deadline_status) = cutoff_status(
            "2026-12-05",
            old.deadline_cutoff.unwrap(),
            time::macros::datetime!(2026-12-05 09:00 +9),
        );
        assert!(has_template_use(&old));
    }

    #[test]
    fn templates_are_checked_and_shown_beside_every_official_link() {
        let mut issue = test_issue("2026-10-29");
        assert!(!render_markdown(&issue).contains("LaTeX template"));
        // Snapshots of earlier versions have no such field, and none is written without need.
        let json = serde_json::to_string(&issue).unwrap();
        assert!(!json.contains("template"));
        assert!(serde_json::from_str::<CfpIssue>(&json).is_ok());

        issue.items[0].template = Some(CfpTemplate {
            url: "https://www.ieee.org/latex.zip?a=1&b=2".into(),
            page: "https://www.ieee.org/authors".into(),
        });
        validate_issue(&issue).unwrap();
        let details =
            " · <a href=\"https://www.ieee.org/latex.zip?a=1&amp;b=2\">LaTeX template</a>";
        assert_eq!(render_report(&issue).matches(details).count(), 1);
        // Every row has it in the details, which only phones show, and in the column with the links.
        let page = render_markdown(&issue);
        let rows: Vec<_> = page
            .lines()
            .filter(|line| line.starts_with('|') && line.contains(">TEST0<"))
            .collect();
        assert!(rows.len() >= 2);
        for row in rows {
            assert!(row.contains(details), "{row}");
            assert!(
                row.ends_with("<br>[LaTeX template](https://www.ieee.org/latex.zip?a=1&amp;b=2) |"),
                "{row}"
            );
        }
        for (url, page) in [
            (
                "https://evil.example/latex.zip",
                "https://www.ieee.org/authors",
            ),
            (
                "https://www.ieee.org/latex.zip",
                "https://evil.example/authors",
            ),
            (
                "https://www.ieee.org/latex.zip",
                "https://www.usenix.org/authors",
            ),
        ] {
            issue.items[0].template = Some(CfpTemplate {
                url: url.into(),
                page: page.into(),
            });
            assert!(validate_issue(&issue).is_err(), "{url} {page}");
        }
    }

    #[test]
    fn frame_sources_are_bounded_and_official() {
        let html = "<frameset><frame src='top.html'><frame src=\"body.html\"><frame src='https://evil.example/date.html'></frameset>";
        let frames = cfp_frame_urls(html, "http://www.conf-icnc.org/2027/index.html");
        assert_eq!(
            frames,
            vec![
                "http://www.conf-icnc.org/2027/top.html",
                "http://www.conf-icnc.org/2027/body.html"
            ]
        );
    }

    #[test]
    fn submission_dates_do_not_borrow_event_or_abstract_dates() {
        let signals = vec!["Date 30 May - 3 June 2027 Location Washington DC Call for Technical Papers Deadline 2 October 2026".to_string()];
        assert_eq!(
            inferred_deadline_from_signals(&signals, "2026-10-15").as_deref(),
            Some("2026-10-02")
        );
        let signals = vec!["Abstract submission deadline: May 4, 2026. Full paper submission deadline: May 6, 2026. Author notification: September 24, 2026".to_string()];
        assert_eq!(
            inferred_deadline_from_signals(&signals, "2026-01-01").as_deref(),
            Some("2026-05-06")
        );
        assert!(deadline_signals_from_text(&strip_html("<!-- Paper submission deadline: May 1, 2027 --><script>deadline = '2027-05-02'</script>"), "2026-10-15").is_empty());
        let signals = vec!["August 31, 2026 Workshop Paper Submission Deadline September 21, 2026 Workshop Paper Acceptance Notification September 30, 2026 Workshop Paper Camera-Ready Deadline".to_string()];
        assert_eq!(
            inferred_deadline_from_signals(&signals, "2026-10-15").as_deref(),
            Some("2026-08-31")
        );
        let signals = vec!["Paper submission: September 19, 2026 Extended: October 18, 2026 (Firm) Paper Acceptance: November 15, 2026 Camera-ready paper: November 30, 2026".to_string()];
        assert_eq!(
            inferred_deadline_from_signals(&signals, "2026-10-15").as_deref(),
            Some("2026-10-18")
        );
        let signals = vec!["September 30, 2026 Workshop Paper Camera-Ready Deadline October 12, 2026 Student Travel Grant Application Deadline October 20, 2026 Student Travel Grant Notification of Acceptance".to_string()];
        assert_eq!(inferred_deadline_from_signals(&signals, "2026-10-15"), None);
    }

    async fn mock_icc_pages(
        pages: Vec<(u16, String)>,
    ) -> (CfpHttpClient, String, tokio::task::JoinHandle<()>) {
        let responses = pages
            .into_iter()
            .map(|(status, body)| {
                format!(
                    "HTTP/1.1 {status} Response\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
            })
            .collect();
        mock_icc_responses(responses).await
    }

    async fn mock_icc_responses(
        responses: Vec<String>,
    ) -> (CfpHttpClient, String, tokio::task::JoinHandle<()>) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            for response in responses {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut request = [0; 4096];
                assert!(stream.read(&mut request).await.unwrap() > 0);
                stream.write_all(response.as_bytes()).await.unwrap();
            }
        });
        let client = reqwest::Client::builder()
            .no_proxy()
            .resolve("icc2027.ieee-icc.org", address)
            .resolve("icc2026.ieee-icc.org", address)
            .timeout(Duration::from_secs(2))
            .build()
            .unwrap();
        (
            CfpHttpClient {
                primary: client.clone(),
                system: client,
            },
            format!("http://icc2027.ieee-icc.org:{}/", address.port()),
            server,
        )
    }

    #[tokio::test]
    async fn streamed_bodies_enforce_both_limits_without_truncating() {
        let (client, root, server) = mock_icc_responses(vec![
            "HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\n".into(),
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n".into(),
            "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\nabcd".into(),
            "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\nxyz".into(),
        ])
        .await;
        let mut remaining = 16;
        for _ in 0..2 {
            let response = client.get(&root).await.unwrap();
            assert_eq!(
                bounded_body(response, 4, &mut remaining).await,
                Err(BodyError::TooLarge)
            );
        }
        let mut remaining = 6;
        let response = client.get(&root).await.unwrap();
        assert_eq!(
            bounded_body(response, 4, &mut remaining).await.unwrap(),
            b"abcd"
        );
        let response = client.get(&root).await.unwrap();
        assert_eq!(
            bounded_body(response, 4, &mut remaining).await,
            Err(BodyError::TooLarge)
        );
        server.await.unwrap();
    }

    #[tokio::test]
    async fn oversized_subpages_discard_catalogue_dates_and_stop_edition_fallback() {
        for link in [
            "<frame src='/dates'>",
            "<a href='/authors/call-symposium-papers'>Call for Symposium Papers</a>",
        ] {
            let html = format!("<p>Paper submission deadline: 16 October 2026</p>{link}");
            let (client, root, server) = mock_icc_responses(vec![
                format!("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{html}"),
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",
                    PAGE_LIMIT + 1
                ),
            ])
            .await;
            let source = quality_test_source("ICC", &root.replace("icc2027", "icc2026"));
            let mut remaining = SOURCE_LIMIT;
            let (source, page) =
                resolve_source_page(&client, source, "2026-10-01", None, &mut remaining).await;
            server.await.unwrap();
            assert_eq!(page.status, OVERSIZED);
            assert!(page.html.is_empty());
            assert_eq!(source.edition, Some(2026));
        }
    }

    #[tokio::test]
    async fn a_dated_front_page_outlives_a_call_page_without_dates() {
        let front = "<title>ICC 2027</title><li>Paper submission deadline: 27 January 2027</li><a href='/authors/call-papers'>Call for Papers</a>";
        for (call, expected) in [
            ("<p>Topics of interest</p>", Some("2027-01-27")),
            (
                "<li>Paper submission deadline: 3 February 2027</li>",
                Some("2027-02-03"),
            ),
            ("<li>Paper submission deadline: TBA</li>", None),
            (
                "<li>Paper submission deadline: <s>January 27, 2027</s></li>",
                None,
            ),
            (
                "<li>Workshop Paper Submission Deadline: 28 June 2027</li>",
                Some("2027-01-27"),
            ),
            (
                "<li>Workshop Paper Submission Deadline: TBA</li>",
                Some("2027-01-27"),
            ),
            (
                "<p>Paper submission instructions</p><p>Notification: March 28, 2027</p>",
                Some("2027-01-27"),
            ),
            (
                "<table><tr><td>Paper submission deadline</td><td><s>27 January 2027</s></td></tr></table>",
                None,
            ),
        ] {
            let (client, root, server) =
                mock_icc_pages(vec![(200, front.into()), (200, call.into())]).await;
            let mut source = quality_test_source("ICC", &root);
            source.edition = Some(2027);
            let mut remaining = SOURCE_LIMIT;
            let (_, page) =
                resolve_source_page(&client, source, "2026-12-30", None, &mut remaining).await;
            server.await.unwrap();
            assert_eq!(
                submission_date(&page.html, "2026-12-30").as_deref(),
                expected,
                "{call}"
            );
        }
    }

    #[tokio::test]
    async fn a_call_for_another_edition_discredits_the_front_page() {
        let front = "<title>ICC 2027</title><li>Paper submission deadline: 27 January 2027</li><a href='/authors/call-papers'>Call for Papers</a>";
        let (client, root, server) = mock_icc_responses(vec![
            format!("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{front}"),
            "HTTP/1.1 302 Found\r\nLocation: /2028/call-papers\r\nConnection: close\r\n\r\n".into(),
            "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\nTopics".into(),
        ])
        .await;
        let mut source = quality_test_source("ICC", &root);
        source.edition = Some(2027);
        let mut remaining = SOURCE_LIMIT;
        let (_, page) =
            resolve_source_page(&client, source, "2026-12-30", None, &mut remaining).await;
        server.await.unwrap();
        assert!(page.status.starts_with("primary CFP unavailable"));
        assert!(page.html.is_empty());
    }

    #[test]
    fn many_workshop_rounds_cannot_hide_or_stand_in_for_the_main_deadline() {
        let source = quality_test_source("ICC", "https://icc2027.ieee-icc.org/cfp");
        let workshops = (1..=9)
            .map(|day| format!("<li>Workshop paper submission deadline: June {day}, 2027</li>"))
            .collect::<String>();
        let page = CfpPage {
            links: Vec::new(),
            status: "fetched".into(),
            url: source.url.clone(),
            html: format!(
                "<title>ICC 2027</title><li>Paper submission deadline: November 9, 2026</li>{workshops}"
            ),
        };
        let evidence = source_evidence(&source, &page.html, "2026-12-30");
        assert_eq!(
            inferred_deadline_from_signals(&evidence.signals, "2026-12-30").as_deref(),
            Some("2026-11-09")
        );
        let confirms = |previous| confirms_edition(&source, &page, 2027, "2026-12-30", previous);
        assert!(confirms(Some("2025-11-09")));
        assert!(!confirms(Some("2026-11-09")));
    }

    #[test]
    fn a_struck_deadline_keeps_only_a_past_configured_date() {
        let html = "<li>Paper submission: <s>August 31, 2026</s></li>";
        for (configured, expected) in [("2026-08-31", Some("2026-08-31")), ("2027-08-31", None)] {
            let mut source = quality_test_source("ICC", "https://icc2027.ieee-icc.org/cfp");
            source.deadline = Some(configured.into());
            let evidence = source_evidence(&source, html, "2026-12-30");
            assert!(evidence.withdrawn);
            let item =
                item_from_source(source, "fetched".into(), evidence, "2026-12-30", None, None);
            assert_eq!(item.configured_deadline.as_deref(), expected);
            assert!(!item.deadline_verified);
        }
    }

    #[test]
    fn a_remark_after_the_label_keeps_the_round_but_revisions_do_not() {
        let html = "<table><tr><td>Paper submission</td><td>November 17, 2026</td></tr>\
            <tr><td>Paper submission (one-shot-revision papers from IMC’2026)</td><td>December 2, 2026</td></tr>\
            <tr><td>Paper submission (including invited papers to Replicability Track)</td><td>April 7, 2027</td></tr>\
            <tr><td>Paper submission (one-shot-revision papers from Cycle 1)</td><td>April 28, 2027</td></tr></table>";
        for (date, expected) in [("2026-11-20", "2027-04-07"), ("2027-04-08", "2027-04-07")] {
            assert_eq!(
                submission_date(html, date).as_deref(),
                Some(expected),
                "{date}"
            );
        }
    }

    #[test]
    fn artifact_and_workshop_rounds_are_not_conference_paper_deadlines() {
        let html = "<li>Artifact submission deadline: Monday, February 8, 2027</li>\
            <li>Paper Submission Deadline: 12 April 2027</li>\
            <li>Workshop Paper Submission Deadline: 28 June 2027</li>";
        for (kind, date, expected) in [
            ("Conference", "2026-12-30", "2027-04-12"),
            ("Conference", "2027-05-01", "2027-04-12"),
            ("Workshop", "2027-05-01", "2027-06-28"),
        ] {
            let mut source = quality_test_source("ICC", "https://icc2027.ieee-icc.org/cfp");
            source.venue_type = kind.into();
            let evidence = source_evidence(&source, html, date);
            assert_eq!(
                inferred_deadline_from_signals(&evidence.signals, date).as_deref(),
                Some(expected),
                "{kind} {date}"
            );
        }
    }

    #[test]
    fn only_workshop_labels_are_dropped_from_mixed_records() {
        let source = quality_test_source("ICC", "https://icc2027.ieee-icc.org/cfp");
        for (html, expected) in [
            (
                "<p>Workshop information is available separately. Main conference paper submission deadline: April 12, 2027</p>",
                Some("2027-04-12"),
            ),
            (
                "<li>June 28, 2027 Workshop Paper Submission Deadline</li>",
                None,
            ),
            (
                "<p>Paper submission deadline: April 12, 2027; Workshop paper submission deadline: March 1, 2027</p>",
                Some("2027-04-12"),
            ),
            (
                "<p>Workshops paper submission deadline: March 1, 2027. Full paper submission deadline: April 12, 2027</p>",
                Some("2027-04-12"),
            ),
            (
                "<li>Paper submission (workshop papers only): June 28, 2027</li>",
                None,
            ),
            (
                "<li>Paper submission deadline: <s>January 27, 2027</s></li><li>February 3, 2027 Notification</li>",
                None,
            ),
        ] {
            let evidence = source_evidence(&source, html, "2026-12-30");
            assert_eq!(
                inferred_deadline_from_signals(&evidence.signals, "2026-12-30").as_deref(),
                expected,
                "{html}"
            );
        }
    }

    #[tokio::test]
    async fn edition_attempt_and_original_page_share_one_budget() {
        let (client, root, server) =
            mock_icc_pages(vec![(200, "pending".into()), (200, "more".into())]).await;
        let source = quality_test_source("ICC", &root.replace("icc2027", "icc2026"));
        let mut remaining = 10;
        let (_, page) =
            resolve_source_page(&client, source, "2026-10-01", None, &mut remaining).await;
        server.await.unwrap();
        assert_eq!(page.status, OVERSIZED);
        assert!(page.html.is_empty());
    }

    #[tokio::test]
    async fn dated_catalogue_still_follows_the_live_cfp_and_uses_its_extension() {
        let source = quality_test_source(
            "ICC",
            "https://www.comsoc.org/conferences-events/ieee-international-conference-communications-2027",
        );
        let primary = include_str!("../tests/fixtures/cfp/icc2027-submission.html");
        let (client, root, server) = mock_icc_pages(vec![
            (200, "<title>IEEE ICC 2027</title><a href='/authors/call-workshop-papers'>Call for Workshop Papers</a><a href='/authors/call-symposium-papers'>Call for Symposium Papers</a>".to_string()),
            (200, primary.to_string()),
        ]).await;
        let catalogue = CfpPage {
            links: Vec::new(),
            status: "fetched".to_string(),
            url: source.url.clone(),
            html: format!(
                "<h1>IEEE ICC 2027</h1><p>Call for Technical Papers Deadline 2 October 2026</p><a href='{root}'>Visit the 2027 IEEE ICC Website!</a>"
            ),
        };
        assert_eq!(
            inferred_deadline_from_signals(
                &deadline_signals_from_text(&strip_html(&catalogue.html), "2026-10-01"),
                "2026-10-01"
            )
            .as_deref(),
            Some("2026-10-02")
        );
        let mut remaining = SOURCE_LIMIT;
        let page =
            resolve_primary_cfp_page(&client, &source, catalogue, "2026-10-01", &mut remaining)
                .await;
        server.abort();
        assert_eq!(page.status, "fetched");
        assert!(page.url.ends_with("/authors/call-symposium-papers"));
        let signals = deadline_signals_from_text(&strip_html(&page.html), "2026-10-01");
        assert_eq!(
            inferred_deadline_from_signals(&signals, "2026-10-01").as_deref(),
            Some("2026-10-16")
        );
    }

    #[tokio::test]
    async fn unavailable_primary_does_not_freshly_verify_the_old_catalogue_date() {
        let source = quality_test_source(
            "ICC",
            "https://www.comsoc.org/conferences-events/ieee-international-conference-communications-2027",
        );
        let (client, root, server) = mock_icc_pages(vec![(503, "Unavailable".to_string())]).await;
        let catalogue = CfpPage {
            links: Vec::new(),
            status: "fetched".to_string(),
            url: source.url.clone(),
            html: format!(
                "<h1>IEEE ICC 2027</h1><p>Call for Technical Papers Deadline 2 October 2026</p><a href='{root}'>Visit Website</a>"
            ),
        };
        let mut remaining = SOURCE_LIMIT;
        let page =
            resolve_primary_cfp_page(&client, &source, catalogue, "2026-10-15", &mut remaining)
                .await;
        server.abort();
        let signals = deadline_signals_from_text(&strip_html(&page.html), "2026-10-15");
        let item = item_from_source(source, page.status, signals, "2026-10-15", None, None);
        assert!(!item.deadline_verified);
        assert!(item.last_verified_at.is_none());
        assert!(item.configured_deadline.is_none());
    }

    #[tokio::test]
    async fn confirmed_primary_is_reused_in_the_same_edition_and_never_reverts_to_catalogue() {
        let mut source = quality_test_source(
            "ICC",
            "https://www.comsoc.org/conferences-events/ieee-international-conference-communications-2027",
        );
        source.edition = Some(2027);
        let (client, root, server) = mock_icc_pages(vec![(503, "Unavailable".to_string())]).await;
        let mut previous =
            quality_test_item("ICC", &format!("{root}authors/call-symposium-papers"));
        previous.edition = Some(2027);
        previous.configured_deadline = Some("2026-10-16".to_string());
        previous.deadline_verified = true;
        previous.last_verified_at = Some(timestamp(now_utc() - time::Duration::days(1)));
        previous.deadline_signals = vec!["Paper Submission Deadline 16 October 2026".to_string()];
        previous.public_note = "RetiredAnnotation".into();
        source.public_note = "CurrentAnnotation".into();
        let mut remaining = SOURCE_LIMIT;
        let (source, page) = resolve_source_page(
            &client,
            source,
            "2026-10-15",
            Some(&previous),
            &mut remaining,
        )
        .await;
        assert_eq!(source.public_note, "CurrentAnnotation");
        server.abort();
        assert_eq!(source.url, previous.url);
        let item = item_from_source(
            source,
            page.status,
            vec![],
            "2026-10-15",
            Some(&previous),
            None,
        );
        assert_eq!(item.configured_deadline.as_deref(), Some("2026-10-16"));
        assert_eq!(item.last_verified_at, previous.last_verified_at);
        assert!(deadline_label(&item).contains("cached"));
    }

    #[test]
    fn withdrawn_dates_and_wrong_edition_or_workshop_links_are_not_primary() {
        for tag in ["del", "s", "strike"] {
            let html = format!(
                "<p>Paper submission deadline: <{tag}>2 October 2026</{tag}> 16 October 2026</p>"
            );
            let signals = deadline_signals_from_text(&strip_html(&html), "2026-10-01");
            assert_eq!(
                inferred_deadline_from_signals(&signals, "2026-10-01").as_deref(),
                Some("2026-10-16")
            );
        }
        let mut source = quality_test_source("ICC", "https://icc2027.ieee-icc.org/");
        source.edition = Some(2027);
        let page = CfpPage { links: Vec::new(), status: "fetched".to_string(), url: source.url.clone(), html:
            "<a href='https://icc2026.ieee-icc.org/authors/call-papers'>Call for Papers</a><a href='/authors/call-workshop-papers'>Call for Workshop Papers</a><a href='https://evil.example/cfp'>Call for Papers</a><a href='/authors/call-symposium-papers'>Call for Symposium Papers</a>".to_string()};
        assert_eq!(
            official_cfp_link(&source, &page).as_deref(),
            Some("https://icc2027.ieee-icc.org/authors/call-symposium-papers")
        );
    }

    #[test]
    fn venue_cells_are_compact_expandable_and_escape_untrusted_titles() {
        let mut item = quality_test_item("ICC", "https://icc2027.ieee-icc.org/cfp");
        item.title = "IEEE International Conference on Communications".to_string();
        item.edition = Some(2027);
        let cell = venue_cell(&item);
        assert!(cell.contains("class=\"cfp-venue-name\">ICC 2027</span>"));
        assert!(
            !cell
                .split("</summary>")
                .next()
                .unwrap()
                .contains(&item.title)
        );
        assert!(cell.contains(&item.title));
        assert!(venue_label(&item).starts_with(&item.title));
        item.acronym = "IEEE JSAC CFP".to_string();
        item.venue_type = "Journal special issue".to_string();
        item.edition = None;
        item.title = "IEEE Journal — <img src=x onerror=alert(1)> A | B".to_string();
        let cell = venue_cell(&item);
        assert!(cell.contains(">IEEE JSAC</span>"));
        assert!(!cell.contains("<img"));
        assert!(cell.contains("&lt;img"));
        assert!(cell.contains("&#124;"));
        let mut markdown = String::new();
        render_watchlist_table(&mut markdown, &[&item]);
        let mut html = String::new();
        pulldown_cmark::html::push_html(
            &mut html,
            pulldown_cmark::Parser::new_ext(&markdown, pulldown_cmark::Options::ENABLE_TABLES),
        );
        assert_eq!(html.matches("<td>").count(), 6);
        assert!(markdown.contains("| Venue | Deadline | Field | Dates | Location | Link |"));
    }

    #[test]
    fn preview_prioritizes_confirmed_calls_over_earlier_unverified_dates() {
        let mut uncertain = quality_test_item("UNCERTAIN", "https://www.ieee.org/cfp/uncertain");
        uncertain.days_until_deadline = Some(0);
        let mut confirmed = quality_test_item("CONFIRMED", "https://www.ieee.org/cfp/confirmed");
        confirmed.days_until_deadline = Some(15);
        confirmed.deadline_verified = true;
        let mut expired = quality_test_item("EXPIRED", "https://www.ieee.org/cfp/expired");
        expired.days_until_deadline = Some(-30);
        let mut output = String::new();
        render_type_preview(
            &mut output,
            "Journal calls",
            vec![&expired, &uncertain, &confirmed],
        );
        assert!(!output.contains("EXPIRED"));
        assert!(output.find("CONFIRMED").unwrap() < output.find("UNCERTAIN").unwrap());
    }

    #[test]
    fn camera_ready_abstract_and_event_dates_never_become_paper_deadlines() {
        for tail in [
            "Paper submission deadline",
            "Paper submission deadline: TBD",
        ] {
            let signal = format!("Abstract registration: November 10, 2026 {tail}");
            assert!(candidate_deadline_dates_from_signal(&signal).is_empty());
        }
        for (html, expected) in [
            (
                include_str!("../tests/fixtures/cfp/sp2027-submission-cycles.html"),
                Some("2026-11-17"),
            ),
            (
                include_str!("../tests/fixtures/cfp/sensys2027-submission.html"),
                Some("2026-11-05"),
            ),
            (
                include_str!("../tests/fixtures/cfp/mobihoc-closed-workshop.html"),
                None,
            ),
        ] {
            let signals = deadline_signals_from_text(&strip_html(html), "2026-10-15");
            assert_eq!(
                inferred_deadline_from_signals(&signals, "2026-10-15").as_deref(),
                expected
            );
        }
        let html = "<span>Paper submission deadline: 16 October 2026</span><s>2 October 2026</s>";
        assert_eq!(
            inferred_deadline_from_signals(
                &deadline_signals_from_text(&strip_html(html), "2026-10-01"),
                "2026-10-01"
            )
            .as_deref(),
            Some("2026-10-16")
        );
    }

    #[test]
    fn disproved_cached_dates_are_invalidated_instead_of_preserved() {
        let mut previous = quality_test_item(
            "MobiHoc AI-RAN",
            "https://www.sigmobile.org/mobihoc/2026/workshop-ai-ran.html",
        );
        previous.configured_deadline = Some("2026-11-26".to_string());
        previous.deadline_verified = true;
        previous.last_verified_at = Some(generated_at_utc());
        previous.deadline_signals = vec!["Workshop Paper Submission Deadline Workshop Paper Acceptance Notification Workshop Paper Camera-Ready Deadline November 26, 2026 Workshop Event Date".to_string()];
        assert!(!has_dated_submission_evidence(&previous));
        let source = quality_test_source("MobiHoc AI-RAN", &previous.url);
        let item = item_from_source(
            source,
            UNDATED.to_string(),
            vec![],
            "2026-10-15",
            Some(&previous),
            None,
        );
        assert!(!item.deadline_verified);
        assert!(item.configured_deadline.is_none());
        let mut issue = test_issue("2026-10-15");
        issue.items[0].deadline_signals =
            vec!["Camera-ready deadline: October 30, 2026".to_string()];
        assert!(validate_issue(&issue).is_err());
    }

    #[test]
    fn regression_nested_extensions_do_not_restore_superseded_child_dates() {
        for html in [
            "<div class='paragraph--type--cfp-date'><p>Paper submission deadline: 16 October 2026</p><p>Extended deadline: 30 October 2026</p></div>",
            "<ul><li><p>Paper submission deadline: 16 October 2026</p><p>Extended to 30 October 2026</p></li></ul>",
            "<table><tr><td><p>Paper submission deadline: 16 October 2026</p><p>Extended deadline: 30 October 2026</p></td></tr></table>",
        ] {
            for issue_date in ["2026-10-01", "2026-10-17"] {
                let signals = deadline_signals_from_html(html, issue_date);
                assert_eq!(
                    inferred_deadline_from_signals(&signals, issue_date).as_deref(),
                    Some("2026-10-30"),
                    "{signals:?}"
                );
                assert!(
                    signals
                        .iter()
                        .flat_map(|signal| candidate_deadline_dates_from_signal(signal))
                        .all(|date| date.to_string() != "2026-10-16")
                );
            }
        }
    }

    #[test]
    fn extensions_do_not_override_a_nearer_independent_call() {
        let html = "<ul><li>Paper submission deadline: 16 October 2026</li><li>Paper submission deadline: 30 October 2026</li></ul>";
        let signals = deadline_signals_from_html(html, "2026-10-01");
        assert_eq!(
            inferred_deadline_from_signals(&signals, "2026-10-01").as_deref(),
            Some("2026-10-16")
        );
        let html = "<ul><li><p>Paper submission deadline: 2 October 2026</p><p>Extended deadline: 30 October 2026</p></li><li>Paper submission deadline: 20 October 2026</li></ul>";
        let signals = deadline_signals_from_html(html, "2026-10-01");
        assert_eq!(
            inferred_deadline_from_signals(&signals, "2026-10-01").as_deref(),
            Some("2026-10-20")
        );
    }

    #[test]
    fn regression_nested_schedule_records_keep_complete_label_date_pairs() {
        for html in [
            "<table><tr><td><p>Paper submission deadline</p></td><td><p>30 October 2026</p></td></tr><tr><td>Paper submission deadline</td><td>1 December 2026</td></tr></table>",
            "<ul><li><p>Paper submission deadline</p><p>30 October 2026</p></li><li>Paper submission deadline 1 December 2026</li></ul>",
            "<div class='paragraph--type--cfp-date'><p>Paper Submission Deadline</p><p>30 October 2026</p></div><p>Paper submission deadline 1 December 2026</p>",
        ] {
            let signals = deadline_signals_from_html(html, "2026-10-17");
            assert_eq!(
                inferred_deadline_from_signals(&signals, "2026-10-17").as_deref(),
                Some("2026-10-30"),
                "{signals:?}"
            );
        }
        let html = "<ul><li><ul><li><p>Workshop proposal deadline 25 January 2027</p></li><li><p>Regular Paper Submission 1 February 2027</p></li></ul></li></ul>";
        let signals = deadline_signals_from_html(html, "2026-10-17");
        assert_eq!(
            inferred_deadline_from_signals(&signals, "2026-10-17").as_deref(),
            Some("2027-02-01")
        );
        let signals = deadline_signals_from_html(
            "<table><tr><td><p>Paper submission deadline 30 October 2026</p></td></tr></table>",
            "2026-10-17",
        );
        assert_eq!(signals.len(), 1);
    }

    #[tokio::test]
    async fn regression_expired_cache_keeps_discovered_edition_across_repeated_failures() {
        let (client, root, server) = mock_icc_pages(vec![(503, "Unavailable".into()); 2]).await;
        let mut resolved = quality_test_source("ICC", &format!("{root}cfp"));
        resolved.edition = Some(2027);
        let mut original = item_from_source(
            resolved.clone(),
            "fetched".into(),
            vec!["Paper submission deadline: October 30, 2026".into()],
            "2026-10-17",
            None,
            None,
        );
        original.last_verified_at = Some(timestamp(now_utc() - time::Duration::days(8)));
        let mut previous = item_from_source(
            resolved.clone(),
            "fetch failed".into(),
            vec![],
            "2026-10-17",
            Some(&original),
            None,
        );
        assert!(!previous.deadline_verified);
        assert_eq!(previous.configured_deadline, original.configured_deadline);
        let mut configured = resolved;
        configured.url = configured.url.replace("icc2027", "icc2026");
        configured.edition = Some(2026);
        configured.public_note = "Retired edition details".into();
        for _ in 0..2 {
            let mut remaining = SOURCE_LIMIT;
            let (source, page) = resolve_source_page(
                &client,
                configured.clone(),
                "2026-10-17",
                Some(&previous),
                &mut remaining,
            )
            .await;
            assert!(source.public_note.contains("Official ICC 2027"));
            assert!(!source.public_note.contains("Retired edition details"));
            previous = item_from_source(
                source,
                page.status,
                vec![],
                "2026-10-17",
                Some(&previous),
                None,
            );
        }
        server.abort();
        assert_eq!(previous.edition, Some(2027));
        assert_eq!(previous.url, original.url);
        assert_eq!(previous.configured_deadline, original.configured_deadline);
        assert_eq!(previous.evidence_url, original.evidence_url);
        assert_eq!(previous.last_verified_at, original.last_verified_at);
        assert!(!previous.deadline_verified);
        assert!(deadline_label(&previous).contains("stale"));
    }

    #[tokio::test]
    async fn resolved_editions_are_not_reused_for_another_venue_or_call_type() {
        for (acronym, venue_type) in [("OTHER", "Conference"), ("ICC", "Workshop")] {
            let (client, root, server) = mock_icc_pages(vec![(503, "Unavailable".into()); 2]).await;
            let old_url = format!("{}cfp", root.replace("icc2027", "icc2026"));
            let source = quality_test_source("ICC", &old_url);
            let mut previous = quality_test_item(acronym, &format!("{root}cfp"));
            previous.edition = Some(2027);
            previous.venue_type = venue_type.to_string();
            let mut remaining = SOURCE_LIMIT;
            let (resolved, _) = resolve_source_page(
                &client,
                source,
                "2026-10-17",
                Some(&previous),
                &mut remaining,
            )
            .await;
            server.abort();
            assert_eq!(resolved.edition, Some(2026));
            assert_eq!(resolved.url, old_url);
        }
    }

    #[test]
    fn regression_fetch_coverage_accepts_the_exact_twenty_point_boundary() {
        let mut previous = test_issue("2026-10-17");
        previous.source_count = 50;
        previous.fetched_count = 45;
        let mut current = previous.clone();
        current.fetched_count = 35;
        assert!(validate_fetch_coverage(&current, Some(&previous)).is_ok());
        current.fetched_count = 34;
        assert!(validate_fetch_coverage(&current, Some(&previous)).is_err());
        current.fetched_count = 36;
        assert!(validate_fetch_coverage(&current, Some(&previous)).is_ok());
        previous.source_count = 100;
        previous.fetched_count = 90;
        current.fetched_count = 35;
        assert!(validate_fetch_coverage(&current, Some(&previous)).is_ok());
        previous.fetched_count = 80;
        current.fetched_count = 30;
        assert!(validate_fetch_coverage(&current, Some(&previous)).is_ok());
        current.fetched_count = 29;
        assert!(validate_fetch_coverage(&current, None).is_err());
    }

    #[test]
    fn schedule_blocks_keep_proposals_abstracts_and_paper_dates_separate() {
        for (html, expected) in [
            (
                include_str!("../tests/fixtures/cfp/vtc2027-fall-dates.html"),
                "2027-02-01",
            ),
            (
                include_str!("../tests/fixtures/cfp/iclr2027-dates.html"),
                "2026-09-25",
            ),
            (
                include_str!("../tests/fixtures/cfp/icc2027-firm-extension.html"),
                "2026-10-30",
            ),
            (
                include_str!("../tests/fixtures/cfp/sp2027-submission-cycles.html"),
                "2026-11-17",
            ),
        ] {
            let signals = deadline_signals_from_html(html, "2026-10-17");
            assert_eq!(
                inferred_deadline_from_signals(&signals, "2026-10-17").as_deref(),
                Some(expected)
            );
        }
        let page = CfpPage {
            links: Vec::new(),
            status: "fetched".into(),
            url: "https://iclr.cc/Conferences/2027/CallForPapers".into(),
            html: include_str!("../tests/fixtures/cfp/iclr2027-dates.html").into(),
        };
        assert!(confirms_edition(
            &quality_test_source("ICC", "https://icc2027.ieee-icc.org/cfp"),
            &page,
            2027,
            "2026-10-17",
            Some("2025-09-24")
        ));
        let signals = deadline_signals_from_html(
            include_str!("../tests/fixtures/cfp/mobihoc-closed-workshop.html"),
            "2026-10-17",
        );
        assert_eq!(inferred_deadline_from_signals(&signals, "2026-10-17"), None);
    }

    #[test]
    fn final_camera_ready_labels_are_not_submission_deadlines() {
        for html in [
            "<p>Camera-Ready Papers Due 29 April 2026 FINAL DEADLINE</p>",
            "<p>Final paper submission deadline: 15 July 2026</p>",
        ] {
            assert!(deadline_signals_from_html(html, "2026-01-01").is_empty());
        }
    }

    #[test]
    fn journal_table_extensions_prefer_the_new_date_not_the_first_date() {
        let source = quality_test_source(
            "JSAC",
            "https://www.comsoc.org/publications/journals/ieee-jsac/cfp",
        );
        let calls = journal_calls_from_html(
            &source,
            "<table><tr><th>Topic</th><th>Publication</th><th>Manuscript Submission Deadline</th></tr><tr><td><a href='/cfp/example'>Example</a></td><td>2027</td><td>2 October 2026 (extended to 30 October 2026)</td></tr></table>",
        );
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].deadline.as_deref(), Some("2026-10-30"));
    }

    #[test]
    fn cache_identity_ignores_official_url_changes_but_not_editions_or_tracks() {
        let mut source = quality_test_source("ICC", "https://icc2027.ieee-icc.org/authors");
        source.edition = Some(2027);
        let original = item_from_source(
            source.clone(),
            "fetched".into(),
            vec!["Paper submission deadline: October 30, 2026".into()],
            "2026-10-17",
            None,
            None,
        );
        source.url = "https://icc2027.ieee-icc.org/authors/call-symposium-papers".into();
        let cached = item_from_source(
            source.clone(),
            "fetch failed".into(),
            vec![],
            "2026-10-17",
            Some(&original),
            None,
        );
        assert!(cached.deadline_verified);
        assert_eq!(cached.configured_deadline, original.configured_deadline);
        assert_eq!(cached.evidence_url, original.url);
        assert_eq!(cached.last_verified_at, original.last_verified_at);
        source.edition = Some(2028);
        assert!(
            !item_from_source(
                source.clone(),
                "fetch failed".into(),
                vec![],
                "2026-10-17",
                Some(&original),
                None
            )
            .deadline_verified
        );
        source.edition = Some(2027);
        source.venue_type = "Workshop".into();
        assert!(
            !item_from_source(
                source.clone(),
                "fetch failed".into(),
                vec![],
                "2026-10-17",
                Some(&original),
                None
            )
            .deadline_verified
        );
        source.venue_type = "Conference".into();
        let mut old = original;
        old.last_verified_at = Some(timestamp(now_utc() - time::Duration::days(8)));
        let stale = item_from_source(
            source,
            "fetch failed".into(),
            vec![],
            "2026-10-17",
            Some(&old),
            None,
        );
        assert!(!stale.deadline_verified);
        assert_eq!(stale.configured_deadline, old.configured_deadline);
        assert_eq!(stale.last_verified_at, old.last_verified_at);
        assert!(deadline_label(&stale).contains("stale"));
    }

    #[test]
    fn validation_rejects_low_fetch_coverage_and_old_verified_evidence() {
        let mut issue = test_issue("2026-10-17");
        issue.fetched_count = 1;
        assert!(validate_issue(&issue).is_err());
        let previous = test_issue("2026-10-17");
        issue.fetched_count = 34;
        assert!(validate_issue(&issue).is_ok());
        assert!(validate_fetch_coverage(&issue, Some(&previous)).is_err());
        issue.fetched_count = 40;
        assert!(validate_fetch_coverage(&issue, Some(&previous)).is_ok());
        issue.fetched_count = issue.source_count;
        issue.items[0].last_verified_at = Some(timestamp(now_utc() - time::Duration::days(8)));
        assert!(validate_issue(&issue).is_err());
        issue.items[0].deadline_verified = false;
        issue.active_count = 0;
        assert!(validate_issue(&issue).is_ok());
        assert_eq!(render_ics(&issue).matches("BEGIN:VEVENT").count(), 0);
    }

    #[test]
    fn official_deadline_changes_override_config_and_survive_fetch_failures() {
        let mut source = quality_test_source("ICC", "https://icc2027.ieee-icc.org/cfp");
        source.deadline = Some("2026-10-02".to_string());
        let item = item_from_source(
            source.clone(),
            "fetched".to_string(),
            vec!["Paper submission deadline: October 30, 2026".to_string()],
            "2026-10-15",
            None,
            None,
        );
        assert_eq!(item.configured_deadline.as_deref(), Some("2026-10-30"));
        assert!(item.deadline_verified);
        let cached = item_from_source(
            source.clone(),
            "http 403 Forbidden".to_string(),
            vec![],
            "2026-10-16",
            Some(&item),
            None,
        );
        assert_eq!(cached.configured_deadline, item.configured_deadline);
        assert_eq!(cached.last_verified_at, item.last_verified_at);
        assert!(deadline_label(&cached).contains("cached"));
        let stale_lookup = item_from_source(
            source.clone(),
            "fetch failed".to_string(),
            vec!["Paper submission deadline: 2 October 2026".to_string()],
            "2026-10-15",
            Some(&item),
            Some("2026-10-02".to_string()),
        );
        assert_eq!(stale_lookup.configured_deadline, item.configured_deadline);
        assert_eq!(stale_lookup.last_verified_at, item.last_verified_at);
        assert_eq!(stale_lookup.deadline_signals, item.deadline_signals);
        let corrected_primary = item_from_source(
            source.clone(),
            "fetched".to_string(),
            vec!["Paper submission deadline: 2 October 2026".to_string()],
            "2026-10-15",
            Some(&item),
            Some("2026-10-02".to_string()),
        );
        assert_eq!(
            corrected_primary.configured_deadline.as_deref(),
            Some("2026-10-02")
        );
        let unverified = item_from_source(
            source,
            "http 403 Forbidden".to_string(),
            vec![],
            "2026-10-15",
            None,
            None,
        );
        assert!(!unverified.deadline_verified);
        assert!(deadline_label(&unverified).contains("unverified"));
    }

    #[test]
    fn journal_table_rows_keep_topic_dates_and_individual_links_together() {
        let source = quality_test_source(
            "JSAC",
            "https://www.comsoc.org/publications/journals/ieee-jsac/cfp",
        );
        let html = r#"<table><tr><th>Paper Topic</th><th>Publication Date</th><th>Manuscript Submission Deadline</th></tr>
            <tr><td><a href='/cfp/underwater'>Underwater</a></td><td>2028</td><td>31 March 2027</td></tr>
            <tr><td><a href='/cfp/antennas'>Movable Antennas</a></td><td>July 2027</td><td>30 October 2026</td></tr>
            <tr><td><a href='/cfp/closed'>Old call</a></td><td>2026</td><td>Closed</td></tr>
            <tr><td><a href='https://evil.example/cfp'>Fake</a></td><td>2027</td><td>1 November 2026</td></tr></table>"#;
        let calls = journal_calls_from_html(&source, html);
        assert_eq!(calls.len(), 2);
        assert!(
            calls
                .iter()
                .any(|call| call.title.contains("Movable Antennas")
                    && call.deadline.as_deref() == Some("2026-10-30")
                    && call.url.ends_with("/cfp/antennas"))
        );
        assert!(
            calls
                .iter()
                .any(|call| call.deadline.as_deref() == Some("2027-03-31"))
        );
    }

    #[test]
    fn journal_lists_extract_every_call_and_ignore_commented_out_ones() {
        let source = quality_test_source("IoT-J", "https://ieee-iotj.org/special-issues/");
        let html = r#"<ul><!-- <li><a href='/old.pdf'>Commented out</a> Submission Deadline: January 1, 2027</li> -->
            <li><a href='/graph.pdf'>Graph Learning</a><br>Submission Deadline: November 30th, 2026</li>
            <li><a href='/agents.pdf'>AI Agents</a><br>Submission Deadline: December 15th, 2026</li></ul>"#;
        let calls = journal_calls_from_html(&source, html);
        assert_eq!(calls.len(), 2);
        assert!(
            calls
                .iter()
                .any(|call| call.deadline.as_deref() == Some("2026-11-30"))
        );
        assert!(
            calls
                .iter()
                .any(|call| call.deadline.as_deref() == Some("2026-12-15"))
        );
    }

    fn test_issue(date: &str) -> CfpIssue {
        let mut items: Vec<CfpItem> = (0..48)
            .map(|index| {
                quality_test_item(
                    &format!("TEST{index}"),
                    &format!("https://www.ieee.org/cfp/{index}"),
                )
            })
            .collect();
        items[0].configured_deadline = Some("2026-10-30".to_string());
        items[0].days_until_deadline = days_until(date, "2026-10-30");
        items[0].deadline_status = deadline_status(items[0].days_until_deadline);
        items[0].deadline_verified = true;
        items[0].last_verified_at = Some(generated_at_utc());
        items[0].deadline_signals = vec!["Paper submission deadline: October 30, 2026".to_string()];
        items[0].fetch_status = "fetched".to_string();
        CfpIssue {
            generated_at: generated_at_utc(),
            issue_date: date.to_string(),
            source_count: 48,
            active_count: usize::from(items[0].days_until_deadline.is_some_and(|days| days >= 0)),
            conference_count: 48,
            workshop_count: 0,
            journal_count: 0,
            with_configured_deadline_count: 1,
            fetched_count: 48,
            tracks: (0..4).map(|index| (format!("Track {index}"), 12)).collect(),
            items,
        }
    }

    #[test]
    fn notes_require_public_opt_in_and_never_enter_the_ai_prompt() {
        let config = parse_config(
            br#"{"conferences":[{"title":"Signals","acronym":"SIG","track":"Networks",
                "url":"https://www.ieee.org/cfp","note":"LegacySentinel",
                "privateNote":"PrivateSentinel","publicNote":"PublicAnnotation"}]}"#,
        )
        .unwrap();
        let source = &config.conferences[0];
        let prompt = cfp_ai_prompt(source, "2026-10-15", "fetch failed");
        assert!(!prompt.contains("PublicAnnotation"));
        let mut snapshot = serde_json::to_value(test_issue("2026-10-15")).unwrap();
        let item = &mut snapshot["items"][0];
        item.as_object_mut().unwrap().remove("publicNote");
        item["note"] = json!("LegacySentinel");
        item["privateNote"] = json!("PrivateSentinel");
        let mut issue: CfpIssue = serde_json::from_value(snapshot).unwrap();
        assert!(issue.items[0].public_note.is_empty());
        let initial = render_ics(&issue).replace("\r\n ", "");
        assert!(!initial.contains("Note: "));
        issue.items[0].public_note.clone_from(&source.public_note);
        let calendar = render_ics(&issue).replace("\r\n ", "");
        assert_eq!(
            initial.lines().find(|line| line.starts_with("UID:")),
            calendar.lines().find(|line| line.starts_with("UID:"))
        );
        let serialized = serde_json::to_string(&issue).unwrap();
        assert!(serialized.contains(r#""publicNote":"PublicAnnotation""#));
        let markdown = render_markdown(&issue);
        let google = google_calendar_url(&issue.items[0]).unwrap();
        for text in [&calendar, &markdown, &google] {
            assert!(text.contains("PublicAnnotation"));
        }
        for text in [
            prompt,
            serde_json::to_string(source).unwrap(),
            initial,
            calendar,
            markdown,
            google,
            serialized,
            render_report(&issue),
        ] {
            assert!(!text.contains("LegacySentinel"));
            assert!(!text.contains("PrivateSentinel"));
        }
    }

    #[test]
    fn icc2027_firm_extension_updates_notes_and_calendar_without_date_overrides() {
        let source = quality_test_source(
            "ICC",
            "https://icc2027.ieee-icc.org/authors/call-symposium-papers",
        );
        assert!(source.deadline.is_none());
        let before = item_from_source(
            source.clone(),
            "fetched".to_string(),
            deadline_signals_from_text(
                &strip_html(include_str!(
                    "../tests/fixtures/cfp/icc2027-submission.html"
                )),
                "2026-10-15",
            ),
            "2026-10-15",
            None,
            None,
        );
        assert_eq!(before.configured_deadline.as_deref(), Some("2026-10-16"));
        let after = item_from_source(
            source.clone(),
            "fetched".to_string(),
            deadline_signals_from_text(
                &strip_html(include_str!(
                    "../tests/fixtures/cfp/icc2027-firm-extension.html"
                )),
                "2026-10-17",
            ),
            "2026-10-17",
            Some(&before),
            None,
        );
        assert_eq!(after.configured_deadline.as_deref(), Some("2026-10-30"));
        assert_eq!(after.days_until_deadline, Some(13));
        assert!(after.deadline_verified);
        assert!(
            after
                .deadline_signals
                .iter()
                .any(|signal| signal.contains("Firm Deadline"))
        );
        let cached = item_from_source(
            source,
            "fetch failed".to_string(),
            vec![],
            "2026-10-18",
            Some(&after),
            None,
        );
        assert_eq!(cached.configured_deadline, after.configured_deadline);
        assert_eq!(cached.last_verified_at, after.last_verified_at);
        assert!(deadline_label(&cached).contains("cached"));
        let mut old_issue = test_issue("2026-10-15");
        old_issue.items[0] = before;
        let old_calendar = render_ics(&old_issue).replace("\r\n ", "");
        let mut issue = test_issue("2026-10-17");
        issue.items[0] = after;
        let calendar = render_ics(&issue).replace("\r\n ", "");
        assert!(old_calendar.contains("DTSTART;VALUE=DATE:20261016"));
        assert!(calendar.contains("DTSTART;VALUE=DATE:20261030"));
        assert!(!calendar.contains("DTSTART;VALUE=DATE:20261016"));
        assert_eq!(calendar.matches("BEGIN:VEVENT").count(), 1);
        assert_eq!(
            old_calendar.lines().find(|line| line.starts_with("UID:")),
            calendar.lines().find(|line| line.starts_with("UID:"))
        );
        let markdown = render_markdown(&issue);
        assert!(
            markdown
                .lines()
                .any(|line| line.contains("data-cfp-deadline=\"2026-10-30\"")
                    && line.contains(">ICC</span>"))
        );
        assert!(!markdown.contains("2026-10-16"));
    }

    #[test]
    fn calendar_is_reproducible_and_uids_survive_deadline_extensions() {
        let mut issue = test_issue("2026-10-15");
        issue.items[0].title = "A, B; 연구".to_string();
        issue.items[0].location = "Washington, DC".to_string();
        let before = render_ics(&issue);
        assert_eq!(before, render_ics(&issue));
        assert_eq!(before.matches("BEGIN:VEVENT").count(), 1);
        assert!(before.contains("LOCATION:Washington\\, DC"));
        assert!(before.lines().all(|line| line.len() <= 75));
        issue.items[0].configured_deadline = Some("2026-11-01".to_string());
        issue.items[0].url = "https://www.ieee.org/cfp/new-official-page".to_string();
        issue.items[0].days_until_deadline = days_until("2026-10-15", "2026-11-01");
        let after = render_ics(&issue);
        let unfold = |calendar: &str| calendar.replace("\r\n ", "");
        let before = unfold(&before);
        let after = unfold(&after);
        assert_eq!(
            before.lines().find(|line| line.starts_with("UID:")),
            after.lines().find(|line| line.starts_with("UID:"))
        );
        issue.items[0].deadline_verified = false;
        assert_eq!(render_ics(&issue).matches("BEGIN:VEVENT").count(), 0);
    }

    #[test]
    fn snapshot_validation_rejects_stale_or_misleading_counts() {
        let mut issue = test_issue("2026-10-15");
        assert!(validate_issue(&issue).is_ok());
        issue.active_count += 1;
        assert!(validate_issue(&issue).is_err());
        issue.active_count -= 1;
        issue.conference_count -= 1;
        issue.workshop_count += 1;
        assert!(validate_issue(&issue).is_err());
        issue.conference_count += 1;
        issue.workshop_count -= 1;
        issue.generated_at = timestamp(now_utc() - time::Duration::hours(37));
        assert!(validate_issue(&issue).is_err());
    }
}
