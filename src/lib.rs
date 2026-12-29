use std::{
    collections::HashMap,
    ffi::OsStr,
    fs as std_fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use askama::Template;
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path as AxumPath, State},
    http::{StatusCode, header::CONTENT_TYPE},
    response::{Html, IntoResponse},
    routing::{get, post},
};
use cfp_radar::markup::{strip_xml_tags, xml_blocks, xml_tag};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use serde::{Deserialize, Serialize};
use serde_json::json;
use time::{Date, format_description::well_known::Rfc2822, macros::format_description};
use tokio::{fs, net::TcpListener};
use tower_http::{
    compression::CompressionLayer,
    services::{ServeDir, ServeFile},
};

pub mod cfp;
pub mod cv;
pub mod highlight;
pub mod math;
mod news_picks;
mod news_snapshot;
mod project_study;

pub type BlogResult<T> = Result<T, Box<dyn std::error::Error>>;
const PUBLIC_SITE_URL: &str = "https://mud-blog.pages.dev";
const HWP_FILM_URL: &str = "/projects/hwp-editor/film/";
const CFP_URL: &str = "/cfp/";
const ASSET_HASH_INPUTS: &[&str] = &[
    "static/media/mudskipper.svg",
    "src/style.css",
    "src/post-reader.css",
    "src/projects.css",
    "src/projects.mjs",
    "src/project-study.css",
    "src/project-actions.css",
    "src/liquid-chrome.css",
    "src/news-picks.css",
    "src/liquid-chrome.mjs",
    "src/ai-news-digest-system.mjs",
    "src/cfp-radar-system.mjs",
    "src/matter-design.mjs",
    "src/paseo-tools.mjs",
    "src/rusty-note.mjs",
    "src/site-chrome.mjs",
    "src/site-chrome-state.mjs",
    "src/site-chrome-effects.mjs",
    "src/pretext-stage.mjs",
    "src/v3-interactive-state.mjs",
    "src/safe-url.mjs",
    "cfp-radar/web/cfp-deadlines.mjs",
    "src/blog-lab.mjs",
    "src/news-search-snapshot.mjs",
    "src/blog-lab-machine.mjs",
    "src/web-vitals-rum.js",
];

fn fnv1a_64_update(mut hash: u64, bytes: &[u8]) -> u64 {
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub fn asset_version_for_paths(paths: &[&str]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for path in paths {
        hash = fnv1a_64_update(hash, path.as_bytes());
        hash = fnv1a_64_update(hash, &[0]);
        if let Ok(bytes) = std_fs::read(path) {
            hash = fnv1a_64_update(hash, &bytes);
        }
        hash = fnv1a_64_update(hash, &[0xff]);
    }
    format!("{:010x}", hash & 0x00ff_ffff_ffff)
}

pub fn asset_version() -> String {
    asset_version_for_paths(ASSET_HASH_INPUTS)
}
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TocEntry {
    pub level: u8,
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone)]
struct PostNavLink<'a> {
    title: &'a str,
    url: &'a str,
    date: &'a str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Post {
    pub title: String,
    pub slug: String,
    pub date: String,
    pub tags: Vec<String>,
    pub tags_label: String,
    pub primary_tag: String,
    pub accent: String,
    pub excerpt: String,
    pub body: String,
    pub html: String,
    pub url: String,
    pub folder: String,
    pub period: String,
    pub role: String,
    pub category: String,
    pub status: String,
    pub featured: bool,
    #[serde(skip)]
    pub has_project_preview: bool,
    pub themes: Vec<String>,
    pub themes_csv: String,
    pub stack: Vec<String>,
    pub repo: String,
    pub demo_url: String,
    pub demo_label: String,
    pub paper_url: String,
    pub logo: String,
    pub lang: String,
    pub reading_time_minutes: usize,
    pub toc: Vec<TocEntry>,
}

impl Post {
    fn owns_hwp_film(&self) -> bool {
        self.folder == "projects" && self.slug == "hwp-editor-public"
    }

    fn directory_category(&self) -> &str {
        match self.category.as_str() {
            "demo" => "Research",
            "project" => "Tools",
            "system" => "Automation",
            other => other,
        }
    }
}
#[derive(Debug, Clone)]
pub struct BuildResult {
    pub posts: Vec<Post>,
    pub files: Vec<String>,
}

#[derive(Serialize)]
struct ArchivePost<'a> {
    title: &'a str,
    date: &'a str,
    tags: &'a [String],
    primary_tag: &'a str,
    accent: &'a str,
    url: &'a str,
    folder: &'a str,
}

#[derive(Debug, Clone)]
struct NewsMonthGroup<'a> {
    month: String,
    label: String,
    posts: Vec<&'a Post>,
}

#[derive(Clone)]
struct AppState {
    posts: Arc<Vec<Post>>,
    archive_json: Arc<String>,
    search_client: reqwest::Client,
    news_snapshot: Option<Arc<news_snapshot::Snapshot>>,
    api_windows: Arc<Mutex<HashMap<&'static str, (Instant, u32)>>>,
}

#[derive(Debug, Deserialize)]
struct FocusedIssueRequest {
    date: Option<String>,
    keywords: Option<serde_json::Value>,
    keyword: Option<Vec<String>>,
    candidates: Option<Vec<serde_json::Value>>,
    sources: Option<Vec<serde_json::Value>>,
    limit: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct NewsSearchRequest {
    query: Option<String>,
    keywords: Option<String>,
    keyword: Option<String>,
    #[serde(rename = "queryMode")]
    query_mode: Option<String>,
    #[serde(rename = "searchMode")]
    search_mode: Option<String>,
    sources: Option<Vec<String>>,
    limit: Option<usize>,
}

#[derive(Debug, Clone, Serialize)]
struct LocalSearchQueryPlan {
    mode: String,
    #[serde(rename = "originalQuery")]
    original_query: String,
    #[serde(rename = "searchQuery")]
    search_query: String,
    keywords: Vec<String>,
    #[serde(rename = "usedGemma")]
    used_gemma: bool,
    #[serde(rename = "modelName", skip_serializing_if = "Option::is_none")]
    model_name: Option<String>,
    warning: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct LocalIssue {
    title: String,
    summary: String,
    markdown: String,
    bullets: Vec<String>,
}

time::serde::format_description!(issue_day, Date, "[year]-[month]-[day]");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CfpSnapshotSummary {
    #[serde(with = "issue_day")]
    issue_date: Date,
    active_count: usize,
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate<'a> {
    cv: &'a cv::CvData,
    featured_projects: Vec<&'a Post>,
    recent_writing: Vec<&'a Post>,
    command_index_json: String,
    cfp_snapshot: Option<CfpSnapshotSummary>,
    news_latest_title: String,
    news_latest_date: String,
    project_count: usize,
    archive_json: &'a str,
    person_json_ld: String,
    asset_v: String,
}
#[derive(Template)]
#[template(path = "projects.html")]
struct ProjectsTemplate<'a> {
    projects: Vec<&'a Post>,
    command_index_json: String,
    feature: Option<&'static project_study::Measurement>,
    asset_v: String,
}
#[derive(Template)]
#[template(path = "cv.html")]
struct CvTemplate<'a> {
    cv: &'a cv::CvData,
    command_index_json: String,
    archive_json: &'a str,
    person_json_ld: String,
    asset_v: String,
}
#[derive(Template)]
#[template(path = "writing.html")]
struct WritingTemplate<'a> {
    posts: Vec<&'a Post>,
    command_index_json: String,
    asset_v: String,
}
#[derive(Template)]
#[template(path = "post.html")]
struct PostTemplate<'a> {
    post: &'a Post,
    title_id: String,
    command_index_json: String,
    canonical_url: String,
    article_json_ld: String,
    prev_post: Option<PostNavLink<'a>>,
    next_post: Option<PostNavLink<'a>>,
    asset_v: String,
}

#[derive(Debug, Clone, Deserialize)]
struct NewsTrendSignal {
    #[serde(default)]
    title: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    source: String,
}

#[derive(Debug, Clone, Deserialize)]
struct NewsTrendCluster {
    #[serde(default)]
    label: String,
    #[serde(default)]
    burst_label: String,
    #[serde(default)]
    count: usize,
    #[serde(default)]
    fresh_count: usize,
    #[serde(default)]
    burst_ratio: f64,
    #[serde(default)]
    sources: Vec<String>,
    #[serde(default)]
    items: Vec<NewsTrendSignal>,
}

impl NewsTrendCluster {
    fn sources_label(&self) -> String {
        self.sources.join(" · ")
    }
}

#[derive(Debug, Clone, Deserialize)]
struct NewsSourceCountRow {
    #[serde(default)]
    label: String,
    #[serde(default)]
    value: usize,
}

#[derive(Debug, Clone)]
struct NewsTrendBar {
    label: String,
    count: usize,
    fresh: usize,
    meta: String,
    row_y: usize,
    bar_y: usize,
    total_w: String,
    fresh_w: String,
    color_var: &'static str,
}

#[derive(Debug, Clone)]
struct NewsSourceSlice {
    label: String,
    value: usize,
    pct: usize,
    dash: String,
    offset: String,
    legend_y: usize,
    color_var: &'static str,
    opacity: &'static str,
    shape: &'static str,
}

#[derive(Debug, Clone, Default)]
struct NewsVisualSummary {
    issue_date: String,
    total_signals: usize,
    total_fresh: usize,
    curated_count: usize,
    source_feed_count: usize,
    axis_mid: usize,
    axis_max: usize,
    bars: Vec<NewsTrendBar>,
    slices: Vec<NewsSourceSlice>,
}

impl NewsVisualSummary {
    fn has_charts(&self) -> bool {
        !self.bars.is_empty() || !self.slices.is_empty()
    }
}

#[derive(Template)]
#[template(path = "news.html")]
struct NewsTemplate<'a> {
    latest_issue: Vec<&'a Post>,
    recent_issues: Vec<&'a Post>,
    month_groups: Vec<NewsMonthGroup<'a>>,
    archive_post: Vec<&'a Post>,
    trends: Vec<NewsTrendCluster>,
    visual: NewsVisualSummary,
    issue_count: usize,
    /// Whether this is `/news/archive/` rather than the fallback at `/news/`.
    archive: bool,
    command_index_json: String,
    archive_json: &'a str,
    asset_v: String,
}
#[derive(Template)]
#[template(path = "news_picks.html")]
struct NewsPicksTemplate<'a> {
    issue: &'a news_picks::Issue,
    /// Whether this is `/news/` rather than the permanent page of the day.
    latest: bool,
    earlier: Vec<&'a news_picks::Issue>,
    command_index_json: String,
    archive_json: &'a str,
    asset_v: String,
}
#[derive(Template)]
#[template(path = "cfp.html")]
struct CfpTemplate<'a> {
    latest_issue: Vec<&'a Post>,
    command_index_json: String,
    archive_json: &'a str,
    asset_v: String,
}

#[derive(Template)]
#[template(path = "news_search.html")]
struct NewsSearchTemplate<'a> {
    command_index_json: String,
    archive_json: &'a str,
    asset_v: String,
}

#[derive(Template)]
#[template(path = "not_found.html")]
struct NotFoundTemplate {
    asset_v: String,
}
pub fn slugify(value: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;

    for ch in value.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() || ('가'..='힣').contains(&ch) {
            slug.push(ch);
            last_dash = false;
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
    }

    while slug.ends_with('-') {
        slug.pop();
    }

    if slug.is_empty() {
        "post".to_string()
    } else {
        slug
    }
}

fn parse_frontmatter(source: &str) -> (Vec<(String, String)>, String) {
    let normalized = source.replace("\r\n", "\n");
    let source = normalized.as_str();
    if !source.starts_with("---\n") {
        return (Vec::new(), source.to_string());
    }

    let Some(end) = source[4..].find("\n---") else {
        return (Vec::new(), source.to_string());
    };
    let frontmatter_end = 4 + end;
    let raw = source[4..frontmatter_end].trim();
    let body = source[frontmatter_end + 4..].trim_start().to_string();
    let lines = raw.lines().collect::<Vec<_>>();
    let mut pairs = Vec::new();
    let mut index = 0;

    while index < lines.len() {
        let line = lines[index];
        let Some((key, value)) = line.split_once(':') else {
            index += 1;
            continue;
        };
        let key = key.trim().to_string();
        let cleaned = value
            .trim()
            .trim_matches('"')
            .trim_matches('\'')
            .to_string();

        if cleaned.is_empty() {
            let mut list_items = Vec::new();
            let mut next = index + 1;
            while next < lines.len() && lines[next].starts_with(char::is_whitespace) {
                let trimmed = lines[next].trim();
                if let Some(item) = trimmed.strip_prefix("- ") {
                    list_items.push(item.trim().trim_matches('"').trim_matches('\'').to_string());
                }
                next += 1;
            }
            if !list_items.is_empty() {
                pairs.push((key, format!("[{}]", list_items.join(","))));
                index = next;
                continue;
            }
        }

        pairs.push((key, cleaned));
        index += 1;
    }

    (pairs, body)
}

fn frontmatter_value(entries: &[(String, String)], key: &str) -> Option<String> {
    entries.iter().find_map(|(candidate, value)| {
        if candidate == key {
            Some(value.clone())
        } else {
            None
        }
    })
}

fn frontmatter_list(entries: &[(String, String)], key: &str) -> Vec<String> {
    let Some(value) = frontmatter_value(entries, key) else {
        return Vec::new();
    };
    let trimmed = value.trim();
    if trimmed.starts_with('[') && trimmed.ends_with(']') {
        trimmed[1..trimmed.len() - 1]
            .split(',')
            .map(|item| item.trim().trim_matches('"').trim_matches('\'').to_string())
            .filter(|item| !item.is_empty())
            .collect()
    } else if trimmed.is_empty() {
        Vec::new()
    } else {
        vec![trimmed.to_string()]
    }
}

fn link_key(value: &str) -> String {
    slugify(value)
}

fn add_link_alias(link_index: &mut HashMap<String, String>, alias: &str, url: &str) {
    let key = link_key(alias);
    if !key.is_empty() {
        link_index.entry(key).or_insert_with(|| url.to_string());
    }
}

fn add_post_link_aliases(
    link_index: &mut HashMap<String, String>,
    aliases: Vec<String>,
    fallback_slug: &str,
    post: &Post,
) {
    add_link_alias(link_index, fallback_slug, &post.url);
    add_link_alias(link_index, &post.slug, &post.url);
    add_link_alias(link_index, &post.title, &post.url);
    for alias in aliases {
        add_link_alias(link_index, &alias, &post.url);
    }
    if post.folder == "about" {
        add_link_alias(link_index, "About_me", &post.url);
        add_link_alias(link_index, "about-me", &post.url);
    }
}

fn rewrite_wikilinks(markdown: &str, link_index: &HashMap<String, String>) -> String {
    let mut output = String::with_capacity(markdown.len());
    let mut rest = markdown;

    while let Some(start) = rest.find("[[") {
        output.push_str(&rest[..start]);
        let before = rest[..start].chars().next_back();
        let after_start = start + 2;
        let Some(end) = rest[after_start..].find("]]") else {
            output.push_str(&rest[start..]);
            return output;
        };
        let raw = &rest[after_start..after_start + end];
        if before == Some('!') {
            output.push_str("[[");
            output.push_str(raw);
            output.push_str("]]");
            rest = &rest[after_start + end + 2..];
            continue;
        }

        let (target, label) = raw.split_once('|').unwrap_or((raw, raw));
        let (note, heading) = target.split_once('#').unwrap_or((target, ""));
        let mut href = link_index
            .get(&link_key(note))
            .cloned()
            .unwrap_or_else(|| format!("/posts/{}/", slugify(note)));
        if !heading.trim().is_empty() {
            href.push('#');
            href.push_str(&slugify(heading));
        }
        output.push_str(&format!("[{}]({})", label.trim(), href));
        rest = &rest[after_start + end + 2..];
    }

    output.push_str(rest);
    output
}

fn resolve_legacy_note_href(href: &str, link_index: &HashMap<String, String>) -> String {
    let Some(rest) = href.strip_prefix("/notes/") else {
        return href.to_string();
    };
    let (path, suffix) = rest
        .find(['#', '?'])
        .map(|index| (&rest[..index], &rest[index..]))
        .unwrap_or((rest, ""));
    let Some(candidate) = path.trim_matches('/').rsplit('/').next() else {
        return href.to_string();
    };
    link_index
        .get(&link_key(candidate))
        .map(|url| format!("{url}{suffix}"))
        .unwrap_or_else(|| href.to_string())
}

fn rewrite_legacy_note_hrefs_for_quote(
    html: &str,
    quote: char,
    link_index: &HashMap<String, String>,
) -> String {
    let prefix = format!("href={quote}");
    let needle = format!("{prefix}/notes/");
    let mut output = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find(&needle) {
        output.push_str(&rest[..start]);
        output.push_str(&prefix);
        let href_start = start + prefix.len();
        let Some(end) = rest[href_start..].find(quote) else {
            output.push_str(&rest[start..]);
            return output;
        };
        let href = &rest[href_start..href_start + end];
        output.push_str(&resolve_legacy_note_href(href, link_index));
        output.push(quote);
        rest = &rest[href_start + end + quote.len_utf8()..];
    }
    output.push_str(rest);
    output
}

fn rewrite_legacy_note_hrefs(html: &str, link_index: &HashMap<String, String>) -> String {
    let html = rewrite_legacy_note_hrefs_for_quote(html, '"', link_index);
    rewrite_legacy_note_hrefs_for_quote(&html, '\'', link_index)
}

fn markdown_to_html(markdown: &str) -> String {
    markdown_to_html_with_links(markdown, &HashMap::new(), None).0
}

fn markdown_to_html_with_links(
    markdown: &str,
    link_index: &HashMap<String, String>,
    title_id: Option<&str>,
) -> (String, Vec<TocEntry>) {
    let markdown = rewrite_wikilinks(markdown, link_index);
    let mut output = String::new();
    let parser = Parser::new_ext(
        &markdown,
        Options::ENABLE_TABLES
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_HEADING_ATTRIBUTES
            | Options::ENABLE_MATH,
    );
    let raw_events: Vec<_> = parser.collect();
    let enhance = title_id.is_some();
    let mut toc = Vec::new();

    // Pass 1: unique heading IDs and TOC entries (non-CFP posts only).
    let mut heading_events = raw_events;
    if let Some(title_id) = title_id {
        let mut used: std::collections::HashSet<String> = heading_events
            .iter()
            .filter_map(|event| match event {
                Event::Start(Tag::Heading { id: Some(id), .. }) => Some(id.to_string()),
                _ => None,
            })
            .collect();
        used.insert(title_id.to_string());
        for index in 0..heading_events.len() {
            let (level, existing_id) = match &heading_events[index] {
                Event::Start(Tag::Heading { level, id, .. }) => {
                    (*level, id.as_ref().map(|s| s.to_string()))
                }
                _ => continue,
            };
            let title = heading_events[index + 1..]
                .iter()
                .take_while(|event| !matches!(event, Event::End(TagEnd::Heading(_))))
                .filter_map(|event| match event {
                    Event::Text(text) | Event::Code(text) | Event::InlineMath(text) => {
                        Some(text.as_ref())
                    }
                    Event::SoftBreak | Event::HardBreak => Some(" "),
                    _ => None,
                })
                .collect::<String>()
                .trim()
                .to_string();
            let assigned_id = if let Some(explicit) = existing_id {
                explicit
            } else {
                let base = slugify(&title);
                let mut id = base.clone();
                let mut suffix = 2;
                while !used.insert(id.clone()) {
                    id = format!("{base}-{suffix}");
                    suffix += 1;
                }
                if let Event::Start(Tag::Heading { id: slot, .. }) = &mut heading_events[index] {
                    *slot = Some(id.clone().into());
                }
                id
            };
            if matches!(level, HeadingLevel::H2 | HeadingLevel::H3) && !title.is_empty() {
                let lvl = if level == HeadingLevel::H2 { 2 } else { 3 };
                toc.push(TocEntry {
                    level: lvl,
                    id: assigned_id,
                    title,
                });
            }
        }
    }

    // Pass 2: transform math, fenced code blocks, and heading anchors.
    let mut transformed = Vec::with_capacity(heading_events.len() + 16);
    let mut idx = 0;
    let mut active_heading: Option<(HeadingLevel, String)> = None;
    while idx < heading_events.len() {
        match &heading_events[idx] {
            Event::Start(Tag::Heading {
                level,
                id: Some(id),
                ..
            }) if enhance && matches!(level, HeadingLevel::H2 | HeadingLevel::H3) => {
                active_heading = Some((*level, id.to_string()));
                transformed.push(heading_events[idx].clone());
                idx += 1;
            }
            Event::End(TagEnd::Heading(level)) if enhance => {
                if let Some((lvl, id)) = active_heading.take()
                    && lvl == *level
                {
                    transformed.push(Event::Html(
                        format!(
                            "<a class=\"heading-anchor\" href=\"#{id}\" aria-label=\"Link to section\"></a>"
                        )
                        .into(),
                    ));
                }
                transformed.push(heading_events[idx].clone());
                idx += 1;
            }
            Event::InlineMath(tex) => {
                transformed.push(Event::Html(math::render_math_html(tex, false).into()));
                idx += 1;
            }
            Event::DisplayMath(tex) => {
                transformed.push(Event::Html(math::render_math_html(tex, true).into()));
                idx += 1;
            }
            Event::Start(Tag::CodeBlock(kind)) if enhance => {
                let lang = match kind {
                    CodeBlockKind::Fenced(info) => info.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                idx += 1;
                let mut code_buf = String::new();
                while idx < heading_events.len() {
                    match &heading_events[idx] {
                        Event::End(TagEnd::CodeBlock) => {
                            idx += 1;
                            break;
                        }
                        Event::Text(text) => {
                            code_buf.push_str(text);
                            idx += 1;
                        }
                        _ => {
                            idx += 1;
                        }
                    }
                }
                transformed.push(Event::Html(
                    highlight::render_code_block(&code_buf, &lang).into(),
                ));
            }
            _ => {
                transformed.push(heading_events[idx].clone());
                idx += 1;
            }
        }
    }

    html::push_html(&mut output, transformed.into_iter());
    (rewrite_legacy_note_hrefs(&output, link_index), toc)
}

fn detect_post_lang(explicit: Option<String>, title: &str, body: &str) -> String {
    if let Some(lang) = explicit {
        let trimmed = lang.trim().to_ascii_lowercase();
        if !trimmed.is_empty() {
            return trimmed;
        }
    }
    let mut hangul = 0usize;
    let mut latin = 0usize;
    for ch in title.chars().chain(body.chars().take(600)) {
        if ('\u{AC00}'..='\u{D7A3}').contains(&ch) {
            hangul += 1;
        } else if ch.is_ascii_alphabetic() {
            latin += 1;
        }
    }
    if hangul >= 25 && hangul * 5 >= latin {
        "ko".to_string()
    } else {
        "en".to_string()
    }
}

fn estimate_reading_time_minutes(body: &str) -> usize {
    let mut latin_words = 0usize;
    let mut cjk_chars = 0usize;
    let mut in_word = false;
    for ch in body.chars() {
        if ('\u{AC00}'..='\u{D7A3}').contains(&ch) || ('\u{4E00}'..='\u{9FFF}').contains(&ch) {
            cjk_chars += 1;
            in_word = false;
        } else if ch.is_alphanumeric() {
            if !in_word {
                latin_words += 1;
                in_word = true;
            }
        } else {
            in_word = false;
        }
    }
    let units = latin_words + cjk_chars / 2;
    units.div_ceil(220).max(1)
}
fn excerpt_from_markdown(markdown: &str) -> String {
    let mut text = String::new();
    let mut in_code = false;

    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code || trimmed.starts_with('#') {
            continue;
        }
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(trimmed.trim_start_matches("- "));
    }

    let compact = text
        .replace(['*', '_', '`'], "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");

    if compact.chars().count() <= 180 {
        return compact;
    }

    let shortened = compact.chars().take(176).collect::<String>();
    format!("{}…", shortened.trim_end())
}

pub fn parse_markdown_post(source: &str, fallback_slug: &str) -> Post {
    let (frontmatter, body) = parse_frontmatter(source);
    let mut post = post_from_parts(frontmatter, body, fallback_slug);
    post.html = markdown_to_html(&post.body);
    post
}

fn post_from_parts(frontmatter: Vec<(String, String)>, body: String, fallback_slug: &str) -> Post {
    let title =
        frontmatter_value(&frontmatter, "title").unwrap_or_else(|| fallback_slug.to_string());
    let slug = frontmatter_value(&frontmatter, "slug").unwrap_or_else(|| slugify(fallback_slug));
    let date = frontmatter_value(&frontmatter, "date").unwrap_or_default();
    let tags = frontmatter_list(&frontmatter, "tags");
    let primary_tag = tags.first().cloned().unwrap_or_else(|| "note".to_string());
    let tags_label = if tags.is_empty() {
        "note".to_string()
    } else {
        tags.join(" / ")
    };
    let accent = frontmatter_value(&frontmatter, "accent").unwrap_or_else(|| "#A4BBFF".to_string());
    let excerpt = frontmatter_value(&frontmatter, "excerpt")
        .or_else(|| frontmatter_value(&frontmatter, "description"))
        .unwrap_or_else(|| excerpt_from_markdown(&body));
    let period = frontmatter_value(&frontmatter, "period").unwrap_or_default();
    let role = frontmatter_value(&frontmatter, "role").unwrap_or_default();
    let category = frontmatter_value(&frontmatter, "category")
        .map(|v| v.to_ascii_lowercase())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "project".to_string());
    let status = frontmatter_value(&frontmatter, "status").unwrap_or_default();
    let featured =
        frontmatter_value(&frontmatter, "featured").is_some_and(|v| v.eq_ignore_ascii_case("true"));
    let themes = frontmatter_list(&frontmatter, "themes");
    let themes_csv = themes.join(",");
    let stack = frontmatter_list(&frontmatter, "stack");
    let repo = frontmatter_value(&frontmatter, "repo").unwrap_or_default();
    let demo_url = frontmatter_value(&frontmatter, "demo_url").unwrap_or_default();
    let demo_label = frontmatter_value(&frontmatter, "demo_label").unwrap_or_default();
    let paper_url = frontmatter_value(&frontmatter, "paper_url").unwrap_or_default();
    let logo = frontmatter_value(&frontmatter, "logo").unwrap_or_default();
    let lang = detect_post_lang(frontmatter_value(&frontmatter, "lang"), &title, &body);
    let reading_time_minutes = estimate_reading_time_minutes(&body);

    Post {
        title,
        url: format!("/posts/{slug}/"),
        slug,
        date,
        tags,
        tags_label,
        primary_tag,
        accent,
        excerpt,
        body,
        html: String::new(),
        folder: "notes".to_string(),
        period,
        role,
        category,
        status,
        featured,
        has_project_preview: false,
        themes,
        themes_csv,
        stack,
        repo,
        demo_url,
        demo_label,
        paper_url,
        logo,
        lang,
        reading_time_minutes,
        toc: Vec::new(),
    }
}

fn collect_markdown_files(root: &Path, current: &Path, files: &mut Vec<PathBuf>) -> BlogResult<()> {
    for entry in std_fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            if path.file_name() == Some(OsStr::new("assets")) {
                continue;
            }
            collect_markdown_files(root, &path, files)?;
        } else if path.extension() == Some(OsStr::new("md")) {
            files.push(path.strip_prefix(root)?.to_path_buf());
        }
    }
    Ok(())
}

fn folder_for_relative_path(relative_path: &Path) -> String {
    relative_path
        .components()
        .next()
        .and_then(|component| component.as_os_str().to_str())
        .filter(|component| relative_path.components().count() > 1 && *component != "assets")
        .unwrap_or("notes")
        .to_string()
}

fn project_preview_exists(slug: &str) -> bool {
    !slug.is_empty()
        && slug
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        && ["", "-dark"].iter().all(|suffix| {
            Path::new("static/media/project-plates")
                .join(format!("{slug}{suffix}-preview.webp"))
                .is_file()
        })
}

pub async fn load_posts(posts_dir: impl AsRef<Path>) -> BlogResult<Vec<Post>> {
    let posts_dir = posts_dir.as_ref().to_path_buf();
    let mut files = Vec::new();
    collect_markdown_files(&posts_dir, &posts_dir, &mut files)?;

    files.sort();
    let mut posts = Vec::with_capacity(files.len());
    let mut link_index = HashMap::new();
    for relative_path in files {
        let path = posts_dir.join(&relative_path);
        let source = fs::read_to_string(&path).await?;
        let (frontmatter, body) = parse_frontmatter(&source);
        if frontmatter.iter().any(|(key, value)| {
            key == "publish"
                && value
                    .split('#')
                    .next()
                    .unwrap_or_default()
                    .trim_end()
                    .trim_matches(['\'', '"'])
                    .eq_ignore_ascii_case("false")
        }) {
            continue;
        }
        let fallback = relative_path
            .file_stem()
            .and_then(OsStr::to_str)
            .unwrap_or("post");
        let aliases = frontmatter_list(&frontmatter, "aliases");
        let mut post = post_from_parts(frontmatter, body, fallback);
        post.folder = folder_for_relative_path(&relative_path);
        if post.folder == "cfp" {
            post.url = CFP_URL.to_string();
        }
        post.has_project_preview = post.folder == "projects" && project_preview_exists(&post.slug);
        add_post_link_aliases(&mut link_index, aliases, fallback, &post);
        posts.push(post);
    }

    for post in &mut posts {
        let title_id = slugify(&post.title);
        let (rendered_html, toc) = markdown_to_html_with_links(
            &post.body,
            &link_index,
            (post.folder != "cfp").then_some(title_id.as_str()),
        );
        post.html = rendered_html;
        post.toc = toc;
        if post.folder == "projects"
            && matches!(post.slug.as_str(), "mwc26-ai-ran-beamforming" | "mudplot")
        {
            project_study::expand_article(&mut post.html)?;
        }
        if post.folder == "news" {
            post.html = demote_first_h1(&post.html);
        } else {
            post.html = strip_leading_h1_matching_title(&post.html, &post.title);
        }
    }
    posts.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.title.cmp(&b.title)));
    Ok(posts)
}

const ARCHIVE_RETENTION_DAYS: i64 = 7;

fn post_date(date: &str) -> Option<Date> {
    Date::parse(date.get(..10)?, format_description!("[year]-[month]-[day]")).ok()
}

fn archive_json(posts: &[Post]) -> BlogResult<String> {
    // Keep the source Markdown and rendered post pages indefinitely, but expose
    // only the most recent seven calendar days to the client-side archive/search
    // UI. Using the newest post as the reference makes builds reproducible and
    // still advances the retention window whenever new content is published.
    let newest_date = posts.iter().filter_map(|post| post_date(&post.date)).max();
    let cutoff = newest_date.map(|date| date - time::Duration::days(ARCHIVE_RETENTION_DAYS - 1));

    let archive = posts
        .iter()
        .filter(|post| {
            post_date(&post.date).is_some_and(|date| cutoff.is_none_or(|cutoff| date >= cutoff))
        })
        .map(|post| ArchivePost {
            title: &post.title,
            date: &post.date,
            tags: &post.tags,
            primary_tag: &post.primary_tag,
            accent: &post.accent,
            url: &post.url,
            folder: &post.folder,
        })
        .collect::<Vec<_>>();
    let json = serde_json::to_string(&archive)?;
    Ok(json.replace('<', "\\u003c"))
}

fn copy_dir_sync(source: &Path, destination: &Path) -> BlogResult<()> {
    if !source.exists() {
        return Ok(());
    }

    std_fs::create_dir_all(destination)?;
    for entry in std_fs::read_dir(source)? {
        let entry = entry?;
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());
        if source_path.is_dir() {
            copy_dir_sync(&source_path, &destination_path)?;
        } else {
            std_fs::copy(&source_path, &destination_path)?;
        }
    }
    Ok(())
}

fn minify_css(source: &str) -> String {
    let mut without_comments = String::with_capacity(source.len());
    let mut chars = source.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut previous = '\0';
            for candidate in chars.by_ref() {
                if previous == '*' && candidate == '/' {
                    break;
                }
                previous = candidate;
            }
        } else {
            without_comments.push(ch);
        }
    }

    let mut output = String::with_capacity(without_comments.len());
    let mut pending_space = false;
    for ch in without_comments.chars() {
        if ch.is_whitespace() {
            pending_space = true;
            continue;
        }
        // CSS math requires whitespace around binary + and -.
        if matches!(ch, '{' | '}' | ';' | ',' | '>' | '~' | '(' | ')') {
            while output.ends_with(' ') {
                output.pop();
            }
            output.push(ch);
            pending_space = false;
        } else {
            if pending_space
                && output
                    .chars()
                    .last()
                    .is_some_and(|last| !matches!(last, '{' | '}' | ':' | ';' | ',' | '('))
            {
                output.push(' ');
            }
            output.push(ch);
            pending_space = false;
        }
    }
    output.trim().replace(";}", "}").replace("0.", ".")
}

fn copy_js_dir_sync(source: &Path, destination: &Path) -> BlogResult<()> {
    if !source.exists() {
        return Ok(());
    }
    std_fs::create_dir_all(destination)?;
    for entry in std_fs::read_dir(source)? {
        let entry = entry?;
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());
        if source_path.is_dir() {
            copy_js_dir_sync(&source_path, &destination_path)?;
        } else if source_path
            .extension()
            .and_then(OsStr::to_str)
            .is_some_and(|ext| ext == "js" || ext == "mjs")
        {
            std_fs::copy(&source_path, &destination_path)?;
        }
    }
    Ok(())
}

fn writing_notes(posts: &[Post]) -> impl Iterator<Item = &Post> {
    posts
        .iter()
        .filter(|post| matches!(post.folder.as_str(), "blog" | "papers") && post.slug != "home")
}

fn home_index_posts(posts: &[Post]) -> Vec<Post> {
    posts
        .iter()
        .filter(|post| post.folder != "news")
        .cloned()
        .collect()
}

fn load_cfp_snapshot_summary() -> Option<CfpSnapshotSummary> {
    let data = std_fs::read("static/cfp/data/latest.json")
        .or_else(|_| std_fs::read("data/cfp/latest.json"))
        .ok()?;
    serde_json::from_slice(&data).ok()
}

fn build_command_index_json(cv: &cv::CvData, posts: &[Post]) -> BlogResult<String> {
    let mut items = vec![
        json!({"label": "Home", "section": "Page", "url": "/", "shortcut": "h"}),
        json!({"label": "Projects & Demonstrations", "section": "Page", "url": "/projects/", "shortcut": "p"}),
        json!({"label": "Curriculum Vitae (CV)", "section": "Page", "url": "/cv/", "shortcut": "c"}),
        json!({"label": "Writing & Notes Archive", "section": "Page", "url": "/writing/", "shortcut": "w"}),
        json!({"label": "Call for Papers (CFP)", "section": "Automation", "url": "/cfp/", "shortcut": "r"}),
        json!({"label": "AI News Digest", "section": "Automation", "url": "/news/", "shortcut": "n"}),
        json!({"label": "Interactive News Search", "section": "Automation", "url": "/news/search/", "shortcut": ""}),
    ];
    if cv.profile.has_pdf {
        items.push(json!({
            "label": "Download CV (LaTeX PDF)",
            "section": "CV",
            "url": cv.profile.pdf_url,
            "shortcut": ""
        }));
    }
    for pub_item in &cv.publications {
        items.push(json!({
            "label": pub_item.title,
            "section": format!("Paper · {}", pub_item.venue_short),
            "url": format!("/cv/#{}", pub_item.anchor_id),
            "shortcut": ""
        }));
    }
    for post in posts
        .iter()
        .filter(|p| !matches!(p.folder.as_str(), "news" | "cfp"))
        .take(24)
    {
        items.push(json!({
            "label": post.title,
            "section": post.folder,
            "url": post.url,
            "shortcut": ""
        }));
    }
    let json = serde_json::to_string(&items)?;
    Ok(json.replace('<', "\\u003c"))
}

fn strip_leading_h1_matching_title(html: &str, title: &str) -> String {
    let trimmed = html.trim_start();
    if !trimmed.starts_with("<h1") {
        return html.to_string();
    }
    let Some(open_end) = trimmed.find('>') else {
        return html.to_string();
    };
    let Some(close_relative) = trimmed[open_end..].find("</h1>") else {
        return html.to_string();
    };
    let close_start = open_end + close_relative;
    let close_end = close_start + "</h1>".len();
    let heading_text = trimmed[open_end + 1..close_start].replace(['\n', '\r'], " ");
    let mut plain = String::with_capacity(heading_text.len());
    let mut inside_tag = false;
    for ch in heading_text.chars() {
        match ch {
            '<' => inside_tag = true,
            '>' => inside_tag = false,
            _ if !inside_tag => plain.push(ch),
            _ => {}
        }
    }
    if plain.trim() != title.trim() {
        return html.to_string();
    }
    trimmed[close_end..].trim_start().to_string()
}

fn demote_first_h1(html: &str) -> String {
    let Some(start) = html.find("<h1") else {
        return html.to_string();
    };
    let Some(open_end_relative) = html[start..].find('>') else {
        return html.to_string();
    };
    let open_end = start + open_end_relative;
    let Some(close_relative) = html[open_end..].find("</h1>") else {
        return html.to_string();
    };
    let close_start = open_end + close_relative;
    let close_end = close_start + "</h1>".len();

    let mut output = String::with_capacity(html.len());
    output.push_str(&html[..start]);
    output.push_str("<h2");
    output.push_str(&html[start + "<h1".len()..open_end + 1]);
    output.push_str(&html[open_end + 1..close_start]);
    output.push_str("</h2>");
    output.push_str(&html[close_end..]);
    output
}

fn news_month_label(month: &str) -> String {
    let Some((year, number)) = month.split_once('-') else {
        return month.to_string();
    };
    let name = match number {
        "01" => "January",
        "02" => "February",
        "03" => "March",
        "04" => "April",
        "05" => "May",
        "06" => "June",
        "07" => "July",
        "08" => "August",
        "09" => "September",
        "10" => "October",
        "11" => "November",
        "12" => "December",
        _ => return month.to_string(),
    };
    format!("{name} {year}")
}

fn news_month_groups<'a>(posts: &[&'a Post]) -> Vec<NewsMonthGroup<'a>> {
    let mut groups: Vec<NewsMonthGroup<'a>> = Vec::new();
    for post in posts {
        let month = post.date.chars().take(7).collect::<String>();
        if month.len() != 7 {
            continue;
        }
        if let Some(group) = groups.last_mut().filter(|group| group.month == month) {
            group.posts.push(*post);
        } else {
            groups.push(NewsMonthGroup {
                label: news_month_label(&month),
                month,
                posts: vec![*post],
            });
        }
    }
    groups
}

pub fn render_index_page(posts: &[Post]) -> BlogResult<String> {
    let cv = cv::load_cv_data("cv");
    let home_posts = home_index_posts(posts);
    let archive_json = archive_json(&home_posts)?;
    let all_projects = posts
        .iter()
        .filter(|post| post.folder == "projects")
        .collect::<Vec<_>>();
    let mut featured_projects = all_projects
        .iter()
        .copied()
        .filter(|post| post.featured)
        .collect::<Vec<_>>();
    if featured_projects.is_empty() {
        featured_projects = all_projects.iter().copied().take(4).collect();
    }
    let recent_writing = writing_notes(posts).take(5).collect();
    let latest_news = posts
        .iter()
        .find(|post| post.folder == "news" && post.title != "Daily AI News Archive");
    let news_picks = load_news_picks()?;
    let latest_picks = news_picks::current(&news_picks, newest_digest(posts));
    let command_index_json = build_command_index_json(&cv, posts)?;
    let person_json_ld = build_person_json_ld(&cv);

    Ok(IndexTemplate {
        cv: &cv,
        project_count: all_projects.len(),
        featured_projects,
        recent_writing,
        command_index_json,
        cfp_snapshot: load_cfp_snapshot_summary(),
        news_latest_title: latest_picks
            .map(news_picks::Issue::summary)
            .or_else(|| latest_news.map(|post| post.title.clone()))
            .unwrap_or_else(|| "Daily AI signal brief".to_string()),
        news_latest_date: latest_picks
            .map(|issue| issue.date.to_string())
            .or_else(|| latest_news.map(|post| post.date.clone()))
            .unwrap_or_else(|| "daily".to_string()),
        archive_json: &archive_json,
        person_json_ld,
        asset_v: asset_version(),
    }
    .render()?)
}

pub fn render_projects_page(posts: &[Post]) -> BlogResult<String> {
    let cv = cv::load_cv_data("cv");
    let projects = posts
        .iter()
        .filter(|post| post.folder == "projects")
        .collect::<Vec<_>>();
    let command_index_json = build_command_index_json(&cv, posts)?;
    let feature = project_study::featured_measurement(&projects)?;
    Ok(ProjectsTemplate {
        projects,
        command_index_json,
        feature,
        asset_v: asset_version(),
    }
    .render()?)
}

pub fn render_cv_page(posts: &[Post]) -> BlogResult<String> {
    let cv = cv::load_cv_data("cv");
    let home_posts = home_index_posts(posts);
    let archive_json = archive_json(&home_posts)?;
    let command_index_json = build_command_index_json(&cv, posts)?;
    let person_json_ld = build_person_json_ld(&cv);
    Ok(CvTemplate {
        cv: &cv,
        command_index_json,
        archive_json: &archive_json,
        person_json_ld,
        asset_v: asset_version(),
    }
    .render()?)
}

pub fn render_writing_page(posts: &[Post]) -> BlogResult<String> {
    let cv = cv::load_cv_data("cv");
    let command_index_json = build_command_index_json(&cv, posts)?;
    Ok(WritingTemplate {
        posts: writing_notes(posts).collect(),
        command_index_json,
        asset_v: asset_version(),
    }
    .render()?)
}

fn build_person_json_ld(cv: &cv::CvData) -> String {
    let value = json!({
        "@context": "https://schema.org",
        "@type": "Person",
        "name": cv.profile.full_name,
        "jobTitle": cv.profile.position,
        "url": format!("{PUBLIC_SITE_URL}/"),
        "affiliation": {
            "@type": "Organization",
            "name": "RAMO Laboratory, Yonsei University"
        },
        "sameAs": [
            format!("https://github.com/{}", cv.profile.github),
            format!("https://scholar.google.com/citations?user={}&hl=en", cv.profile.scholar_id),
            "https://www.linkedin.com/in/jinhyuk-kim-a97b42242/"
        ]
    });
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003c")
}

fn build_article_json_ld(post: &Post, canonical_url: &str) -> String {
    let value = json!({
        "@context": "https://schema.org",
        "@type": "TechArticle",
        "headline": post.title,
        "description": post.excerpt,
        "datePublished": post.date,
        "inLanguage": post.lang,
        "url": canonical_url,
        "image": format!("{PUBLIC_SITE_URL}/assets/media/og-card.png"),
        "keywords": post.tags,
        "author": {
            "@type": "Person",
            "name": "Jinhyuk Kim",
            "url": format!("{PUBLIC_SITE_URL}/")
        }
    });
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003c")
}

pub fn render_post_page(post: &Post, posts: &[Post]) -> BlogResult<String> {
    let cv = cv::load_cv_data("cv");
    let command_index_json = build_command_index_json(&cv, posts)?;
    let canonical_url = format!("{PUBLIC_SITE_URL}{}", post.url);
    let article_json_ld = build_article_json_ld(post, &canonical_url);

    let siblings: Vec<&Post> = if post.folder == "news" {
        posts
            .iter()
            .filter(|p| p.folder == "news" && p.slug != "news-digest-archive")
            .collect()
    } else {
        posts.iter().filter(|p| p.folder == post.folder).collect()
    };
    let pos = siblings.iter().position(|p| p.slug == post.slug);
    // Posts are sorted newest-first: index-1 is newer (next), index+1 is older (prev).
    let next_post = pos
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| siblings.get(i))
        .map(|p| PostNavLink {
            title: &p.title,
            url: &p.url,
            date: &p.date,
        });
    let prev_post = pos.and_then(|i| siblings.get(i + 1)).map(|p| PostNavLink {
        title: &p.title,
        url: &p.url,
        date: &p.date,
    });

    Ok(PostTemplate {
        post,
        title_id: slugify(&post.title),
        command_index_json,
        canonical_url,
        article_json_ld,
        prev_post,
        next_post,
        asset_v: asset_version(),
    }
    .render()?)
}

fn load_news_radar() -> (Vec<NewsTrendCluster>, NewsVisualSummary) {
    let Ok(raw) = std_fs::read_to_string("data/news/latest.json") else {
        return (Vec::new(), NewsVisualSummary::default());
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return (Vec::new(), NewsVisualSummary::default());
    };
    let trends: Vec<NewsTrendCluster> = value
        .get("trends")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|entry| serde_json::from_value::<NewsTrendCluster>(entry.clone()).ok())
                .filter(|cluster| !cluster.label.trim().is_empty())
                .map(|mut cluster| {
                    cluster.items.retain(|item| {
                        !item.title.trim().is_empty()
                            && (item.url.starts_with("https://") || item.url.starts_with("http://"))
                    });
                    cluster.items.truncate(2);
                    cluster
                })
                .take(4)
                .collect()
        })
        .unwrap_or_default();

    let source_rows: Vec<NewsSourceCountRow> = value
        .get("source_counts")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|entry| {
                    serde_json::from_value::<NewsSourceCountRow>(entry.clone()).ok()
                })
                .filter(|row| !row.label.trim().is_empty() && row.value > 0)
                .take(6)
                .collect()
        })
        .unwrap_or_default();

    let max_count = trends.iter().map(|t| t.count).max().unwrap_or(0);
    let axis_max = if max_count == 0 {
        10
    } else {
        max_count.div_ceil(10) * 10
    };
    let axis_mid = axis_max / 2;
    let width_per_match = 216.0 / axis_max as f64;
    let mut total_signals = 0_usize;
    let mut total_fresh = 0_usize;
    let mut bars = Vec::with_capacity(trends.len());
    for (idx, cluster) in trends.iter().enumerate() {
        let fresh = cluster.fresh_count.min(cluster.count);
        total_signals += cluster.count;
        total_fresh += fresh;
        let total_w = cluster.count as f64 * width_per_match;
        let fresh_w = fresh as f64 * width_per_match;
        let row_y = 50 + idx * 38;
        let feeds = cluster.sources.len();
        let meta = if cluster.burst_ratio > 0.0 {
            format!("{feeds} feeds · {:.1}×", cluster.burst_ratio)
        } else {
            format!("{feeds} feeds")
        };
        bars.push(NewsTrendBar {
            label: cluster.label.clone(),
            count: cluster.count,
            fresh,
            meta,
            row_y,
            bar_y: row_y - 10,
            total_w: format!("{total_w:.1}"),
            fresh_w: format!("{fresh_w:.1}"),
            color_var: if idx % 2 == 0 {
                "var(--accent)"
            } else {
                "var(--accent-2)"
            },
        });
    }

    let curated_count: usize = source_rows.iter().map(|r| r.value).sum();
    let circumference = 2.0 * std::f64::consts::PI * 44.0;
    let palette: [(&str, &str, &str); 6] = [
        ("var(--accent)", "1", "circle"),
        ("var(--accent-2)", "1", "square"),
        ("var(--accent)", "0.58", "diamond"),
        ("var(--accent-2)", "0.58", "triangle"),
        ("var(--ink)", "0.48", "ring"),
        ("var(--muted)", "0.62", "pill"),
    ];
    let mut slices = Vec::with_capacity(source_rows.len());
    let mut acc = 0.0_f64;
    let gap = if source_rows.len() > 1 { 2.0 } else { 0.0 };
    for (idx, row) in source_rows.iter().enumerate() {
        let share = if curated_count > 0 {
            row.value as f64 / curated_count as f64
        } else {
            0.0
        };
        let seg = share * circumference;
        let dash_len = (seg - gap).max(1.5);
        let (color_var, opacity, shape) = palette[idx % palette.len()];
        slices.push(NewsSourceSlice {
            label: row.label.clone(),
            value: row.value,
            pct: (share * 100.0).round() as usize,
            dash: format!("{dash_len:.1} {circumference:.1}"),
            offset: format!("{:.1}", -acc),
            legend_y: 26 + idx * 20,
            color_var,
            opacity,
            shape,
        });
        acc += seg;
    }

    let issue_date = value
        .get("issue_date")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let visual = NewsVisualSummary {
        issue_date,
        total_signals,
        total_fresh,
        curated_count,
        source_feed_count: source_rows.len(),
        axis_mid,
        axis_max,
        bars,
        slices,
    };
    (trends, visual)
}

fn load_news_picks() -> BlogResult<Vec<news_picks::Issue>> {
    news_picks::load(Path::new(news_picks::DIR))
}

fn newest_digest(posts: &[Post]) -> Option<Date> {
    posts
        .iter()
        .filter(|post| post.folder == "news" && post.title != "Daily AI News Archive")
        .filter_map(|post| post_date(&post.date))
        .max()
}

/// `/news/`: the latest picks, or the collected digest when there are none recent enough.
pub fn render_news_page(posts: &[Post]) -> BlogResult<String> {
    let issues = load_news_picks()?;
    match news_picks::current(&issues, newest_digest(posts)) {
        Some(issue) => render_news_picks(posts, &issues, issue, true),
        None => render_news_collection(posts, false),
    }
}

/// Every drawing on one page, for the browser tests and for looking at the parts.
pub fn render_news_figures(path: &Path) -> BlogResult<String> {
    let issue = news_picks::parse_unbounded(&std::fs::read_to_string(path)?)?;
    render_news_picks(&[], &[], &issue, false)
}

fn render_news_picks(
    posts: &[Post],
    issues: &[news_picks::Issue],
    issue: &news_picks::Issue,
    latest: bool,
) -> BlogResult<String> {
    let archive_json = archive_json(posts)?;
    Ok(NewsPicksTemplate {
        issue,
        latest,
        earlier: issues
            .iter()
            .filter(|other| other.date < issue.date)
            .take(7)
            .collect(),
        command_index_json: build_command_index_json(&cv::load_cv_data("cv"), posts)?,
        archive_json: &archive_json,
        asset_v: asset_version(),
    }
    .render()?)
}

fn render_news_collection(posts: &[Post], archive: bool) -> BlogResult<String> {
    let cv = cv::load_cv_data("cv");
    let archive_json = archive_json(posts)?;
    let command_index_json = build_command_index_json(&cv, posts)?;
    let archive_post = posts
        .iter()
        .filter(|post| post.folder == "news" && post.title == "Daily AI News Archive")
        .take(1)
        .collect::<Vec<_>>();
    let news_issues = posts
        .iter()
        .filter(|post| post.folder == "news" && post.title != "Daily AI News Archive")
        .collect::<Vec<_>>();
    let latest_issue = news_issues.iter().copied().take(1).collect::<Vec<_>>();
    let recent_issues = news_issues
        .iter()
        .copied()
        .skip(1)
        .take(7)
        .collect::<Vec<_>>();
    let month_groups = news_month_groups(&news_issues);
    let (trends, visual) = load_news_radar();
    Ok(NewsTemplate {
        latest_issue,
        recent_issues,
        month_groups,
        archive_post,
        trends,
        visual,
        issue_count: news_issues.len(),
        archive,
        command_index_json,
        archive_json: &archive_json,
        asset_v: asset_version(),
    }
    .render()?)
}

pub fn render_news_search_page(posts: &[Post]) -> BlogResult<String> {
    let cv = cv::load_cv_data("cv");
    let archive_json = archive_json(posts)?;
    let command_index_json = build_command_index_json(&cv, posts)?;
    Ok(NewsSearchTemplate {
        command_index_json,
        archive_json: &archive_json,
        asset_v: asset_version(),
    }
    .render()?)
}

pub fn render_cfp_page(posts: &[Post]) -> BlogResult<String> {
    let cv = cv::load_cv_data("cv");
    let archive_json = archive_json(posts)?;
    let command_index_json = build_command_index_json(&cv, posts)?;
    let latest_issue = posts
        .iter()
        .filter(|post| post.folder == "cfp" && post.slug == "cfp-radar")
        .collect::<Vec<_>>();
    Ok(CfpTemplate {
        latest_issue,
        command_index_json,
        archive_json: &archive_json,
        asset_v: asset_version(),
    }
    .render()?)
}

pub fn render_not_found_page() -> String {
    NotFoundTemplate {
        asset_v: asset_version(),
    }
    .render()
    .unwrap_or_else(|_| "<!doctype html><title>404</title><h1>Page not found</h1>".to_string())
}
pub fn render_robots_txt() -> String {
    format!("User-agent: *\nAllow: /\n\nSitemap: {PUBLIC_SITE_URL}/sitemap.xml\n")
}

fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn valid_iso_date(date: &str) -> Option<&str> {
    post_date(date).map(|_| &date[..10])
}

fn rfc2822_pub_date(date: &str) -> Option<String> {
    post_date(date)?
        .midnight()
        .assume_utc()
        .format(&Rfc2822)
        .ok()
}

pub fn render_sitemap_xml(posts: &[Post]) -> BlogResult<String> {
    let picks = load_news_picks()?
        .iter()
        .map(|issue| (issue.url(), issue.date.to_string()))
        .collect::<Vec<_>>();
    let latest_any = posts.iter().filter_map(|p| valid_iso_date(&p.date)).max();
    let latest_projects = posts
        .iter()
        .filter(|p| p.folder == "projects")
        .filter_map(|p| valid_iso_date(&p.date))
        .max()
        .or(latest_any);
    let latest_writing = posts
        .iter()
        .filter(|p| p.folder != "news")
        .filter_map(|p| valid_iso_date(&p.date))
        .max()
        .or(latest_any);
    let latest_news = posts
        .iter()
        .filter(|p| p.folder == "news")
        .filter_map(|p| valid_iso_date(&p.date))
        .max()
        .or(latest_any);
    let latest_picks = picks.first().map(|(_, day)| day.as_str());
    let latest_cfp = posts
        .iter()
        .filter(|p| p.folder == "cfp")
        .filter_map(|p| valid_iso_date(&p.date))
        .max()
        .or(latest_any);

    let mut output = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    let pages = [
        ("/", latest_any),
        ("/projects/", latest_projects),
        ("/cv/", latest_any),
        ("/writing/", latest_writing),
        ("/news/", latest_news.max(latest_picks)),
        ("/news/archive/", latest_news),
        ("/news/search/", latest_news),
        ("/cfp/", latest_cfp),
    ];
    let daily = picks
        .iter()
        .map(|(url, day)| (url.as_str(), Some(day.as_str())));
    for (path, lastmod) in pages.into_iter().chain(daily) {
        output.push_str("  <url>\n    <loc>");
        output.push_str(PUBLIC_SITE_URL);
        output.push_str(path);
        output.push_str("</loc>\n");
        if let Some(day) = lastmod {
            output.push_str("    <lastmod>");
            output.push_str(day);
            output.push_str("</lastmod>\n");
        }
        output.push_str("  </url>\n");
    }
    for post in posts.iter().filter(|post| post.folder != "cfp") {
        output.push_str("  <url>\n    <loc>");
        output.push_str(PUBLIC_SITE_URL);
        output.push_str(&post.url);
        output.push_str("</loc>\n");
        if let Some(day) = valid_iso_date(&post.date) {
            output.push_str("    <lastmod>");
            output.push_str(day);
            output.push_str("</lastmod>\n");
        }
        output.push_str("  </url>\n");
    }
    output.push_str("</urlset>\n");
    Ok(output)
}

struct FeedItem {
    title: String,
    url: String,
    date: String,
    category: String,
    description: String,
}

impl From<&Post> for FeedItem {
    fn from(post: &Post) -> Self {
        Self {
            title: post.title.clone(),
            url: post.url.clone(),
            date: post.date.clone(),
            category: post.folder.clone(),
            description: post.excerpt.clone(),
        }
    }
}

impl From<&news_picks::Issue> for FeedItem {
    fn from(issue: &news_picks::Issue) -> Self {
        Self {
            title: format!("News picks, {}", issue.day()),
            url: issue.url(),
            date: issue.date.to_string(),
            category: "news".to_string(),
            description: issue
                .picks
                .iter()
                .map(|pick| format!("{}. {}", pick.headline, pick.line))
                .collect::<Vec<_>>()
                .join(" "),
        }
    }
}

fn build_rss_feed(
    channel_title: &str,
    channel_link: &str,
    self_url: &str,
    channel_desc: &str,
    items: &[FeedItem],
) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\" xmlns:atom=\"http://www.w3.org/2005/Atom\">\n  <channel>\n",
    );
    out.push_str(&format!(
        "    <title>{}</title>\n",
        xml_escape(channel_title)
    ));
    out.push_str(&format!("    <link>{}</link>\n", xml_escape(channel_link)));
    out.push_str(&format!(
        "    <description>{}</description>\n",
        xml_escape(channel_desc)
    ));
    out.push_str("    <language>en</language>\n");
    out.push_str(&format!(
        "    <atom:link href=\"{}\" rel=\"self\" type=\"application/rss+xml\" />\n",
        xml_escape(self_url)
    ));
    if let Some(latest) = items
        .iter()
        .filter_map(|p| rfc2822_pub_date(&p.date))
        .next()
    {
        out.push_str(&format!("    <lastBuildDate>{latest}</lastBuildDate>\n"));
    }
    for post in items.iter().take(30) {
        let full_url = format!("{PUBLIC_SITE_URL}{}", post.url);
        out.push_str("    <item>\n");
        out.push_str(&format!(
            "      <title>{}</title>\n",
            xml_escape(&post.title)
        ));
        out.push_str(&format!("      <link>{}</link>\n", xml_escape(&full_url)));
        out.push_str(&format!(
            "      <guid isPermaLink=\"true\">{}</guid>\n",
            xml_escape(&full_url)
        ));
        if let Some(pub_date) = rfc2822_pub_date(&post.date) {
            out.push_str(&format!("      <pubDate>{pub_date}</pubDate>\n"));
        }
        out.push_str(&format!(
            "      <category>{}</category>\n",
            xml_escape(&post.category)
        ));
        out.push_str(&format!(
            "      <description>{}</description>\n",
            xml_escape(&post.description)
        ));
        out.push_str("    </item>\n");
    }
    out.push_str("  </channel>\n</rss>\n");
    out
}

pub fn render_rss_xml(posts: &[Post]) -> String {
    let items: Vec<FeedItem> = posts
        .iter()
        .filter(|p| p.folder != "news")
        .map(FeedItem::from)
        .collect();
    build_rss_feed(
        "Jinhyuk Kim — Research & Systems",
        &format!("{PUBLIC_SITE_URL}/"),
        &format!("{PUBLIC_SITE_URL}/rss.xml"),
        "Projects, paper notes, and CFP radar updates from Jinhyuk Kim.",
        &items,
    )
}

pub fn render_news_rss_xml(posts: &[Post]) -> BlogResult<String> {
    let mut items: Vec<FeedItem> = load_news_picks()?.iter().map(FeedItem::from).collect();
    items.extend(
        posts
            .iter()
            .filter(|p| p.folder == "news" && p.slug != "news-digest-archive")
            .map(FeedItem::from),
    );
    // Stable: on the same day the picks stay ahead of the digest.
    items.sort_by(|a, b| b.date.cmp(&a.date));
    Ok(build_rss_feed(
        "Jinhyuk Kim — Daily AI News Digest",
        &format!("{PUBLIC_SITE_URL}/news/"),
        &format!("{PUBLIC_SITE_URL}/news/rss.xml"),
        "Automated daily AI research and engineering signal briefs.",
        &items,
    ))
}

pub async fn build_static_site(
    posts_dir: impl AsRef<Path>,
    out_dir: impl AsRef<Path>,
) -> BlogResult<BuildResult> {
    let posts_dir = posts_dir.as_ref().to_path_buf();
    let posts = load_posts(&posts_dir).await?;
    let out_dir = out_dir.as_ref();
    let assets_dir = out_dir.join("assets");
    let projects_dir = out_dir.join("projects");
    let cv_dir = out_dir.join("cv");
    let writing_dir = out_dir.join("writing");
    let news_dir = out_dir.join("news");
    let news_search_dir = news_dir.join("search");
    let cfp_dir = out_dir.join("cfp");

    if let Err(error) = fs::remove_dir_all(out_dir).await
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Err(error.into());
    }
    fs::create_dir_all(&assets_dir).await?;
    fs::create_dir_all(&projects_dir).await?;
    fs::create_dir_all(&cv_dir).await?;
    fs::create_dir_all(&writing_dir).await?;
    fs::create_dir_all(&news_dir).await?;
    fs::create_dir_all(&news_search_dir).await?;
    fs::create_dir_all(&cfp_dir).await?;
    copy_dir_sync(
        &posts_dir.join("papers").join("assets"),
        &assets_dir.join("posts"),
    )?;
    copy_dir_sync(Path::new("cv/figures"), &assets_dir.join("cv"))?;
    copy_js_dir_sync(
        Path::new("node_modules/@chenglou/pretext/dist"),
        &assets_dir.join("pretext"),
    )?;
    copy_dir_sync(Path::new("static/media"), &assets_dir.join("media"))?;
    copy_dir_sync(Path::new("static/news/assets"), &assets_dir.join("news"))?;
    copy_dir_sync(Path::new("static/news/data"), &out_dir.join("news/data"))?;
    copy_dir_sync(Path::new("static/cfp"), &out_dir.join("cfp"))?;
    if Path::new("cv/resume.pdf").exists() {
        fs::copy("cv/resume.pdf", cv_dir.join("jinhyuk-kim-cv.pdf")).await?;
    }
    let css = fs::read_to_string("src/style.css").await?;
    fs::write(assets_dir.join("style.css"), minify_css(&css)).await?;
    if Path::new("src/post-reader.css").exists() {
        let reader_css = fs::read_to_string("src/post-reader.css").await?;
        fs::write(assets_dir.join("post-reader.css"), minify_css(&reader_css)).await?;
    }
    for name in [
        "projects.css",
        "project-study.css",
        "project-actions.css",
        "liquid-chrome.css",
        "news-picks.css",
    ] {
        let css = fs::read_to_string(Path::new("src").join(name)).await?;
        fs::write(assets_dir.join(name), minify_css(&css)).await?;
    }
    for name in [
        "projects.mjs",
        "liquid-chrome.mjs",
        "ai-news-digest-system.mjs",
        "matter-design.mjs",
        "paseo-tools.mjs",
        "rusty-note.mjs",
    ] {
        fs::copy(Path::new("src").join(name), assets_dir.join(name)).await?;
    }
    for name in ["_headers", "_redirects"] {
        fs::copy(Path::new("static").join(name), out_dir.join(name)).await?;
    }
    fs::copy("src/blog-lab.mjs", assets_dir.join("blog-lab.mjs")).await?;
    fs::copy(
        "src/news-search-snapshot.mjs",
        assets_dir.join("news-search-snapshot.mjs"),
    )
    .await?;
    fs::copy("src/safe-url.mjs", assets_dir.join("safe-url.mjs")).await?;
    fs::copy(
        "src/blog-lab-machine.mjs",
        assets_dir.join("blog-lab-machine.mjs"),
    )
    .await?;
    fs::copy("src/site-chrome.mjs", assets_dir.join("site-chrome.mjs")).await?;
    fs::copy(
        "cfp-radar/web/cfp-deadlines.mjs",
        assets_dir.join("cfp-deadlines.mjs"),
    )
    .await?;
    // The project demo and the package's filter module are siblings in /assets/.
    let cfp_demo = fs::read_to_string("src/cfp-radar-system.mjs").await?;
    fs::write(
        assets_dir.join("cfp-radar-system.mjs"),
        cfp_demo.replacen("../cfp-radar/web/", "./", 1),
    )
    .await?;
    fs::copy(
        "src/site-chrome-state.mjs",
        assets_dir.join("site-chrome-state.mjs"),
    )
    .await?;
    fs::copy(
        "src/site-chrome-effects.mjs",
        assets_dir.join("site-chrome-effects.mjs"),
    )
    .await?;
    fs::copy(
        "src/pretext-stage.mjs",
        assets_dir.join("pretext-stage.mjs"),
    )
    .await?;
    fs::copy(
        "src/v3-interactive-state.mjs",
        assets_dir.join("v3-interactive-state.mjs"),
    )
    .await?;
    fs::copy(
        "src/web-vitals-rum.js",
        assets_dir.join("web-vitals-rum.js"),
    )
    .await?;
    let archive = archive_json(&posts)?;
    fs::write(out_dir.join("archive.json"), archive).await?;
    fs::write(out_dir.join("robots.txt"), render_robots_txt()).await?;
    fs::write(out_dir.join("404.html"), render_not_found_page()).await?;
    fs::write(out_dir.join("sitemap.xml"), render_sitemap_xml(&posts)?).await?;
    fs::write(out_dir.join("rss.xml"), render_rss_xml(&posts)).await?;
    fs::write(news_dir.join("rss.xml"), render_news_rss_xml(&posts)?).await?;
    fs::write(out_dir.join("index.html"), render_index_page(&posts)?).await?;
    fs::write(
        projects_dir.join("index.html"),
        render_projects_page(&posts)?,
    )
    .await?;
    fs::write(cv_dir.join("index.html"), render_cv_page(&posts)?).await?;
    fs::write(writing_dir.join("index.html"), render_writing_page(&posts)?).await?;
    fs::write(news_dir.join("index.html"), render_news_page(&posts)?).await?;
    let news_picks = load_news_picks()?;
    let daily_news = news_picks
        .iter()
        .map(|issue| {
            let page = render_news_picks(&posts, &news_picks, issue, false)?;
            Ok((issue.date.to_string(), page))
        })
        .chain([render_news_collection(&posts, true).map(|page| ("archive".to_string(), page))])
        .collect::<BlogResult<Vec<_>>>()?;
    let mut news_files = Vec::with_capacity(daily_news.len());
    for (name, page) in daily_news {
        fs::create_dir_all(news_dir.join(&name)).await?;
        fs::write(news_dir.join(&name).join("index.html"), page).await?;
        news_files.push(format!("news/{name}/index.html"));
    }
    fs::write(cfp_dir.join("index.html"), render_cfp_page(&posts)?).await?;
    fs::write(
        news_search_dir.join("index.html"),
        render_news_search_page(&posts)?,
    )
    .await?;

    let mut files = vec![
        "index.html".to_string(),
        "archive.json".to_string(),
        "robots.txt".to_string(),
        "404.html".to_string(),
        "sitemap.xml".to_string(),
        "rss.xml".to_string(),
        "news/rss.xml".to_string(),
        "projects/index.html".to_string(),
        "cv/index.html".to_string(),
        "writing/index.html".to_string(),
        "news/index.html".to_string(),
        "news/search/index.html".to_string(),
        "cfp/index.html".to_string(),
        "_headers".to_string(),
        "_redirects".to_string(),
    ];
    files.append(&mut news_files);
    if cv_dir.join("jinhyuk-kim-cv.pdf").exists() {
        files.push("cv/jinhyuk-kim-cv.pdf".to_string());
    }
    if posts.iter().any(Post::owns_hwp_film) {
        let path = HWP_FILM_URL.trim_matches('/');
        copy_dir_sync(Path::new("static/hwp-film"), &out_dir.join(path))?;
        files.push(format!("{path}/index.html"));
    }
    for post in posts.iter().filter(|post| post.folder != "cfp") {
        let post_dir = out_dir.join("posts").join(&post.slug);
        fs::create_dir_all(&post_dir).await?;
        fs::write(post_dir.join("index.html"), render_post_page(post, &posts)?).await?;
        files.push(format!("posts/{}/index.html", post.slug));
    }

    Ok(BuildResult { posts, files })
}

pub fn router(posts: Vec<Post>, assets_root: impl Into<PathBuf>) -> BlogResult<Router> {
    let archive_json = archive_json(&posts)?;
    let assets_root = assets_root.into();
    let state = AppState {
        posts: Arc::new(posts),
        archive_json: Arc::new(archive_json),
        search_client: reqwest::Client::builder()
            .use_rustls_tls()
            .timeout(Duration::from_secs(12))
            .build()?,
        news_snapshot: news_snapshot::Snapshot::load(&assets_root.join("news/data/latest.json"))
            .map(Arc::new),
        api_windows: Arc::new(Mutex::new(HashMap::new())),
    };

    Ok(Router::new()
        .route("/", get(index_handler))
        .route("/projects", get(projects_handler))
        .route("/projects/", get(projects_handler))
        .route(
            HWP_FILM_URL.trim_end_matches('/'),
            get(|| async { axum::response::Redirect::permanent(HWP_FILM_URL) }),
        )
        .nest_service(
            "/projects/hwp-editor",
            ServeDir::new(assets_root.join("projects/hwp-editor")),
        )
        .route("/cv", get(cv_handler))
        .route("/cv/", get(cv_handler))
        .route("/writing", get(writing_handler))
        .route("/writing/", get(writing_handler))
        .route("/robots.txt", get(robots_handler))
        .route("/sitemap.xml", get(sitemap_handler))
        .route("/rss.xml", get(rss_handler))
        .route("/news/rss.xml", get(news_rss_handler))
        .route("/news", get(news_handler))
        .route("/news/", get(news_handler))
        .route("/cfp", get(cfp_handler))
        .route("/cfp/", get(cfp_handler))
        .route("/news/{day}", get(news_day_handler))
        .route("/news/{day}/", get(news_day_handler))
        .route("/news/search", get(news_search_page_handler))
        .route("/news/search/", get(news_search_page_handler))
        .route("/archive.json", get(archive_handler))
        .route("/api/vitals", post(vitals_handler))
        .route("/api/focused-issue", post(focused_issue_handler))
        .route("/api/news-search", post(news_search_handler))
        .route("/posts/{slug}/", get(post_handler))
        .route_service(
            "/cv/jinhyuk-kim-cv.pdf",
            ServeFile::new(assets_root.join("cv/jinhyuk-kim-cv.pdf")),
        )
        .route_service(
            "/cfp/radar.ics",
            ServeFile::new(assets_root.join("cfp/radar.ics")),
        )
        .nest_service("/cfp/data", ServeDir::new(assets_root.join("cfp/data")))
        .nest_service("/news/data", ServeDir::new(assets_root.join("news/data")))
        .nest_service("/assets", ServeDir::new(assets_root.join("assets")))
        .fallback(|| async { (StatusCode::NOT_FOUND, Html(render_not_found_page())) })
        .layer(DefaultBodyLimit::max(32 * 1024))
        .layer(CompressionLayer::new())
        .with_state(state))
}

async fn index_handler(State(state): State<AppState>) -> impl IntoResponse {
    match render_index_page(&state.posts) {
        Ok(html) => Html(html).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

async fn projects_handler(State(state): State<AppState>) -> impl IntoResponse {
    match render_projects_page(&state.posts) {
        Ok(html) => Html(html).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

async fn cv_handler(State(state): State<AppState>) -> impl IntoResponse {
    match render_cv_page(&state.posts) {
        Ok(html) => Html(html).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

async fn writing_handler(State(state): State<AppState>) -> impl IntoResponse {
    match render_writing_page(&state.posts) {
        Ok(html) => Html(html).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

async fn robots_handler() -> impl IntoResponse {
    (
        [(CONTENT_TYPE, "text/plain; charset=utf-8")],
        render_robots_txt(),
    )
}

fn xml_response(kind: &'static str, body: BlogResult<String>) -> axum::response::Response {
    match body {
        Ok(xml) => ([(CONTENT_TYPE, kind)], xml).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

async fn sitemap_handler(State(state): State<AppState>) -> impl IntoResponse {
    xml_response(
        "application/xml; charset=utf-8",
        render_sitemap_xml(&state.posts),
    )
}

async fn rss_handler(State(state): State<AppState>) -> impl IntoResponse {
    (
        [(CONTENT_TYPE, "application/rss+xml; charset=utf-8")],
        render_rss_xml(&state.posts),
    )
}

async fn news_rss_handler(State(state): State<AppState>) -> impl IntoResponse {
    xml_response(
        "application/rss+xml; charset=utf-8",
        render_news_rss_xml(&state.posts),
    )
}
async fn news_handler(State(state): State<AppState>) -> impl IntoResponse {
    match render_news_page(&state.posts) {
        Ok(html) => Html(html).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

/// `/news/archive/` and `/news/YYYY-MM-DD/`.
async fn news_day_handler(
    State(state): State<AppState>,
    AxumPath(day): AxumPath<String>,
) -> impl IntoResponse {
    let page = if day == "archive" {
        render_news_collection(&state.posts, true).map(Some)
    } else {
        load_news_picks().and_then(|issues| {
            issues
                .iter()
                .find(|issue| issue.date.to_string() == day)
                .map(|issue| render_news_picks(&state.posts, &issues, issue, false))
                .transpose()
        })
    };
    match page {
        Ok(Some(html)) => Html(html).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, Html(render_not_found_page())).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

async fn cfp_handler(State(state): State<AppState>) -> impl IntoResponse {
    match render_cfp_page(&state.posts) {
        Ok(html) => Html(html).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

async fn news_search_page_handler(State(state): State<AppState>) -> impl IntoResponse {
    match render_news_search_page(&state.posts) {
        Ok(html) => Html(html).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

async fn archive_handler(State(state): State<AppState>) -> impl IntoResponse {
    match serde_json::from_str::<serde_json::Value>(&state.archive_json) {
        Ok(value) => Json(value).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

async fn vitals_handler() -> StatusCode {
    StatusCode::NO_CONTENT
}

fn local_api_allowed(state: &AppState, kind: &'static str, limit: u32) -> bool {
    let Ok(mut windows) = state.api_windows.lock() else {
        return false;
    };
    let entry = windows.entry(kind).or_insert((Instant::now(), 0));
    if entry.0.elapsed() >= Duration::from_secs(60) {
        *entry = (Instant::now(), 0);
    }
    if entry.1 >= limit {
        return false;
    }
    entry.1 += 1;
    true
}

async fn focused_issue_handler(
    State(state): State<AppState>,
    Json(request): Json<FocusedIssueRequest>,
) -> impl IntoResponse {
    if !local_api_allowed(&state, "draft", 6) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({ "ok": false, "error": "Too many draft requests; retry in a minute." })),
        )
            .into_response();
    }
    let keywords = normalize_api_keywords(&request);
    if keywords.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": "keywords required" })),
        )
            .into_response();
    }
    if request
        .candidates
        .as_ref()
        .or(request.sources.as_ref())
        .is_some_and(|items| items.len() > 12 || items.iter().any(|item| !item.is_object()))
        || request.date.as_ref().is_some_and(|date| date.len() > 10)
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": "Oversized draft fields." })),
        )
            .into_response();
    }
    let date = request
        .date
        .filter(|date| !date.trim().is_empty())
        .unwrap_or_else(|| "today".to_string());
    let limit = request.limit.unwrap_or(8).clamp(1, 12);
    let selected_candidates = request
        .candidates
        .clone()
        .or_else(|| request.sources.clone())
        .unwrap_or_default();
    let sources = if selected_candidates.is_empty() {
        ranked_post_sources(&state.posts, &keywords, limit)
    } else {
        normalize_selected_candidates(selected_candidates, &keywords, limit)
    };
    let fallback = fallback_local_issue(&date, &keywords, &sources);
    let gemma_result = call_gemma_for_issue(&date, &keywords, &sources, &state.posts).await;
    let (issue, used_gemma, warning) = match gemma_result {
        Ok(issue) => (issue, true, None),
        Err(message) => (fallback, false, Some(message)),
    };

    Json(json!({
        "ok": true,
        "date": date,
        "keywords": keywords,
        "issue": issue,
        "sources": sources,
        "usedGemma": used_gemma,
        "warning": warning
    }))
    .into_response()
}

fn fallback_local_issue(
    date: &str,
    keywords: &[String],
    sources: &[serde_json::Value],
) -> LocalIssue {
    let title = format!("{} Focused Brief — {}", keywords.join(", "), date);
    let source_lines = sources
        .iter()
        .enumerate()
        .map(|(index, source)| {
            format!(
                "{}. [{}]({}) — {}",
                index + 1,
                source["title"].as_str().unwrap_or_default(),
                source["url"].as_str().unwrap_or("#"),
                source["summary"].as_str().unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    LocalIssue {
        title: title.clone(),
        summary: format!(
            "Local preview draft from {} ranked source candidates.",
            sources.len()
        ),
        markdown: format!("## {title}\n\n### Ranked sources\n{source_lines}"),
        bullets: sources
            .iter()
            .take(3)
            .filter_map(|source| source["title"].as_str().map(str::to_string))
            .collect(),
    }
}

fn nvidia_api_key() -> Option<String> {
    std::env::var("NVIDIA_API_KEY")
        .ok()
        .filter(|value| !value.trim().is_empty())
}

fn nvidia_model_name() -> String {
    std::env::var("NVIDIA_NIM_MODEL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "nvidia/llama-3.3-nemotron-super-49b-v1".to_string())
}

fn nvidia_base_url() -> String {
    std::env::var("NVIDIA_NIM_BASE_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "https://integrate.api.nvidia.com/v1".to_string())
        .trim_end_matches('/')
        .to_string()
}

fn model_client(timeout_seconds: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .use_rustls_tls()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(timeout_seconds))
        .build()
        .map_err(|_| "Could not initialize the model client.".to_string())
}

fn google_request(
    model: &str,
    api_key: &str,
    timeout_seconds: u64,
) -> Result<reqwest::RequestBuilder, String> {
    let mut key = reqwest::header::HeaderValue::try_from(api_key)
        .map_err(|_| "Invalid Google API key format.".to_string())?;
    key.set_sensitive(true);
    Ok(model_client(timeout_seconds)?
        .post(format!(
            "https://generativelanguage.googleapis.com/v1beta/{model}:generateContent"
        ))
        .header("x-goog-api-key", key))
}

async fn call_nim_chat(
    api_key: &str,
    system: &str,
    user: &str,
    temperature: f32,
    max_tokens: u64,
) -> Result<String, String> {
    let response = model_client(25)?
        .post(format!("{}/chat/completions", nvidia_base_url()))
        .bearer_auth(api_key)
        .json(&json!({
            "model": nvidia_model_name(),
            "messages": [
                {"role": "system", "content": system},
                {"role": "user", "content": user}
            ],
            "temperature": temperature,
            "max_tokens": max_tokens,
            "response_format": {"type": "json_object"}
        }))
        .send()
        .await
        .map_err(|error| format!("NVIDIA NIM request failed locally: {error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "NVIDIA NIM request failed locally: {}",
            response.status()
        ));
    }
    let value: serde_json::Value = response
        .json()
        .await
        .map_err(|error| format!("NVIDIA NIM response decode failed locally: {error}"))?;
    value["choices"][0]["message"]["content"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "NVIDIA NIM returned no assistant content.".to_string())
}

fn google_api_key() -> Option<String> {
    ["GOOGLE_AI_API_KEY", "GOOGLE_API_KEY", "GEMINI_API_KEY"]
        .iter()
        .find_map(|name| {
            std::env::var(name)
                .ok()
                .filter(|value| !value.trim().is_empty())
        })
}

fn google_model_name() -> String {
    let raw = std::env::var("GOOGLE_AI_MODEL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "models/gemma-4-31b-it".to_string());
    if raw.starts_with("models/") {
        raw
    } else {
        format!("models/{raw}")
    }
}

async fn call_gemma_for_issue(
    date: &str,
    keywords: &[String],
    sources: &[serde_json::Value],
    posts: &[Post],
) -> Result<LocalIssue, String> {
    if let Some(api_key) = nvidia_api_key() {
        let blog_context = posts
            .iter()
            .take(24)
            .map(|post| json!({ "title": post.title, "folder": post.folder, "excerpt": post.excerpt, "url": post.url }))
            .collect::<Vec<_>>();
        let payload = json!({
            "task": "Draft a focused public blog news issue. Return JSON only with title, summary, markdown, and bullets.",
            "date": date,
            "keywords": keywords,
            "ranking_policy": "Use live searched candidates first. Do not invent unsupported facts.",
            "searched_news_candidates": sources.iter().filter(|source| source["origin"].as_str() == Some("live-search")).cloned().collect::<Vec<_>>(),
            "ranked_news_items": sources,
            "blog_archive_context": blog_context
        });
        if let Some(issue) = call_nim_chat(
            &api_key,
            "You are a careful editorial assistant. Follow the requested JSON schema exactly and never invent facts.",
            &serde_json::to_string_pretty(&payload).unwrap_or_default(),
            0.35,
            2400,
        )
        .await
        .ok()
        .and_then(|text| parse_gemma_issue(&text))
        {
            return Ok(issue);
        }
    }
    let Some(api_key) = google_api_key() else {
        return Err("Google AI API key is not configured in this preview process.".to_string());
    };
    let blog_context = posts
        .iter()
        .take(24)
        .map(|post| json!({ "title": post.title, "folder": post.folder, "excerpt": post.excerpt, "url": post.url }))
        .collect::<Vec<_>>();
    let payload = json!({
        "task": "Draft a focused public blog news issue. Return JSON only with title, summary, markdown, and bullets. Format important phrases with Markdown bold where useful. Do not include diagrams or overview figures.",
        "date": date,
        "keywords": keywords,
        "ranking_policy": "Use live searched candidates first, then latest digest/archive context as fallback. Score by query match, recency, source quality, and blog relevance. Do not invent unsupported facts.",
        "searched_news_candidates": sources.iter().filter(|source| source["origin"].as_str() == Some("live-search")).cloned().collect::<Vec<_>>(),
        "ranked_news_items": sources,
        "blog_archive_context": blog_context
    });
    let response = google_request(&google_model_name(), &api_key, 25)?
        .json(&json!({
            "contents": [{ "role": "user", "parts": [{ "text": serde_json::to_string_pretty(&payload).unwrap_or_default() }] }],
            "generationConfig": { "temperature": 0.35, "topP": 0.9, "maxOutputTokens": 2400 }
        }))
        .send()
        .await
        .map_err(|_| "Gemma request failed locally before a response was received.".to_string())?;
    if !response.status().is_success() {
        return Err(format!(
            "Gemma request failed locally: {}",
            response.status()
        ));
    }
    let json: serde_json::Value = response
        .json()
        .await
        .map_err(|error| format!("Gemma response decode failed locally: {error}"))?;
    let text = json["candidates"][0]["content"]["parts"]
        .as_array()
        .map(|parts| {
            parts
                .iter()
                .filter_map(|part| part["text"].as_str())
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    parse_gemma_issue(&text)
        .ok_or_else(|| "Gemma returned non-JSON issue content locally.".to_string())
}

fn extract_json_object(text: &str) -> Option<&str> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    if end <= start {
        return None;
    }
    text.get(start..=end)
}

fn parse_gemma_issue(text: &str) -> Option<LocalIssue> {
    let trimmed = text.trim();
    let candidate = trimmed
        .strip_prefix("```json")
        .and_then(|value| value.strip_suffix("```"))
        .or_else(|| {
            trimmed
                .strip_prefix("```")
                .and_then(|value| value.strip_suffix("```"))
        })
        .unwrap_or(trimmed)
        .trim();
    let candidate = extract_json_object(candidate).unwrap_or(candidate);
    let value = serde_json::from_str::<serde_json::Value>(candidate).ok()?;
    let issue = LocalIssue {
        title: value["title"].as_str()?.trim().chars().take(200).collect(),
        summary: value["summary"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .chars()
            .take(800)
            .collect(),
        markdown: value["markdown"].as_str()?.to_string(),
        bullets: value["bullets"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| {
                        item.as_str()
                            .map(|text| text.trim().chars().take(220).collect())
                    })
                    .take(6)
                    .collect()
            })
            .unwrap_or_default(),
    };
    Some(issue)
}

fn simple_url_encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            b' ' => "+".to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

fn api_query_text(request: &NewsSearchRequest) -> String {
    request
        .query
        .as_deref()
        .or(request.keywords.as_deref())
        .or(request.keyword.as_deref())
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(160)
        .collect()
}

fn news_query_mode(request: &NewsSearchRequest) -> String {
    request
        .query_mode
        .as_deref()
        .or(request.search_mode.as_deref())
        .filter(|mode| mode.eq_ignore_ascii_case("gemma-expand"))
        .map(|_| "gemma-expand".to_string())
        .unwrap_or_else(|| "exact".to_string())
}

fn normalize_expanded_keywords(query: &str, values: Vec<String>) -> Vec<String> {
    let mut keywords = Vec::new();
    for raw in std::iter::once(query.to_string()).chain(values) {
        let keyword = raw
            .replace(['\"', '`', '{', '}', '[', ']', '<', '>'], "")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if keyword.len() < 2
            || keywords
                .iter()
                .any(|item: &String| item.eq_ignore_ascii_case(&keyword))
        {
            continue;
        }
        keywords.push(keyword.chars().take(70).collect());
        if keywords.len() >= 6 {
            break;
        }
    }
    keywords
}

fn search_query_from_keywords(keywords: &[String]) -> String {
    keywords
        .iter()
        .map(|keyword| {
            if keyword.contains(' ') {
                format!("\"{keyword}\"")
            } else {
                keyword.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" OR ")
}

async fn call_gemma_for_query_plan(query: &str) -> Result<(Vec<String>, String, String), String> {
    if let Some(api_key) = nvidia_api_key() {
        let payload = json!({
            "task": "Expand an editorial news search query into precise source-search keywords.",
            "originalQuery": query,
            "instructions": [
                "Return JSON only: {\"keywords\": string[], \"searchQuery\": string}.",
                "Preserve the original phrase as the first keyword.",
                "Add adjacent technical keywords, aliases, paper terms, and community phrases.",
                "Do not invent specific paper titles, dates, companies, or claims."
            ]
        });
        if let Some((keywords, search_query)) = call_nim_chat(
            &api_key,
            "You expand search queries. Return only valid JSON with keywords and searchQuery.",
            &serde_json::to_string_pretty(&payload).unwrap_or_default(),
            0.25,
            900,
        )
        .await
        .ok()
        .and_then(|text| extract_json_object(&text).map(str::to_string))
        .and_then(|candidate| serde_json::from_str::<serde_json::Value>(&candidate).ok())
        .and_then(|parsed| {
            let keywords: Vec<String> = parsed["keywords"]
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            let search_query = parsed["searchQuery"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            if keywords.is_empty() && search_query.is_empty() {
                None
            } else {
                Some((keywords, search_query))
            }
        }) {
            return Ok((keywords, search_query, nvidia_model_name()));
        }
    }
    let Some(api_key) = google_api_key() else {
        return Err("Gemma keyword expansion is unavailable without a Google AI API key; using the exact query.".to_string());
    };
    let payload = json!({
        "task": "Expand an editorial news search query into precise source-search keywords.",
        "originalQuery": query,
        "instructions": [
            "Return JSON only: {\"keywords\": string[], \"searchQuery\": string}.",
            "Preserve the original phrase as the first keyword.",
            "Add 4-7 adjacent technical keywords, aliases, paper terms, and community phrases that improve search recall.",
            "Keep each keyword short enough for Google News, arXiv, Scholar, GitHub, and social/search sources.",
            "Do not invent specific paper titles, dates, companies, or claims."
        ]
    });
    let model = google_model_name();
    let response = google_request(&model, &api_key, 16)?
        .json(&json!({
            "contents": [{ "role": "user", "parts": [{ "text": serde_json::to_string_pretty(&payload).unwrap_or_default() }] }],
            "generationConfig": { "temperature": 0.25, "topP": 0.9, "maxOutputTokens": 900, "responseMimeType": "application/json" }
        }))
        .send()
        .await
        .map_err(|_| "Gemma keyword expansion failed before a response was received.".to_string())?;
    if !response.status().is_success() {
        return Err(format!(
            "Gemma keyword expansion failed locally: {}",
            response.status()
        ));
    }
    let json: serde_json::Value = response
        .json()
        .await
        .map_err(|error| format!("Gemma query-plan decode failed locally: {error}"))?;
    let text = json["candidates"][0]["content"]["parts"]
        .as_array()
        .map(|parts| {
            parts
                .iter()
                .filter(|part| part["thought"].as_bool() != Some(true))
                .filter_map(|part| part["text"].as_str())
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    let candidate = extract_json_object(&text).unwrap_or(text.trim());
    let parsed: serde_json::Value = serde_json::from_str(candidate)
        .map_err(|_| "Gemma returned non-JSON keyword expansion locally.".to_string())?;
    let keywords = parsed["keywords"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let search_query = parsed["searchQuery"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    Ok((keywords, search_query, model))
}

async fn plan_local_search_query(query: &str, request: &NewsSearchRequest) -> LocalSearchQueryPlan {
    let mode = news_query_mode(request);
    if mode == "exact" {
        let keywords = normalize_expanded_keywords(query, Vec::new());
        return LocalSearchQueryPlan {
            mode,
            original_query: query.to_string(),
            search_query: query.to_string(),
            keywords,
            used_gemma: false,
            model_name: None,
            warning: None,
        };
    }
    match call_gemma_for_query_plan(query).await {
        Ok((raw_keywords, raw_search_query, model_name)) => {
            let keywords = normalize_expanded_keywords(query, raw_keywords);
            let search_query = if raw_search_query.trim().is_empty() {
                search_query_from_keywords(&keywords)
            } else {
                raw_search_query
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            LocalSearchQueryPlan {
                mode,
                original_query: query.to_string(),
                search_query,
                keywords,
                used_gemma: true,
                model_name: Some(model_name),
                warning: None,
            }
        }
        Err(message) => {
            let keywords = normalize_expanded_keywords(query, Vec::new());
            LocalSearchQueryPlan {
                mode,
                original_query: query.to_string(),
                search_query: query.to_string(),
                keywords,
                used_gemma: false,
                model_name: None,
                warning: Some(message),
            }
        }
    }
}

fn selected_news_sources(request: &NewsSearchRequest) -> Vec<&'static str> {
    let allowed = [
        "gdelt",
        "google-news-rss",
        "hacker-news",
        "github-repositories",
        "arxiv",
        "huggingface-papers",
        "openalex",
        "crossref",
        "semantic-scholar",
        "google-scholar",
        "x",
        "linkedin",
        "geeknews",
        "endigest",
    ];
    let Some(selected) = &request.sources else {
        return allowed.to_vec();
    };
    allowed
        .into_iter()
        .filter(|source| selected.iter().any(|id| id == source))
        .collect()
}

fn candidate_score(candidate: &serde_json::Value, keywords: &[String], index: usize) -> f32 {
    let haystack = format!(
        "{} {} {}",
        candidate["title"].as_str().unwrap_or_default(),
        candidate["summary"].as_str().unwrap_or_default(),
        candidate["source"].as_str().unwrap_or_default()
    )
    .to_lowercase();
    let mut score = 3.0 - (index as f32 * 0.15);
    for keyword in keywords {
        score += keyword_score(&haystack, keyword);
    }
    if candidate["url"].as_str().is_some_and(|url| !url.is_empty()) {
        score += 0.5;
    }
    if candidate["title"]
        .as_str()
        .unwrap_or_default()
        .to_lowercase()
        .starts_with("open ")
        && candidate["title"]
            .as_str()
            .unwrap_or_default()
            .to_lowercase()
            .contains(" results for ")
    {
        score -= 8.0;
    }
    score.max(0.1)
}

fn thumbnail_for_source(candidate: &serde_json::Value) -> &'static str {
    let text = format!(
        "{} {} {}",
        candidate["source"].as_str().unwrap_or_default(),
        candidate["type"].as_str().unwrap_or_default(),
        candidate["url"].as_str().unwrap_or_default()
    )
    .to_lowercase();
    if text.contains("github") || text.contains("repo") {
        "/assets/news/thumb-repo.svg"
    } else if text.contains("arxiv") || text.contains("paper") || text.contains("huggingface") {
        "/assets/news/thumb-paper.svg"
    } else if text.contains("ran") || text.contains("vran") || text.contains("o-ran") {
        "/assets/news/thumb-vran.svg"
    } else {
        "/assets/news/thumb-ai.svg"
    }
}

fn safe_news_url(value: &str) -> &str {
    let value = value.trim();
    if value.len() > 2048
        || value
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace() || ch == '\\')
    {
        return "";
    }
    if (value.starts_with('/') && !value.starts_with("//")) || value.starts_with('#') {
        return value;
    }
    if let Ok(url) = reqwest::Url::parse(value)
        && matches!(url.scheme(), "http" | "https")
        && url.host_str().is_some()
        && url.username().is_empty()
        && url.password().is_none()
    {
        value
    } else {
        ""
    }
}

fn normalize_selected_candidates(
    candidates: Vec<serde_json::Value>,
    keywords: &[String],
    limit: usize,
) -> Vec<serde_json::Value> {
    let mut normalized = candidates
        .into_iter()
        .enumerate()
        .map(|(index, candidate)| {
            let score = candidate["score"]
                .as_f64()
                .map(|score| score as f32)
                .unwrap_or_else(|| candidate_score(&candidate, keywords, index));
            let thumbnail = safe_news_url(candidate["thumbnail"].as_str().unwrap_or_default());
            json!({
                "title": candidate["title"].as_str().unwrap_or("Untitled candidate").chars().take(220).collect::<String>(),
                "summary": candidate["summary"].as_str().unwrap_or_default().chars().take(520).collect::<String>(),
                "url": safe_news_url(candidate["url"].as_str().unwrap_or_default()),
                "source": candidate["source"].as_str().unwrap_or("live search").chars().take(160).collect::<String>(),
                "publishedAt": candidate["publishedAt"].as_str().unwrap_or_default().chars().take(80).collect::<String>(),
                "score": (score * 100.0).round() / 100.0,
                "origin": candidate["origin"].as_str().unwrap_or("live-search").chars().take(80).collect::<String>(),
                "type": candidate["type"].as_str().unwrap_or("news").chars().take(80).collect::<String>(),
                "thumbnail": if thumbnail.is_empty() { thumbnail_for_source(&candidate) } else { thumbnail }
            })
        })
        .collect::<Vec<_>>();
    normalized.sort_by(|left, right| {
        right["score"]
            .as_f64()
            .unwrap_or_default()
            .total_cmp(&left["score"].as_f64().unwrap_or_default())
    });
    normalized.truncate(limit);
    normalized
}

async fn fetch_google_news_candidates(
    client: &reqwest::Client,
    query: &str,
    limit: usize,
) -> Result<Vec<serde_json::Value>, String> {
    let url = format!(
        "https://news.google.com/rss/search?q={}&hl=en-US&gl=US&ceid=US:en",
        simple_url_encode(query)
    );
    let xml = client
        .get(url)
        .header("user-agent", "mud-blog-news-search/1.0")
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| format!("google-news-rss: {error}"))?
        .text()
        .await
        .map_err(|error| format!("google-news-rss: {error}"))?;
    Ok(xml_blocks(&xml, "item")
        .into_iter()
        .take(limit)
        .enumerate()
        .map(|(index, block)| {
            let source = xml_tag(block, "source");
            let source = if source.is_empty() {
                "Google News".to_string()
            } else {
                source
            };
            json!({
                "id": format!("google-news-{}", index + 1),
                "title": xml_tag(block, "title"),
                "url": xml_tag(block, "link"),
                "source": source,
                "summary": xml_tag(block, "description"),
                "publishedAt": xml_tag(block, "pubDate"),
                "origin": "live-search",
                "type": "news"
            })
        })
        .collect())
}

async fn fetch_github_candidates(
    client: &reqwest::Client,
    query: &str,
    limit: usize,
) -> Result<Vec<serde_json::Value>, String> {
    let url = format!(
        "https://api.github.com/search/repositories?q={}&sort=updated&order=desc&per_page={}",
        simple_url_encode(query),
        limit.min(10)
    );
    let body = client
        .get(url)
        .header("accept", "application/vnd.github+json")
        .header("user-agent", "mud-blog-news-search/1.0")
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| format!("github-repositories: {error}"))?
        .json::<serde_json::Value>()
        .await
        .map_err(|error| format!("github-repositories: {error}"))?;
    Ok(body["items"]
        .as_array()
        .into_iter()
        .flatten()
        .take(limit)
        .enumerate()
        .map(|(index, repo)| {
            json!({
                "id": format!("github-{}", index + 1),
                "title": repo["full_name"].as_str().unwrap_or_default(),
                "url": repo["html_url"].as_str().unwrap_or_default(),
                "source": "GitHub",
                "summary": repo["description"].as_str().unwrap_or_default(),
                "publishedAt": repo["updated_at"].as_str().unwrap_or_default(),
                "origin": "live-search",
                "type": "repo",
                "stars": repo["stargazers_count"].as_u64().unwrap_or_default()
            })
        })
        .collect())
}

async fn fetch_arxiv_candidates(
    client: &reqwest::Client,
    query: &str,
    limit: usize,
) -> Result<Vec<serde_json::Value>, String> {
    let url = format!(
        "https://export.arxiv.org/api/query?search_query=all:{}&start=0&max_results={}&sortBy=submittedDate&sortOrder=descending",
        simple_url_encode(query),
        limit.min(10)
    );
    let xml = client
        .get(url)
        .header("user-agent", "mud-blog-news-search/1.0")
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| format!("arxiv: {error}"))?
        .text()
        .await
        .map_err(|error| format!("arxiv: {error}"))?;
    Ok(xml_blocks(&xml, "entry")
        .into_iter()
        .take(limit)
        .enumerate()
        .map(|(index, block)| {
            let published = xml_tag(block, "published");
            let published = if published.is_empty() {
                xml_tag(block, "updated")
            } else {
                published
            };
            json!({
                "id": format!("arxiv-{}", index + 1),
                "title": xml_tag(block, "title"),
                "url": xml_tag(block, "id"),
                "source": "arXiv",
                "summary": xml_tag(block, "summary"),
                "publishedAt": published,
                "origin": "live-search",
                "type": "paper"
            })
        })
        .collect())
}

async fn fetch_gdelt_candidates(
    client: &reqwest::Client,
    query: &str,
    limit: usize,
) -> Result<Vec<serde_json::Value>, String> {
    let gdelt_query = query
        .split_whitespace()
        .map(|token| {
            if token.contains('-') {
                format!("\"{token}\"")
            } else {
                token.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let url = format!(
        "https://api.gdeltproject.org/api/v2/doc/doc?query={}&mode=artlist&format=json&maxrecords={}&sort=hybridrel",
        simple_url_encode(&gdelt_query),
        limit.min(10)
    );
    let body = client
        .get(url)
        .header(
            "user-agent",
            "Mozilla/5.0 (compatible; mud-blog-news-search/1.0)",
        )
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| format!("gdelt: {error}"))?
        .json::<serde_json::Value>()
        .await
        .map_err(|error| format!("gdelt: {error}"))?;
    Ok(body["articles"]
        .as_array()
        .into_iter()
        .flatten()
        .take(limit)
        .enumerate()
        .map(|(index, article)| {
            json!({
                "id": format!("gdelt-{}", index + 1),
                "title": article["title"].as_str().unwrap_or("GDELT article"),
                "url": article["url"].as_str().unwrap_or_default(),
                "source": article["sourceCommonName"].as_str().or_else(|| article["domain"].as_str()).unwrap_or("GDELT"),
                "summary": "Live web/news article indexed by GDELT.",
                "publishedAt": article["seendate"].as_str().unwrap_or_default(),
                "origin": "live-search",
                "type": "news",
                "thumbnail": article["socialimage"].as_str().unwrap_or_default()
            })
        })
        .collect())
}

async fn fetch_openalex_candidates(
    client: &reqwest::Client,
    query: &str,
    limit: usize,
) -> Result<Vec<serde_json::Value>, String> {
    let url = format!(
        "https://api.openalex.org/works?search={}&per-page={}&sort=relevance_score:desc",
        simple_url_encode(query),
        limit.min(10)
    );
    let body = client
        .get(url)
        .header("user-agent", "mud-blog-news-search/1.0")
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| format!("openalex: {error}"))?
        .json::<serde_json::Value>()
        .await
        .map_err(|error| format!("openalex: {error}"))?;
    Ok(body["results"]
        .as_array()
        .into_iter()
        .flatten()
        .take(limit)
        .enumerate()
        .map(|(index, work)| {
            let doi = work["doi"].as_str().unwrap_or_default().replace("https://doi.org/", "");
            let url = if doi.is_empty() {
                work["primary_location"]["landing_page_url"].as_str().or_else(|| work["id"].as_str()).unwrap_or_default().to_string()
            } else {
                format!("https://doi.org/{doi}")
            };
            json!({
                "id": format!("openalex-{}", index + 1),
                "title": work["display_name"].as_str().unwrap_or("OpenAlex work"),
                "url": url,
                "source": "OpenAlex",
                "summary": work["primary_location"]["source"]["display_name"].as_str().unwrap_or("OpenAlex paper metadata."),
                "publishedAt": work["publication_date"].as_str().unwrap_or_default(),
                "origin": "live-search",
                "type": "paper"
            })
        })
        .collect())
}

async fn fetch_crossref_candidates(
    client: &reqwest::Client,
    query: &str,
    limit: usize,
) -> Result<Vec<serde_json::Value>, String> {
    let url = format!(
        "https://api.crossref.org/works?query={}&rows={}&sort=relevance",
        simple_url_encode(query),
        limit.min(10)
    );
    let body = client
        .get(url)
        .header("user-agent", "mud-blog-news-search/1.0")
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| format!("crossref: {error}"))?
        .json::<serde_json::Value>()
        .await
        .map_err(|error| format!("crossref: {error}"))?;
    Ok(body["message"]["items"]
        .as_array()
        .into_iter()
        .flatten()
        .take(limit)
        .enumerate()
        .map(|(index, work)| {
            json!({
                "id": format!("crossref-{}", index + 1),
                "title": work["title"].as_array().and_then(|items| items.first()).and_then(|item| item.as_str()).unwrap_or("Crossref work"),
                "url": work["URL"].as_str().unwrap_or_default(),
                "source": "Crossref",
                "summary": work["publisher"].as_str().unwrap_or("Crossref DOI metadata."),
                "publishedAt": "",
                "origin": "live-search",
                "type": "paper"
            })
        })
        .collect())
}

async fn fetch_semantic_scholar_candidates(
    client: &reqwest::Client,
    query: &str,
    limit: usize,
) -> Result<Vec<serde_json::Value>, String> {
    let url = format!(
        "https://api.semanticscholar.org/graph/v1/paper/search?query={}&limit={}&fields=title,url,abstract,year,authors,publicationDate,venue",
        simple_url_encode(query),
        limit.min(10)
    );
    let mut request = client
        .get(url)
        .header("user-agent", "mud-blog-news-search/1.0")
        .header("accept", "application/json");
    if let Ok(key) = std::env::var("SEMANTIC_SCHOLAR_API_KEY") {
        request = request.header("x-api-key", key);
    }
    let body = request
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| format!("semantic-scholar: {error}"))?
        .json::<serde_json::Value>()
        .await
        .map_err(|error| format!("semantic-scholar: {error}"))?;
    Ok(body["data"]
        .as_array()
        .into_iter()
        .flatten()
        .take(limit)
        .enumerate()
        .map(|(index, paper)| {
            json!({
                "id": format!("semantic-scholar-{}", index + 1),
                "title": paper["title"].as_str().unwrap_or("Semantic Scholar paper"),
                "url": paper["url"].as_str().unwrap_or_default(),
                "source": "Semantic Scholar",
                "summary": paper["abstract"].as_str().unwrap_or("Semantic Scholar paper metadata."),
                "publishedAt": paper["publicationDate"].as_str().unwrap_or_default(),
                "origin": "live-search",
                "type": "paper"
            })
        })
        .collect())
}

async fn fetch_hacker_news_candidates(
    client: &reqwest::Client,
    query: &str,
    limit: usize,
) -> Result<Vec<serde_json::Value>, String> {
    let url = format!(
        "https://hn.algolia.com/api/v1/search?query={}&tags=story&hitsPerPage={}",
        simple_url_encode(query),
        limit.min(10)
    );
    let body = client
        .get(url)
        .header("user-agent", "mud-blog-news-search/1.0")
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| format!("hacker-news: {error}"))?
        .json::<serde_json::Value>()
        .await
        .map_err(|error| format!("hacker-news: {error}"))?;
    Ok(body["hits"]
        .as_array()
        .into_iter()
        .flatten()
        .take(limit)
        .enumerate()
        .map(|(index, hit)| {
            let object_id = hit["objectID"].as_str().unwrap_or_default();
            let url = hit["url"].as_str().map(str::to_string).unwrap_or_else(|| format!("https://news.ycombinator.com/item?id={object_id}"));
            json!({
                "id": format!("hacker-news-{}", index + 1),
                "title": hit["title"].as_str().or_else(|| hit["story_title"].as_str()).unwrap_or("Hacker News story"),
                "url": url,
                "source": "Hacker News",
                "summary": format!("{} points · {} comments", hit["points"].as_i64().unwrap_or_default(), hit["num_comments"].as_i64().unwrap_or_default()),
                "publishedAt": hit["created_at"].as_str().unwrap_or_default(),
                "origin": "live-search",
                "type": "social"
            })
        })
        .collect())
}

async fn fetch_huggingface_paper_candidates(
    client: &reqwest::Client,
    query: &str,
    limit: usize,
) -> Result<Vec<serde_json::Value>, String> {
    let url = format!(
        "https://huggingface.co/papers?q={}",
        simple_url_encode(query)
    );
    let html = client
        .get(url)
        .header(
            "user-agent",
            "Mozilla/5.0 (compatible; mud-blog-news-search/1.0)",
        )
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| format!("huggingface-papers: {error}"))?
        .text()
        .await
        .map_err(|error| format!("huggingface-papers: {error}"))?;
    static PAPER_LINKS: std::sync::LazyLock<scraper::Selector> = std::sync::LazyLock::new(|| {
        scraper::Selector::parse("a[href^='/papers/']").expect("static paper link selector")
    });
    let document = scraper::Html::parse_document(&html);
    let mut seen = std::collections::HashSet::new();
    let mut candidates = Vec::new();
    for link in document.select(&PAPER_LINKS) {
        let Some(paper_id) = link
            .attr("href")
            .and_then(|href| href.strip_prefix("/papers/"))
        else {
            continue;
        };
        let (base, version) = paper_id.split_once('v').unwrap_or((paper_id, "1"));
        let Some((month, number)) = base.split_once('.') else {
            continue;
        };
        if month.len() != 4
            || !(4..=5).contains(&number.len())
            || version.is_empty()
            || !month
                .bytes()
                .chain(number.bytes())
                .chain(version.bytes())
                .all(|c| c.is_ascii_digit())
            || seen.contains(paper_id)
        {
            continue;
        }
        let title = link.text().collect::<String>();
        let title = title.trim();
        if title.is_empty() {
            continue;
        }
        seen.insert(paper_id);
        candidates.push(json!({
            "id": format!("huggingface-paper-{}", candidates.len() + 1),
            "title": title,
            "url": format!("https://huggingface.co/papers/{paper_id}"),
            "source": "HF Papers",
            "summary": "Paper card surfaced from HF Papers search.",
            "publishedAt": "",
            "origin": "live-search",
            "type": "paper"
        }));
        if candidates.len() >= limit {
            break;
        }
    }
    Ok(candidates)
}

fn html_class_text(block: &str, class_name: &str) -> String {
    let Some(class_pos) = block.find(class_name) else {
        return String::new();
    };
    let Some(open_end) = block[class_pos..].find('>') else {
        return String::new();
    };
    let content_start = class_pos + open_end + 1;
    let close_start = block[content_start..]
        .find("</div>")
        .or_else(|| block[content_start..].find("</h3>"))
        .unwrap_or(block.len() - content_start);
    strip_xml_tags(&block[content_start..content_start + close_start])
}

fn html_link(block: &str) -> (String, String) {
    let search = block
        .find("gs_rt")
        .map(|pos| &block[pos..])
        .unwrap_or(block);
    if !search.contains("<a") {
        return (String::new(), html_class_text(block, "gs_rt"));
    }
    cfp_radar::markup::html_link(search)
}

fn scholar_search_url(query: &str) -> String {
    format!(
        "https://scholar.google.com/scholar?hl=en&q={}",
        simple_url_encode(query)
    )
}

async fn fetch_google_scholar_candidates(
    client: &reqwest::Client,
    query: &str,
    limit: usize,
) -> Result<Vec<serde_json::Value>, String> {
    let html = client
        .get(scholar_search_url(query))
        .header(
            "user-agent",
            "mud-blog-news-search/1.0 (+https://mud.blog/news/search)",
        )
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| format!("google-scholar: {error}"))?
        .text()
        .await
        .map_err(|error| format!("google-scholar: {error}"))?;
    let items = html
        .split("gs_r gs_or")
        .skip(1)
        .take(limit)
        .enumerate()
        .filter_map(|(index, block)| {
            let (url, title) = html_link(block);
            if title.is_empty() || safe_news_url(&url).is_empty() {
                return None;
            }
            let meta = html_class_text(block, "gs_a");
            let year = meta
                .split(|ch: char| !ch.is_ascii_digit())
                .find(|part| part.len() == 4 && (part.starts_with("19") || part.starts_with("20")))
                .unwrap_or_default()
                .to_string();
            let summary = html_class_text(block, "gs_rs");
            Some(json!({
                "id": format!("google-scholar-{}", index + 1),
                "title": title,
                "url": url,
                "source": "Google Scholar",
                "summary": if summary.is_empty() { meta } else { summary },
                "publishedAt": if year.is_empty() { String::new() } else { format!("{year}-01-01") },
                "origin": "live-search",
                "type": "paper"
            }))
        })
        .collect::<Vec<_>>();
    Ok(items)
}

fn dedupe_candidates(candidates: Vec<serde_json::Value>) -> Vec<serde_json::Value> {
    let mut seen = std::collections::HashSet::new();
    let mut unique = Vec::new();
    for candidate in candidates {
        let key = candidate["url"]
            .as_str()
            .filter(|url| !url.is_empty())
            .unwrap_or_else(|| candidate["title"].as_str().unwrap_or_default())
            .to_ascii_lowercase();
        if !key.is_empty() && seen.insert(key) {
            unique.push(candidate);
        }
    }
    unique
}

async fn news_search_handler(
    State(state): State<AppState>,
    Json(request): Json<NewsSearchRequest>,
) -> impl IntoResponse {
    if !local_api_allowed(&state, "search", 20) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({ "ok": false, "error": "Too many search requests; retry in a minute." })),
        )
            .into_response();
    }
    let query = api_query_text(&request);
    if query.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": "query required" })),
        )
            .into_response();
    }
    let searched = selected_news_sources(&request);
    if searched.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": "Select at least one news source." })),
        )
            .into_response();
    }
    let limit = request.limit.unwrap_or(9).clamp(3, 15);
    let per_source = limit.div_ceil(3).max(3);
    let query_plan = plan_local_search_query(&query, &request).await;
    let search_query = &query_plan.search_query;
    let keywords = &query_plan.keywords;
    let client = &state.search_client;
    let mut snapshot_queries = None;
    let mut snapshot_search = |source| {
        let queries = snapshot_queries.get_or_insert_with(|| {
            let terms = if query_plan.used_gemma {
                keywords.as_slice()
            } else {
                std::slice::from_ref(search_query)
            };
            terms.iter().map(|s| s.to_lowercase()).collect::<Vec<_>>()
        });
        news_snapshot::search(state.news_snapshot.as_deref(), source, queries, per_source)
    };
    let mut warnings = Vec::new();
    if let Some(warning) = query_plan.warning.clone() {
        warnings.push(warning);
    }
    let mut candidates = Vec::new();
    let mut source_status = Vec::with_capacity(searched.len());
    for &source in &searched {
        if news_snapshot::snapshot_only(source) {
            let (status, cards) = snapshot_search(source);
            source_status.push(status);
            candidates.extend(cards);
            continue;
        }
        let result = match source {
            "gdelt" => fetch_gdelt_candidates(client, search_query, per_source).await,
            "google-news-rss" => {
                fetch_google_news_candidates(client, search_query, per_source).await
            }
            "hacker-news" => fetch_hacker_news_candidates(client, search_query, per_source).await,
            "github-repositories" => {
                fetch_github_candidates(client, search_query, per_source).await
            }
            "arxiv" => fetch_arxiv_candidates(client, search_query, per_source).await,
            "huggingface-papers" => {
                fetch_huggingface_paper_candidates(client, search_query, per_source).await
            }
            "openalex" => fetch_openalex_candidates(client, search_query, per_source).await,
            "crossref" => fetch_crossref_candidates(client, search_query, per_source).await,
            "semantic-scholar" => {
                fetch_semantic_scholar_candidates(client, search_query, per_source).await
            }
            "google-scholar" => {
                fetch_google_scholar_candidates(client, search_query, per_source).await
            }
            _ => unreachable!("selected_news_sources only returns known providers"),
        };
        let error = match result {
            Ok(cards) if !cards.is_empty() => {
                source_status.push(
                    json!({"id":source,"provenance":"live","status":"ok","count":cards.len()}),
                );
                candidates.extend(cards);
                continue;
            }
            Ok(_) => None,
            Err(message) => Some(message),
        };
        let live_status = if error.is_some() {
            "error"
        } else {
            "no-matches"
        };
        let mut status = match source {
            "huggingface-papers" => {
                let (status, cards) = snapshot_search(source);
                candidates.extend(cards);
                status
            }
            "google-scholar" => {
                json!({"id":source,"provenance":"link-only","status":"link-only","url":scholar_search_url(search_query)})
            }
            _ if error.is_none() => {
                json!({"id":source,"provenance":"live","status":"no-matches","count":0})
            }
            _ => json!({"id":source,"provenance":"live","status":"error"}),
        };
        let fallback = status["provenance"] != "live";
        if fallback {
            status["liveStatus"] = json!(live_status);
        }
        if let Some(reason) = error {
            status[if fallback { "liveReason" } else { "reason" }] = json!(reason);
            warnings.push(reason);
        }
        source_status.push(status);
    }
    let candidates = normalize_selected_candidates(dedupe_candidates(candidates), keywords, limit);
    Json(json!({
        "ok": true,
        "query": query,
        "queryMode": query_plan.mode,
        "searchQuery": search_query,
        "keywords": keywords,
        "queryPlan": query_plan,
        "searched": searched,
        "sourceStatus": source_status,
        "candidates": candidates,
        "warning": if warnings.is_empty() { None::<String> } else { Some(warnings.join("; ")) }
    }))
    .into_response()
}

fn normalize_api_keywords(request: &FocusedIssueRequest) -> Vec<String> {
    let mut raw = match request.keywords.as_ref() {
        Some(serde_json::Value::String(value)) => value
            .split([',', ';'])
            .map(str::to_string)
            .collect::<Vec<_>>(),
        Some(serde_json::Value::Array(values)) => values
            .iter()
            .filter_map(|value| value.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    };
    if let Some(items) = &request.keyword {
        raw.extend(items.iter().cloned());
    }
    let mut keywords = Vec::new();
    for item in raw {
        let trimmed = item.trim();
        if trimmed.is_empty()
            || keywords
                .iter()
                .any(|keyword: &String| keyword.eq_ignore_ascii_case(trimmed))
        {
            continue;
        }
        keywords.push(trimmed.chars().take(160).collect());
        if keywords.len() == 6 {
            break;
        }
    }
    keywords.truncate(6);
    keywords
}

fn ranked_post_sources(
    posts: &[Post],
    keywords: &[String],
    limit: usize,
) -> Vec<serde_json::Value> {
    let mut ranked = posts
        .iter()
        .filter(|post| post.folder == "news")
        .map(|post| {
            let haystack = format!(
                "{} {} {} {}",
                post.title, post.excerpt, post.tags_label, post.body
            )
            .to_lowercase();
            let score = keywords
                .iter()
                .map(|keyword| keyword_score(&haystack, keyword))
                .sum::<f32>();
            (score, post)
        })
        .collect::<Vec<_>>();
    ranked.sort_by(|(left, _), (right, _)| right.total_cmp(left));
    ranked
        .into_iter()
        .take(limit)
        .map(|(score, post)| {
            json!({
                "title": post.title,
                "summary": post.excerpt,
                "url": post.url,
                "source": "blog news archive",
                "publishedAt": post.date,
                "score": (score * 100.0).round() / 100.0
            })
        })
        .collect()
}

fn keyword_score(haystack: &str, keyword: &str) -> f32 {
    let needle = keyword.to_lowercase();
    let mut score = if haystack.contains(&needle) { 5.0 } else { 0.0 };
    for token in needle.split_whitespace().filter(|token| token.len() > 2) {
        if haystack.contains(token) {
            score += 1.5;
        }
    }
    if score == 0.0 { 0.25 } else { score }
}

async fn post_handler(
    State(state): State<AppState>,
    AxumPath(slug): AxumPath<String>,
) -> impl IntoResponse {
    let Some(post) = state.posts.iter().find(|post| post.slug == slug) else {
        return (StatusCode::NOT_FOUND, Html(render_not_found_page())).into_response();
    };
    if post.folder == "cfp" {
        return axum::response::Redirect::permanent(CFP_URL).into_response();
    }
    match render_post_page(post, &state.posts) {
        Ok(html) => Html(html).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

pub async fn serve(
    posts_dir: impl AsRef<Path>,
    dist_dir: impl AsRef<Path>,
    host: &str,
    port: u16,
) -> BlogResult<()> {
    let build = build_static_site(posts_dir, dist_dir.as_ref()).await?;
    let app = router(build.posts, dist_dir.as_ref())?;
    let listener = TcpListener::bind((host, port)).await?;
    println!("mud-blog listening on http://{}:{}/", host, port);
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

#[cfg(test)]
mod news_api_tests {
    use super::*;

    #[test]
    fn local_preview_accepts_browser_keyword_arrays_and_bounds_sources() {
        let request: FocusedIssueRequest =
            serde_json::from_value(json!({"keywords": ["open RAN", "x".repeat(1000)]})).unwrap();
        let keywords = normalize_api_keywords(&request);
        assert_eq!(keywords[0], "open RAN");
        assert_eq!(keywords[1].len(), 160);
        let search: NewsSearchRequest = serde_json::from_value(
            json!({"sources": ["arxiv", "arxiv"], "query": "x".repeat(1000)}),
        )
        .unwrap();
        assert_eq!(selected_news_sources(&search), vec!["arxiv"]);
        assert_eq!(api_query_text(&search).len(), 160);
        let sources = normalize_selected_candidates(
            vec![
                json!({"url":"javascript:alert(1)", "thumbnail":"data:text/html,unsafe", "title":"x".repeat(500)}),
            ],
            &keywords,
            1,
        );
        assert_eq!(sources[0]["url"], "");
        assert_eq!(sources[0]["title"].as_str().unwrap().len(), 220);
        assert!(
            sources[0]["thumbnail"]
                .as_str()
                .unwrap()
                .starts_with("/assets/news/")
        );
    }

    #[test]
    fn local_preview_caps_aggregate_draft_calls() {
        let state = AppState {
            posts: Arc::new(vec![]),
            archive_json: Arc::new("[]".into()),
            news_snapshot: None,
            search_client: reqwest::Client::new(),
            api_windows: Arc::new(Mutex::new(HashMap::new())),
        };
        for _ in 0..6 {
            assert!(local_api_allowed(&state, "draft", 6));
        }
        assert!(!local_api_allowed(&state, "draft", 6));
        assert!(local_api_allowed(&state, "search", 20));
    }
}
