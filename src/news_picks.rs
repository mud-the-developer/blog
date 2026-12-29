//! Daily news picks: a few items, each explained by a drawing assembled from reusable parts.
//!
//! `scripts/news_picks.py` writes one JSON file per day. The parts live in
//! `templates/news_figures.svg`; this module validates a file and lays the parts out.

use std::{fmt::Write, fs, path::Path};

use serde::Deserialize;
use time::Date;

use crate::{BlogResult, issue_day, xml_escape};

pub const DIR: &str = "data/news/picks";
/// `/news/` returns to the collected digest when the picks fall further behind than this.
const FRESH_DAYS: i64 = 3;
const LABEL_LIMIT: usize = 28;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Issue {
    version: u8,
    #[serde(with = "issue_day")]
    pub date: Date,
    pub considered: usize,
    pub picks: Vec<Pick>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pick {
    pub url: String,
    pub title: String,
    pub source: String,
    #[serde(with = "issue_day")]
    pub published: Date,
    pub kind: String,
    pub topic: Topic,
    pub headline: String,
    pub line: String,
    pub why: String,
    pub method: String,
    pub tested: String,
    pub missing: String,
    figure: Figure,
    metric: Option<Metric>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Topic {
    Network,
    Input,
    Model,
    Compression,
    Hardware,
}

impl Topic {
    const ALL: [Self; 5] = [
        Self::Network,
        Self::Input,
        Self::Model,
        Self::Compression,
        Self::Hardware,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Network => "Network",
            Self::Input => "Input",
            Self::Model => "Model",
            Self::Compression => "Compression",
            Self::Hardware => "Hardware",
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Icon {
    Antenna,
    Battery,
    Chip,
    Clock,
    Code,
    Data,
    Model,
    Phone,
    Pin,
    Robot,
    Satellite,
    Sensor,
    Server,
    Storage,
}

impl Icon {
    fn symbol(self) -> &'static str {
        match self {
            Self::Antenna => "nf-antenna",
            Self::Battery => "nf-battery",
            Self::Chip => "nf-chip",
            Self::Clock => "nf-clock",
            Self::Code => "nf-code",
            Self::Data => "nf-data",
            Self::Model => "nf-model",
            Self::Phone => "nf-phone",
            Self::Pin => "nf-pin",
            Self::Robot => "nf-robot",
            Self::Satellite => "nf-satellite",
            Self::Sensor => "nf-sensor",
            Self::Server => "nf-server",
            Self::Storage => "nf-storage",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Choice {
    label: String,
    icon: Icon,
}

/// What is left of the grid in a `Reduce` drawing.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Shape {
    /// Thin routes through it.
    Paths,
    /// Scattered cells that matter.
    Few,
    /// Everything, packed into less room.
    Compact,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
enum Figure {
    Reduce {
        shape: Shape,
        before: String,
        after: String,
    },
    Level {
        before: String,
        after: String,
    },
    Steps {
        first: String,
        first_icon: Icon,
        second: String,
        second_icon: Icon,
        third: String,
        third_icon: Icon,
    },
    Slots {
        before: String,
        after: String,
        active: String,
    },
    Route {
        input: String,
        input_icon: Icon,
        chooser: String,
        options: Vec<Choice>,
    },
    Assist {
        main: String,
        main_icon: Icon,
        side: String,
        side_icon: Icon,
        feeds: String,
        out: String,
    },
    Split {
        left: String,
        left_icon: Icon,
        right: String,
        right_icon: Icon,
        crosses: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Direction {
    Less,
    More,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
enum Metric {
    Change {
        label: String,
        low: f64,
        high: f64,
        direction: Direction,
        upto: bool,
        tradeoff: bool,
    },
    Share {
        label: String,
        value: f64,
    },
    Pair {
        label: String,
        new: f64,
        old: f64,
        unit: String,
        old_name: String,
    },
}

/// Every issue, newest first. A malformed file is an error: it would publish a broken page.
pub fn load(dir: &Path) -> BlogResult<Vec<Issue>> {
    let mut issues = Vec::new();
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(issues),
        Err(error) => return Err(error.into()),
    };
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        let issue = parse(&fs::read_to_string(&path)?)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        if path.file_stem().and_then(|stem| stem.to_str()) != Some(&issue.date.to_string()) {
            return Err(format!("{}: file name and date differ", path.display()).into());
        }
        issues.push(issue);
    }
    issues.sort_unstable_by_key(|issue| std::cmp::Reverse(issue.date));
    Ok(issues)
}

fn parse(raw: &str) -> BlogResult<Issue> {
    let issue: Issue = serde_json::from_str(raw)?;
    if issue.version != 1 || !(1..=5).contains(&issue.picks.len()) {
        return Err("unsupported version or number of picks".into());
    }
    for pick in &issue.picks {
        pick.validate()
            .map_err(|error| format!("{}: {error}", pick.title))?;
    }
    Ok(issue)
}

/// The issue `/news/` should show, given the date of the newest collected digest.
pub fn current(issues: &[Issue], newest_digest: Option<Date>) -> Option<&Issue> {
    issues.first().filter(|issue| {
        newest_digest.is_none_or(|day| (day - issue.date).whole_days() <= FRESH_DAYS)
    })
}

impl Issue {
    pub fn url(&self) -> String {
        format!("/news/{}/", self.date)
    }

    pub fn day(&self) -> String {
        format!(
            "{} {} {}",
            self.date.day(),
            self.date.month(),
            self.date.year()
        )
    }

    /// One line for the home page and feed.
    pub fn summary(&self) -> String {
        match self.picks.len() {
            1 => self.picks[0].headline.clone(),
            count => format!("{}, and {} more", self.picks[0].headline, count - 1),
        }
    }

    /// Each topic with the positions of its picks, counted from one.
    pub fn topics(&self) -> Vec<(&'static str, Vec<usize>)> {
        Topic::ALL
            .map(|topic| {
                let picks = self.picks.iter().enumerate();
                let numbers = picks
                    .filter(|(_, pick)| pick.topic == topic)
                    .map(|(index, _)| index + 1);
                (topic.name(), numbers.collect())
            })
            .into()
    }
}

impl Pick {
    fn validate(&self) -> Result<(), String> {
        let url = reqwest::Url::parse(&self.url).map_err(|error| error.to_string())?;
        let path = url.path();
        let known = match url.host_str() {
            Some("arxiv.org") => path.starts_with("/abs/"),
            Some("github.com") => path.split('/').filter(|part| !part.is_empty()).count() == 2,
            _ => false,
        };
        let bare = url.username().is_empty()
            && url.password().is_none()
            && url.port().is_none()
            && url.query().is_none()
            && url.fragment().is_none();
        if url.scheme() != "https" || !known || !bare {
            return Err(format!("unexpected address {}", self.url));
        }
        let text = [
            &self.title,
            &self.source,
            &self.kind,
            &self.headline,
            &self.line,
            &self.why,
            &self.method,
            &self.tested,
            &self.missing,
        ];
        if text
            .iter()
            .any(|value| value.trim().is_empty() || value.chars().any(char::is_control))
        {
            return Err("empty text or a control character".into());
        }
        for label in self.figure.labels() {
            if label.trim().is_empty()
                || label.chars().count() > LABEL_LIMIT
                || label.chars().any(char::is_control)
            {
                return Err(format!("unusable label {label:?}"));
            }
        }
        if let Figure::Route { options, .. } = &self.figure
            && !(2..=4).contains(&options.len())
        {
            return Err("a route needs two to four options".into());
        }
        match &self.metric {
            Some(Metric::Change {
                low,
                high,
                direction,
                ..
            }) if !(0.0 < *low && low <= high && high.is_finite())
                || (*direction == Direction::Less && *high > 100.0) =>
            {
                Err("impossible change".into())
            }
            Some(Metric::Share { value, .. }) if !(0.0 < *value && *value <= 100.0) => {
                Err("impossible share".into())
            }
            Some(Metric::Pair { new, old, .. })
                if !(*new >= 0.0 && *old >= 0.0 && (new + old).is_finite() && new + old > 0.0) =>
            {
                Err("impossible comparison".into())
            }
            _ => Ok(()),
        }
    }

    pub fn figure_svg(&self) -> String {
        format!(
            r#"<svg class="nf" viewBox="0 0 520 270" role="img" aria-label="{}">{}</svg>"#,
            xml_escape(&self.line),
            self.figure.body()
        )
    }

    pub fn metric_html(&self) -> String {
        self.metric.as_ref().map(Metric::html).unwrap_or_default()
    }
}

impl Metric {
    fn html(&self) -> String {
        match self {
            Self::Change {
                label,
                low,
                high,
                direction,
                upto,
                tradeoff,
            } => {
                let range = if low == high {
                    format!("{high}%")
                } else {
                    format!("{low}–{high}%")
                };
                let (word, solid, faint) = match direction {
                    Direction::Less => ("less", 100.0 - high, high - low),
                    // The old amount is quiet, the gain is the accent.
                    Direction::More => {
                        ("more", 1e4 / (100.0 + high), 100.0 * high / (100.0 + high))
                    }
                };
                format!(
                    r#"<div class="np-metric{}{}"><p><strong>{}{range} {word}</strong> {}{}</p><div class="np-bar" aria-hidden="true"><i style="width:{solid:.1}%"></i><u style="width:{faint:.1}%"></u></div></div>"#,
                    if *tradeoff { " np-cost" } else { "" },
                    if *direction == Direction::More {
                        " np-gain"
                    } else {
                        ""
                    },
                    if *upto { "Up to " } else { "" },
                    xml_escape(label),
                    if *tradeoff { ", the trade-off" } else { "" },
                )
            }
            Self::Share { label, value } => format!(
                r#"<div class="np-metric"><p><strong>{value}%</strong> of {}</p><div class="np-bar" aria-hidden="true"><i style="width:{value:.1}%"></i></div></div>"#,
                xml_escape(label),
            ),
            Self::Pair {
                label,
                new,
                old,
                unit,
                old_name,
            } => {
                let top = new.max(*old);
                let unit = match unit.as_str() {
                    "" | "%" => unit.clone(),
                    unit => format!(" {}", xml_escape(unit)),
                };
                format!(
                    r#"<div class="np-metric"><p><strong>{new}{unit}</strong> {}</p><div class="np-bar" aria-hidden="true"><i style="width:{:.1}%"></i></div><div class="np-bar np-old" aria-hidden="true"><i style="width:{:.1}%"></i></div><p class="np-old">{}: {old}{unit}</p></div>"#,
                    xml_escape(label),
                    100.0 * new / top,
                    100.0 * old / top,
                    xml_escape(old_name),
                )
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Anchor {
    Start,
    Middle,
    End,
}

/// A label broken at spaces, `width` characters per line, starting at baseline `y`.
fn text(x: f64, y: f64, label: &str, class: &str, anchor: Anchor, width: usize) -> String {
    let mut lines: Vec<String> = Vec::new();
    for word in label.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.chars().count() + word.chars().count() < width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    let anchor = match anchor {
        Anchor::Start => "start",
        Anchor::Middle => "middle",
        Anchor::End => "end",
    };
    let mut out = format!(r#"<text class="{class}" text-anchor="{anchor}">"#);
    for (index, line) in lines.iter().enumerate() {
        let y = y + 20.0 * index as f64;
        let _ = write!(
            out,
            r#"<tspan x="{x}" y="{y}">{}</tspan>"#,
            xml_escape(line)
        );
    }
    out + "</text>"
}

/// Beside an icon: the same label, centred on `y` whatever its number of lines.
fn beside(x: f64, y: f64, label: &str, class: &str, anchor: Anchor, width: usize) -> String {
    let lines = text(0.0, 0.0, label, "", anchor, width)
        .matches("<tspan")
        .count();
    text(
        x,
        y + 5.0 - 10.0 * (lines.max(1) - 1) as f64,
        label,
        class,
        anchor,
        width,
    )
}

fn icon(kind: Icon, x: f64, y: f64, scale: f64, on: bool) -> String {
    let size = 88.0 * scale;
    format!(
        r##"<use class="nf-icon{}" href="#{}" x="{:.1}" y="{:.1}" width="{size:.1}" height="{size:.1}" filter="url(#nf-shadow)"/>"##,
        if on { " nf-on" } else { "" },
        kind.symbol(),
        x - size / 2.0,
        y - size / 2.0,
    )
}

fn arrow(path: &str, on: bool) -> String {
    if on {
        format!(r#"<path class="nf-line" d="{path}" marker-end="url(#nf-arrow)"/>"#)
    } else {
        format!(r#"<path class="nf-line nf-quiet" d="{path}" marker-end="url(#nf-arrow-quiet)"/>"#)
    }
}

impl Figure {
    fn labels(&self) -> Vec<&str> {
        match self {
            Self::Reduce { before, after, .. } | Self::Level { before, after } => {
                vec![before, after]
            }
            Self::Steps {
                first,
                second,
                third,
                ..
            } => vec![first, second, third],
            Self::Slots {
                before,
                after,
                active,
            } => vec![before, after, active],
            Self::Route {
                input,
                chooser,
                options,
                ..
            } => [input, chooser]
                .into_iter()
                .chain(options.iter().map(|option| &option.label))
                .map(String::as_str)
                .collect(),
            Self::Assist {
                main,
                side,
                feeds,
                out,
                ..
            } => vec![main, side, feeds, out],
            Self::Split {
                left,
                right,
                crosses,
                ..
            } => vec![left, right, crosses],
        }
    }

    fn body(&self) -> String {
        match self {
            Self::Reduce {
                shape,
                before,
                after,
            } => reduce(*shape, before, after),
            Self::Level { before, after } => level(before, after),
            Self::Steps {
                first,
                first_icon,
                second,
                second_icon,
                third,
                third_icon,
            } => [
                arrow("M136 106H206", true),
                arrow("M308 106H378", true),
                icon(*first_icon, 86.0, 106.0, 1.05, false),
                icon(*second_icon, 258.0, 106.0, 1.05, false),
                icon(*third_icon, 430.0, 106.0, 1.05, true),
                text(86.0, 178.0, first, "nf-label", Anchor::Middle, 15),
                text(258.0, 178.0, second, "nf-label", Anchor::Middle, 15),
                text(430.0, 178.0, third, "nf-label nf-key", Anchor::Middle, 15),
            ]
            .concat(),
            Self::Slots {
                before,
                after,
                active,
            } => slots(before, after, active),
            Self::Route {
                input,
                input_icon,
                chooser,
                options,
            } => route(input, *input_icon, chooser, options),
            Self::Assist {
                main,
                main_icon,
                side,
                side_icon,
                feeds,
                out,
            } => [
                arrow("M260 182V126", true),
                arrow("M310 76H390", true),
                icon(*main_icon, 260.0, 76.0, 1.12, false),
                icon(*side_icon, 260.0, 216.0, 0.86, true),
                beside(202.0, 76.0, main, "nf-label", Anchor::End, 15),
                beside(214.0, 216.0, side, "nf-label nf-key", Anchor::End, 15),
                text(274.0, 172.0, feeds, "nf-label", Anchor::Start, 25),
                r#"<g filter="url(#nf-shadow)"><circle class="nf-b" cx="424" cy="76" r="27"/><path class="nf-tick" d="M412 76L421 85L437 67"/></g>"#.into(),
                text(424.0, 126.0, out, "nf-label nf-key", Anchor::Middle, 17),
            ]
            .concat(),
            Self::Split {
                left,
                left_icon,
                right,
                right_icon,
                crosses,
            } => [
                arrow("M172 112H346", true),
                icon(*left_icon, 112.0, 112.0, 1.3, false),
                icon(*right_icon, 408.0, 112.0, 1.3, true),
                text(260.0, 140.0, crosses, "nf-label", Anchor::Middle, 17),
                text(112.0, 194.0, left, "nf-label", Anchor::Middle, 19),
                text(408.0, 194.0, right, "nf-label nf-key", Anchor::Middle, 19),
            ]
            .concat(),
        }
    }
}

/// A full grid beside what is left of it.
fn reduce(shape: Shape, before: &str, after: &str) -> String {
    const COLUMNS: usize = 11;
    const ROWS: usize = 9;
    const STEP: usize = 19;
    const TOP: usize = 30;
    const LEFT: [usize; 2] = [32, 298];
    // Rows kept in each column.
    const PATHS: [&[usize]; COLUMNS] = [
        &[4],
        &[3, 4, 5],
        &[2, 4, 5],
        &[1, 4, 6],
        &[0, 4, 7],
        &[1, 4, 7],
        &[1, 4, 8],
        &[2, 4, 7],
        &[3, 4, 6],
        &[3, 4, 5],
        &[4],
    ];
    const FEW: [&[usize]; COLUMNS] = [
        &[6],
        &[1],
        &[],
        &[4, 7],
        &[2],
        &[],
        &[5],
        &[0, 3],
        &[7],
        &[],
        &[2, 5],
    ];
    const BLOCK: &[usize] = &[2, 3, 4, 5, 6];
    let kept = |column: usize, row: usize| match shape {
        Shape::Paths => PATHS[column].contains(&row),
        Shape::Few => FEW[column].contains(&row),
        Shape::Compact => (3..8).contains(&column) && BLOCK.contains(&row),
    };
    let mut out = String::new();
    if matches!(shape, Shape::Paths) {
        for route in ["0 76H190", "0 76L76 0L190 76", "0 76L114 152L190 76"] {
            let _ = write!(
                out,
                r#"<path class="nf-trace" transform="translate({} {TOP})" d="M{route}"/>"#,
                LEFT[1]
            );
        }
    }
    for (side, left) in LEFT.into_iter().enumerate() {
        for column in 0..COLUMNS {
            for row in 0..ROWS {
                let (class, radius) = match (side, kept(column, row)) {
                    (0, _) => ("nf-old", "6.2"),
                    (_, true) => ("nf-new", "6.2"),
                    _ => ("nf-ghost", "2"),
                };
                let (x, y) = (left + column * STEP, TOP + row * STEP);
                let _ = write!(
                    out,
                    r#"<circle class="{class}" cx="{x}" cy="{y}" r="{radius}"/>"#
                );
            }
        }
    }
    out + &arrow("M245 106H275", true)
        + &text(127.0, 222.0, before, "nf-label", Anchor::Middle, 23)
        + &text(393.0, 222.0, after, "nf-label nf-key", Anchor::Middle, 23)
}

/// The same total, first in uneven bars and then shared out evenly.
fn level(before: &str, after: &str) -> String {
    const UNEVEN: [usize; 7] = [56, 132, 36, 108, 148, 62, 88];
    const EVEN: usize = 90;
    const BASE: usize = 188;
    let mut out = String::new();
    for (index, height) in UNEVEN.into_iter().enumerate() {
        for (left, height, class) in [(32, height, "nf-old"), (298, EVEN, "nf-new")] {
            let (x, y) = (left + index * 28, BASE - height);
            let _ = write!(
                out,
                r#"<rect class="{class}" x="{x}" y="{y}" width="21" height="{height}" rx="5"/>"#
            );
        }
    }
    out += r#"<path class="nf-line nf-quiet" d="M26 98H227M292 98H493"/>"#;
    out + &arrow("M245 143H275", true)
        + &text(127.0, 222.0, before, "nf-label", Anchor::Middle, 23)
        + &text(393.0, 222.0, after, "nf-label nf-key", Anchor::Middle, 23)
}

/// The same span of time twice: busy throughout, then gathered into two bursts.
fn slots(before: &str, after: &str, active: &str) -> String {
    const COUNT: usize = 16;
    const STEP: usize = 26;
    const LEFT: usize = 53;
    const BEFORE: &[usize] = &[5, 10];
    const AFTER: &[usize] = &[4, 5, 6, 7, 13, 14, 15];
    let mut out = String::new();
    for (y, name, idle, busy, class) in [
        (54, before, BEFORE, "nf-old", "nf-label"),
        (160, after, AFTER, "nf-new", "nf-label nf-key"),
    ] {
        out += &text(
            LEFT as f64,
            f64::from(y) - 14.0,
            name,
            class,
            Anchor::Start,
            40,
        );
        for slot in 0..COUNT {
            let class = if idle.contains(&slot) {
                "nf-hole"
            } else {
                busy
            };
            let x = LEFT + slot * STEP;
            let _ = write!(
                out,
                r#"<rect class="{class}" x="{x}" y="{y}" width="21" height="44" rx="5"/>"#
            );
        }
    }
    out += r#"<rect class="nf-new" x="53" y="230" width="13" height="13" rx="3"/><rect class="nf-hole" x="318" y="230" width="13" height="13" rx="3"/>"#;
    out += &text(73.0, 242.0, active, "nf-label", Anchor::Start, 40);
    out += &text(338.0, 242.0, "Idle", "nf-label", Anchor::Start, 40);
    out += &text(425.0, 242.0, "Time", "nf-label", Anchor::End, 40);
    out + &arrow("M432 237H466", false)
}

/// One input, a chooser, and the places it can send that input.
fn route(input: &str, input_icon: Icon, chooser: &str, options: &[Choice]) -> String {
    const MIDDLE: f64 = 122.0;
    let (rows, scale): (&[f64], f64) = match options.len() {
        2 => (&[72.0, 188.0], 0.92),
        3 => (&[46.0, 130.0, 214.0], 0.78),
        _ => (&[36.0, 102.0, 168.0, 234.0], 0.6),
    };
    let edge = 308.0 - 38.0 * scale;
    let mut out = String::new();
    for (index, (option, y)) in options.iter().zip(rows).enumerate() {
        let first = index == 0;
        out += &arrow(
            &format!("M226 {MIDDLE}C258 {MIDDLE} 240 {y} {:.1} {y}", edge - 6.0),
            first,
        );
        out += &icon(option.icon, 308.0, *y, scale, first);
        let class = if first { "nf-label nf-key" } else { "nf-label" };
        out += &beside(
            318.0 + 38.0 * scale,
            *y,
            &option.label,
            class,
            Anchor::Start,
            15,
        );
    }
    out += &arrow("M100 122H150", true);
    out += &icon(input_icon, 64.0, MIDDLE, 0.8, false);
    out += &text(64.0, MIDDLE + 56.0, input, "nf-label", Anchor::Middle, 12);
    out += r#"<g filter="url(#nf-shadow)"><path class="nf-b" d="M190 86L226 122L190 158L154 122Z"/><path class="nf-fork" d="M178 122H190M190 122L201 112M190 122L201 132"/></g>"#;
    out + &text(
        190.0,
        MIDDLE + 60.0,
        chooser,
        "nf-label",
        Anchor::Middle,
        12,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::date;

    const LONG: &str = "Abcdefghijkl mnopqrst uvwxyz";

    fn issue(figure: &str, metric: &str) -> String {
        format!(
            r#"{{"version":1,"date":"2026-12-29","considered":61,"picks":[{{"url":"https://arxiv.org/abs/2612.42657","title":"T","source":"arXiv","published":"2026-12-26","kind":"Paper","topic":"Network","headline":"H","line":"A <b> & c","why":"W","method":"M","tested":"T","missing":"N","figure":{figure},"metric":{metric}}}]}}"#
        )
    }

    fn figures(label: &str) -> [String; 7] {
        [
            format!(r#"{{"type":"reduce","shape":"paths","before":"{label}","after":"{label}"}}"#),
            format!(r#"{{"type":"level","before":"{label}","after":"{label}"}}"#),
            format!(
                r#"{{"type":"steps","first":"{label}","first_icon":"clock","second":"{label}","second_icon":"code","third":"{label}","third_icon":"satellite"}}"#
            ),
            format!(
                r#"{{"type":"slots","before":"{label}","after":"{label}","active":"{label}"}}"#
            ),
            format!(
                r#"{{"type":"route","input":"{label}","input_icon":"phone","chooser":"{label}","options":[{{"label":"{label}","icon":"chip"}},{{"label":"{label}","icon":"robot"}}]}}"#
            ),
            format!(
                r#"{{"type":"assist","main":"{label}","main_icon":"model","side":"{label}","side_icon":"storage","feeds":"{label}","out":"{label}"}}"#
            ),
            format!(
                r#"{{"type":"split","left":"{label}","left_icon":"phone","right":"{label}","right_icon":"server","crosses":"{label}"}}"#
            ),
        ]
    }

    #[test]
    fn every_drawing_escapes_its_labels_and_uses_known_parts() {
        let sprite = include_str!("../templates/news_figures.svg");
        for figure in figures("a<i>&b") {
            let issue = parse(&issue(&figure, "null")).unwrap();
            let svg = issue.picks[0].figure_svg();
            assert!(
                !svg.contains("<i>") && svg.contains("a&lt;i&gt;&amp;b"),
                "{svg}"
            );
            assert!(svg.contains(r#"aria-label="A &lt;b&gt; &amp; c""#));
            for part in svg.split("#nf-").skip(1) {
                let name = part.split(['"', ')']).next().unwrap();
                assert!(sprite.contains(&format!(r#"id="nf-{name}""#)), "{name}");
            }
        }
        for figure in figures(LONG) {
            assert!(parse(&issue(&figure, "null")).is_ok());
        }
        for figure in figures(&format!("{LONG}!")) {
            assert!(parse(&issue(&figure, "null")).is_err());
        }
    }

    #[test]
    fn rejects_what_the_page_could_not_show_safely() {
        let good = issue(&figures("a")[0], "null");
        assert!(parse(&good).is_ok());
        for (from, to) in [
            (
                "https://arxiv.org/abs/2612.42657",
                "http://arxiv.org/abs/2612.42657",
            ),
            (
                "https://arxiv.org/abs/2612.42657",
                "https://arxiv.org.evil.test/abs/1",
            ),
            (
                "https://arxiv.org/abs/2612.42657",
                "https://user@arxiv.org/abs/2612.42657",
            ),
            ("https://arxiv.org/abs/2612.42657", "https://github.com/one"),
            ("https://arxiv.org/abs/2612.42657", "javascript:alert(1)"),
            (r#""headline":"H""#, r#""headline":" ""#),
            (r#""headline":"H""#, r#""headline":"a\u0007""#),
            (r#""type":"reduce""#, r#""type":"photo""#),
            (r#""topic":"Network""#, r#""topic":"Gossip""#),
            (r#""version":1"#, r#""version":2"#),
        ] {
            assert!(
                good.contains(from) && parse(&good.replace(from, to)).is_err(),
                "{to}"
            );
        }
        for metric in [
            r#"{"type":"change","label":"a","low":5,"high":3,"direction":"less","upto":false,"tradeoff":false}"#,
            r#"{"type":"change","label":"a","low":5,"high":130,"direction":"less","upto":false,"tradeoff":false}"#,
            r#"{"type":"share","label":"a","value":101}"#,
            r#"{"type":"pair","label":"a","new":0,"old":0,"unit":"%","old_name":"b"}"#,
        ] {
            assert!(parse(&issue(&figures("a")[0], metric)).is_err(), "{metric}");
        }
    }

    #[test]
    fn metrics_state_direction_range_and_cost() {
        let html =
            |metric: &str| parse(&issue(&figures("a")[0], metric)).unwrap().picks[0].metric_html();
        let less = html(
            r#"{"type":"change","label":"GPU energy","low":41,"high":53,"direction":"less","upto":false,"tradeoff":false}"#,
        );
        assert!(
            less.contains("41–53% less")
                && less.contains(r#"<i style="width:47.0%"></i><u style="width:12.0%">"#)
        );
        let cost = html(
            r#"{"type":"change","label":"speed","low":5,"high":5,"direction":"less","upto":true,"tradeoff":true}"#,
        );
        assert!(cost.contains("Up to 5% less") && cost.contains("speed, the trade-off"));
        let more = html(
            r#"{"type":"change","label":"cells","low":300,"high":300,"direction":"more","upto":false,"tradeoff":false}"#,
        );
        assert!(more.contains(r#"<i style="width:25.0%"></i><u style="width:75.0%">"#));
        let share = html(r#"{"type":"share","label":"lost accuracy","value":87}"#);
        assert!(share.contains("<strong>87%</strong> of lost accuracy"));
        let pair = html(
            r#"{"type":"pair","label":"cost","new":3.6,"old":8.7,"unit":"%","old_name":"Best <fixed>"}"#,
        );
        assert!(
            pair.contains("<strong>3.6%</strong>") && pair.contains("Best &lt;fixed&gt;: 8.7%")
        );
    }

    #[test]
    fn picks_give_way_to_the_digest_only_when_they_fall_behind() {
        let issues = [parse(&issue(&figures("a")[0], "null")).unwrap()];
        assert!(current(&issues, Some(date!(2027 - 01 - 01))).is_some());
        assert!(current(&issues, Some(date!(2027 - 01 - 02))).is_none());
        assert!(current(&issues, Some(date!(2026 - 12 - 20))).is_some());
        assert!(current(&issues, None).is_some());
        assert!(current(&[], None).is_none());
    }

    #[test]
    fn published_files_are_valid() {
        load(Path::new(DIR)).unwrap();
    }
}
