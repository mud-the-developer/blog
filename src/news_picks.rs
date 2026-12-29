//! Weekly news picks: a few items, each explained by a drawing assembled from reusable parts.
//!
//! `scripts/news_picks.py` writes one JSON file per week, dated on the Monday after it. The parts live in
//! `templates/news_figures.svg`; this module validates a file and lays the parts out.

use std::{fmt::Write, fs, path::Path};

use serde::Deserialize;
use time::Date;

use crate::{BlogResult, issue_day, xml_escape};

pub const DIR: &str = "data/news/picks";
/// `/news/` returns to the collected digest when the picks fall further behind than this.
/// Both appear on Mondays, so one missed week is tolerated.
const FRESH_DAYS: i64 = 10;
const LABEL_LIMIT: usize = 28;
/// Written by `scripts/news-figures/build.py`, one symbol per line.
const SPRITE: &str = include_str!("../templates/news_figures.svg");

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

macro_rules! icons {
    ($($name:ident $symbol:literal),+ $(,)?) => {
        /// The parts a news file may name. Each is a symbol of the sprite.
        #[derive(Debug, Clone, Copy, Deserialize)]
        #[serde(rename_all = "lowercase")]
        enum Icon { $($name),+ }

        impl Icon {
            #[cfg(test)]
            const SYMBOLS: &[&str] = &[$($symbol),+];

            fn symbol(self) -> &'static str {
                match self { $(Self::$name => $symbol),+ }
            }
        }
    };
}

icons! {
    Antenna "antenna",
    Battery "battery",
    Car "car",
    Chip "chip",
    Clock "clock",
    Cloud "cloud",
    Code "code",
    Data "data",
    Drone "drone",
    Gauge "gauge",
    Gpu "gpu",
    Laptop "laptop",
    Lock "lock",
    Memory "memory",
    Model "model",
    Phone "phone",
    Pin "pin",
    Robot "robot",
    Router "router",
    Satellite "satellite",
    Sensor "sensor",
    Server "server",
    Spectrum "spectrum",
    Storage "storage",
    Tower "tower",
    User "user",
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

/// The layer a `Layers` drawing is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Focus {
    Top,
    Middle,
    Bottom,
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
    Loop {
        first: String,
        first_icon: Icon,
        second: String,
        second_icon: Icon,
        third: String,
        third_icon: Icon,
    },
    Layers {
        focus: Focus,
        top: String,
        middle: String,
        bottom: String,
    },
    Beam {
        source: String,
        beam: String,
        target: String,
        target_icon: Icon,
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
    let issue = parse_unbounded(raw)?;
    if !(1..=10).contains(&issue.picks.len()) {
        return Err("an issue has one to ten picks".into());
    }
    Ok(issue)
}

/// A valid issue of any length, such as the sheet that shows every drawing.
pub fn parse_unbounded(raw: &str) -> BlogResult<Issue> {
    let issue: Issue = serde_json::from_str(raw)?;
    if issue.version != 1 {
        return Err("unsupported version".into());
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

    /// The seven days before the issue came out, such as "21–27 December 2026".
    pub fn week(&self) -> String {
        let (first, last) = (
            self.date - time::Duration::days(7),
            self.date - time::Duration::days(1),
        );
        let end = format!("{} {} {}", last.day(), last.month(), last.year());
        if first.year() != last.year() {
            format!("{} {} {} – {end}", first.day(), first.month(), first.year())
        } else if first.month() != last.month() {
            format!("{} {} – {end}", first.day(), first.month())
        } else {
            format!("{}–{end}", first.day())
        }
    }

    /// One line for the home page and feed.
    pub fn summary(&self) -> String {
        match self.picks.len() {
            1 => self.picks[0].headline.clone(),
            count => format!("{}, and {} more", self.picks[0].headline, count - 1),
        }
    }

    /// The sprite with only the parts this issue draws.
    pub fn sprite(&self) -> String {
        let drawn: String = self.picks.iter().map(Pick::figure_svg).collect();
        let mut out = String::new();
        for line in SPRITE.lines() {
            let symbol = line
                .strip_prefix("<symbol id=\"")
                .and_then(|rest| rest.split('"').next());
            if symbol.is_none_or(|id| drawn.contains(&format!("\"#{id}\""))) {
                out.push_str(line);
                out.push('\n');
            }
        }
        out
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

/// A part of the sprite in a square of `size` around a point. `on` marks the one that matters.
fn part(symbol: &str, x: f64, y: f64, size: f64, on: bool) -> String {
    let state = if on { " nf-on" } else { "" };
    // The finest detail needs room: brushed metal shows from about 48 px.
    let room = match size {
        ..90.0 => " nf-small",
        138.0.. => " nf-large",
        _ => "",
    };
    format!(
        r##"<use class="nf-part{state}{room}" href="#nf-{symbol}" x="{:.1}" y="{:.1}" width="{size}" height="{size}"/>"##,
        x - size / 2.0,
        y - size / 2.0,
    )
}

fn icon(kind: Icon, x: f64, y: f64, size: f64, on: bool) -> String {
    part(kind.symbol(), x, y, size, on)
}

fn arrow(path: &str, on: bool) -> String {
    if on {
        format!(r#"<path class="nf-line" d="{path}" marker-end="url(#nf-arrow)"/>"#)
    } else {
        format!(r#"<path class="nf-line nf-quiet" d="{path}" marker-end="url(#nf-arrow-quiet)"/>"#)
    }
}

/// The outline of a rounded square, to be joined with others in one path.
fn tile(x: f64, y: f64, size: f64) -> String {
    let radius = size * 0.24;
    let side = size - 2.0 * radius;
    format!(
        "M{:.1} {y:.1}h{side:.1}a{radius:.1} {radius:.1} 0 0 1 {radius:.1} {radius:.1}v{side:.1}a{radius:.1} {radius:.1} 0 0 1-{radius:.1} {radius:.1}h-{side:.1}a{radius:.1} {radius:.1} 0 0 1-{radius:.1}-{radius:.1}v-{side:.1}a{radius:.1} {radius:.1} 0 0 1 {radius:.1}-{radius:.1}z",
        x + radius,
    )
}

/// What travels along a connector.
fn cargo(places: &[(f64, f64)]) -> String {
    let tiles: String = places
        .iter()
        .map(|(x, y)| tile(x - 6.0, y - 6.0, 12.0))
        .collect();
    format!(r#"<path class="nf-cargo" d="{tiles}"/>"#)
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
            }
            | Self::Loop {
                first,
                second,
                third,
                ..
            } => vec![first, second, third],
            Self::Layers {
                top,
                middle,
                bottom,
                ..
            } => vec![top, middle, bottom],
            Self::Beam {
                source,
                beam,
                target,
                ..
            } => vec![source, beam, target],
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
                arrow("M150 106H190", true),
                arrow("M322 106H364", true),
                icon(*first_icon, 86.0, 104.0, 124.0, false),
                icon(*second_icon, 260.0, 104.0, 124.0, false),
                icon(*third_icon, 434.0, 104.0, 124.0, true),
                text(86.0, 200.0, first, "nf-label", Anchor::Middle, 15),
                text(260.0, 200.0, second, "nf-label", Anchor::Middle, 15),
                text(434.0, 200.0, third, "nf-label nf-key", Anchor::Middle, 15),
            ]
            .concat(),
            Self::Loop {
                first,
                first_icon,
                second,
                second_icon,
                third,
                third_icon,
            } => [
                arrow("M434 50V38Q434 20 416 20H104Q86 20 86 38V48", true),
                cargo(&[(222.0, 20.0), (260.0, 20.0), (298.0, 20.0)]),
                arrow("M148 114H198", true),
                arrow("M322 114H372", true),
                icon(*first_icon, 86.0, 112.0, 112.0, false),
                icon(*second_icon, 260.0, 112.0, 112.0, false),
                icon(*third_icon, 434.0, 112.0, 112.0, true),
                text(86.0, 200.0, first, "nf-label", Anchor::Middle, 15),
                text(260.0, 200.0, second, "nf-label", Anchor::Middle, 15),
                text(434.0, 200.0, third, "nf-label nf-key", Anchor::Middle, 15),
            ]
            .concat(),
            Self::Layers {
                focus,
                top,
                middle,
                bottom,
            } => layers(*focus, [top, middle, bottom]),
            Self::Beam {
                source,
                beam,
                target,
                target_icon,
            } => beams(source, beam, target, *target_icon),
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
                arrow("M104 138V104Q104 84 124 84H176", true),
                cargo(&[(104.0, 112.0), (118.0, 85.0), (146.0, 84.0)]),
                arrow("M328 84H372", true),
                icon(*main_icon, 252.0, 82.0, 142.0, false),
                icon(*side_icon, 104.0, 200.0, 116.0, true),
                part("check", 430.0, 84.0, 96.0, true),
                text(94.0, 42.0, feeds, "nf-label", Anchor::Middle, 15),
                text(252.0, 176.0, main, "nf-label", Anchor::Middle, 15),
                beside(170.0, 230.0, side, "nf-label nf-key", Anchor::Start, 23),
                text(430.0, 160.0, out, "nf-label nf-key", Anchor::Middle, 15),
            ]
            .concat(),
            Self::Split {
                left,
                left_icon,
                right,
                right_icon,
                crosses,
            } => [
                arrow("M194 104H326", true),
                cargo(&[(220.0, 104.0), (250.0, 104.0), (280.0, 104.0)]),
                icon(*left_icon, 104.0, 102.0, 164.0, false),
                icon(*right_icon, 416.0, 102.0, 164.0, true),
                text(260.0, 136.0, crosses, "nf-label", Anchor::Middle, 14),
                text(104.0, 214.0, left, "nf-label", Anchor::Middle, 19),
                text(416.0, 214.0, right, "nf-label nf-key", Anchor::Middle, 19),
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
    let kept = |column: usize, row: usize| match shape {
        Shape::Paths => PATHS[column].contains(&row),
        Shape::Few => FEW[column].contains(&row),
        Shape::Compact => false,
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
    // Tiles of one colour and strength form one path. A darker tile stands for a larger value, and
    // the cells that are kept are the dark ones.
    let mut before_tiles = [const { String::new() }; 3];
    let mut after_tiles = [const { String::new() }; 3];
    let mut empty = String::new();
    let mut noise = 7_u32;
    for column in 0..COLUMNS {
        for row in 0..ROWS {
            noise = (noise * 75 + 74) % 65_537;
            let (x, y) = ((column * STEP) as f64, (TOP + row * STEP) as f64);
            let compact = matches!(shape, Shape::Compact);
            let kept = kept(column, row);
            let strength = match (kept, noise % 10) {
                (true, _) | (_, 0..=1) if kept || compact => 2,
                (_, 2..=5) => 1,
                _ => 0,
            };
            before_tiles[strength] += &tile(LEFT[0] as f64 + x - 7.5, y - 7.5, 15.0);
            if compact {
                let (x, y) = (x * 0.5 + 345.5, (y - TOP as f64) * 0.5 + 68.0);
                after_tiles[strength] += &tile(x - 3.75, y - 3.75, 7.5);
            } else if kept {
                after_tiles[2] += &tile(LEFT[1] as f64 + x - 7.5, y - 7.5, 15.0);
            } else {
                empty += &tile(LEFT[1] as f64 + x - 2.0, y - 2.0, 4.0);
            }
        }
    }
    if matches!(shape, Shape::Compact) {
        out += r#"<rect class="nf-hole" x="288.5" y="20.5" width="209" height="171" rx="8"/>"#;
    } else {
        let _ = write!(out, r#"<path class="nf-ghost" d="{empty}"/>"#);
    }
    for (class, tiles) in [("nf-old", before_tiles), ("nf-new", after_tiles)] {
        for (path, opacity) in tiles.iter().zip([".3", ".58", "1"]) {
            if !path.is_empty() {
                let _ = write!(
                    out,
                    r#"<path class="{class}" opacity="{opacity}" d="{path}"/>"#
                );
            }
        }
    }
    out + &arrow("M243 106H273", true)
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
        // What stood above the line stays as an outline, so the eye sees what moved.
        if height > EVEN {
            let (x, y) = (298 + index * 28, BASE - height);
            let _ = write!(
                out,
                r#"<rect class="nf-hole" x="{x}" y="{y}" width="21" height="{}" rx="5"/>"#,
                height - EVEN - 3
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
    out += r#"<rect class="nf-new" x="53" y="230" width="13" height="13" rx="3"/><rect class="nf-hole" x="360" y="230" width="13" height="13" rx="3"/>"#;
    out += &text(73.0, 242.0, active, "nf-label", Anchor::Start, 40);
    out += &text(379.0, 242.0, "Idle", "nf-label", Anchor::Start, 40);
    out += &text(464.0, 242.0, "Time", "nf-label", Anchor::End, 40);
    out + &arrow("M470 237H494", false)
}

/// One input, a chooser, and the places it can send that input.
fn route(input: &str, input_icon: Icon, chooser: &str, options: &[Choice]) -> String {
    const MIDDLE: f64 = 122.0;
    let (rows, size): (&[f64], f64) = match options.len() {
        2 => (&[72.0, 192.0], 84.0),
        3 => (&[44.0, 130.0, 216.0], 80.0),
        _ => (&[34.0, 101.0, 168.0, 235.0], 64.0),
    };
    let x = 356.0 - size / 2.0;
    let mut out = String::new();
    for (index, (option, y)) in options.iter().zip(rows).enumerate() {
        let first = index == 0;
        out += &arrow(
            &format!("M238 {MIDDLE}C268 {MIDDLE} 242 {y} {:.1} {y}", 352.0 - size),
            first,
        );
        out += &icon(option.icon, x, *y, size, first);
        let class = if first { "nf-label nf-key" } else { "nf-label" };
        out += &beside(364.0, *y, &option.label, class, Anchor::Start, 15);
    }
    out += &arrow("M112 122H148", true);
    out += &icon(input_icon, 60.0, MIDDLE - 2.0, 104.0, false);
    out += &part("switch", 196.0, MIDDLE, 94.0, true);
    out += &text(60.0, 200.0, input, "nf-label", Anchor::Middle, 12);
    out + &text(196.0, 182.0, chooser, "nf-label", Anchor::Middle, 12)
}

/// A stack pulled apart, with one layer marked.
fn layers(focus: Focus, labels: [&str; 3]) -> String {
    const LEFT: f64 = 128.0;
    const PITCH: f64 = 70.0;
    let mut out = String::from(r#"<path class="nf-line nf-quiet" d="M54 62V202M202 62V202"/>"#);
    for (index, at) in [Focus::Top, Focus::Middle, Focus::Bottom]
        .into_iter()
        .enumerate()
        .rev()
    {
        let on = at == focus;
        let y = 62.0 + PITCH * index as f64;
        out += &part("layer", LEFT, y, 152.0, on);
        let (line, label) = if on {
            ("nf-line", "nf-label nf-key")
        } else {
            ("nf-line nf-quiet", "nf-label")
        };
        let _ = write!(
            out,
            r#"<path class="{line}" d="M206 {y}H262"/><circle class="{}" cx="206" cy="{y}" r="4"/>"#,
            if on { "nf-new" } else { "nf-old" }
        );
        out += &beside(272.0, y, labels[index], label, Anchor::Start, 23);
    }
    out
}

/// An antenna that could point several ways and points one of them at a device.
fn beams(source: &str, beam: &str, target: &str, target_icon: Icon) -> String {
    let mut out = String::new();
    for (angle, length) in [
        (-34, 104.0),
        (-13, 124.0),
        (31, 124.0),
        (52, 104.0),
        (9, 232.0),
    ] {
        let aimed = length > 200.0;
        let (reach, half) = (length * 0.62, if aimed { 24.0 } else { 19.0 });
        let _ = write!(
            out,
            r#"<path class="{}" transform="translate(126 96) rotate({angle})" d="M0 0C{:.0}-{half} {reach:.0}-{half} {length} 0C{reach:.0} {half} {:.0} {half} 0 0Z"/>"#,
            if aimed { "nf-lobe nf-aimed" } else { "nf-lobe" },
            length * 0.3,
            length * 0.3,
        );
    }
    out += &part("array", 84.0, 98.0, 156.0, true);
    out += &icon(target_icon, 424.0, 130.0, 128.0, false);
    out += &text(84.0, 214.0, source, "nf-label", Anchor::Middle, 15);
    out += &text(326.0, 40.0, beam, "nf-label nf-key", Anchor::Middle, 23);
    out + &text(424.0, 220.0, target, "nf-label", Anchor::Middle, 15)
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

    const EVERY_DRAWING: &str = include_str!("../tests/fixtures/news/every-drawing.json");

    /// Each drawing of the fixture, with all of its labels replaced.
    fn figures(label: &str) -> Vec<String> {
        let sheet: serde_json::Value = serde_json::from_str(EVERY_DRAWING).unwrap();
        let relabel = |fields: &mut serde_json::Map<String, serde_json::Value>| {
            for (name, value) in fields {
                if value.is_string()
                    && !name.ends_with("icon")
                    && !["type", "shape", "focus"].contains(&name.as_str())
                {
                    *value = label.into();
                }
            }
        };
        let picks = sheet["picks"].as_array().unwrap().iter();
        picks
            .map(|pick| {
                let mut figure = pick["figure"].clone();
                relabel(figure.as_object_mut().unwrap());
                for option in figure["options"].as_array_mut().into_iter().flatten() {
                    relabel(option.as_object_mut().unwrap());
                }
                if figure["options"].is_null() {
                    figure.as_object_mut().unwrap().remove("options");
                }
                figure.to_string()
            })
            .collect()
    }

    #[test]
    fn every_drawing_escapes_its_labels() {
        for figure in figures("a<i>&b") {
            let issue = parse(&issue(&figure, "null")).unwrap();
            let svg = issue.picks[0].figure_svg();
            assert!(
                !svg.contains("<i>") && svg.contains("a&lt;i&gt;&amp;b"),
                "{svg}"
            );
            assert!(svg.contains(r#"aria-label="A &lt;b&gt; &amp; c""#));
        }
        for figure in figures(LONG) {
            assert!(parse(&issue(&figure, "null")).is_ok());
        }
        for figure in figures(&format!("{LONG}!")) {
            assert!(parse(&issue(&figure, "null")).is_err());
        }
    }

    #[test]
    fn the_sprite_and_the_drawings_agree_on_the_parts() {
        let names = |text: &str, before: &str| -> std::collections::BTreeSet<String> {
            text.split(before)
                .skip(1)
                .map(|rest| rest.split('"').next().unwrap().to_string())
                .collect()
        };
        let sheet = parse_unbounded(EVERY_DRAWING).unwrap();
        let drawn: String = sheet.picks.iter().map(Pick::figure_svg).collect();
        let used = names(&drawn, "href=\"#nf-");
        // The fixture shows every part once, and nothing in the sprite is left unused.
        assert_eq!(used, names(SPRITE, "<symbol id=\"nf-"));
        for name in Icon::SYMBOLS {
            assert!(used.contains(*name), "{name}");
        }

        // A page carries only what it draws.
        let split = r#"{"type":"split","left":"a","left_icon":"phone","right":"b","right_icon":"server","crosses":"c"}"#;
        let page = parse(&issue(split, "null")).unwrap().sprite();
        assert_eq!(
            names(&page, "<symbol id=\"nf-"),
            ["phone", "server"].map(String::from).into()
        );
        assert!(page.contains("id=\"nf-arrow\"") && page.trim_end().ends_with("</svg>"));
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
        assert!(current(&issues, Some(date!(2027 - 01 - 08))).is_some());
        assert!(current(&issues, Some(date!(2027 - 01 - 09))).is_none());
        assert!(current(&issues, Some(date!(2026 - 12 - 20))).is_some());
        assert!(current(&issues, None).is_some());
        assert!(current(&[], None).is_none());
    }

    #[test]
    fn an_issue_names_the_week_before_its_monday() {
        for (date, week) in [
            ("2026-12-28", "21–27 December 2026"),
            ("2026-12-07", "30 November – 6 December 2026"),
            ("2027-01-04", "28 December 2026 – 3 January 2027"),
        ] {
            let raw = issue(&figures("a")[0], "null").replace("2026-12-29", date);
            assert_eq!(parse(&raw).unwrap().week(), week);
        }
    }

    #[test]
    fn published_files_are_valid() {
        load(Path::new(DIR)).unwrap();
    }
}
