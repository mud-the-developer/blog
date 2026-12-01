use std::{path::Path, sync::LazyLock};

use askama::Template;
use serde::Deserialize;

use crate::{BlogResult, Post, fnv1a_64_update, highlight, slugify};

#[derive(Deserialize)]
struct Source {
    case_study: String,
    demo: String,
    scope: String,
    discrepancy: String,
}

#[derive(Deserialize)]
struct Published {
    source: Source,
    rows: Vec<Measurement>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Metric {
    Throughput,
    Robustness,
    EnergyEfficiency,
}

impl Metric {
    fn label(&self) -> &'static str {
        match self {
            Self::Throughput => "Downlink throughput",
            Self::Robustness => "Robustness",
            Self::EnergyEfficiency => "Energy efficiency",
        }
    }
}

#[derive(Deserialize)]
pub(super) struct Measurement {
    scenario: String,
    metric: Metric,
    pub(super) conventional: String,
    pub(super) predictive: String,
    pub(super) unit: String,
    reported_gain_pct: String,
}

struct Comparison {
    id: String,
    measured: Measurement,
    calculated_gain: String,
}

struct Scenario {
    name: String,
    id: String,
    comparisons: Vec<Comparison>,
}

#[derive(Template)]
#[template(path = "mwc26-results.html")]
struct Study {
    source: Source,
    scenarios: Vec<Scenario>,
}

impl Study {
    fn load() -> BlogResult<Self> {
        let published: Published =
            serde_json::from_str(include_str!("../static/media/mwc26-kit/measurements.json"))?;
        let mut scenarios: Vec<Scenario> = Vec::new();
        for measured in published.rows {
            let scenario =
                if let Some(index) = scenarios.iter().position(|s| s.name == measured.scenario) {
                    &mut scenarios[index]
                } else {
                    scenarios.push(Scenario {
                        name: measured.scenario.clone(),
                        id: slugify(&measured.scenario),
                        comparisons: Vec::new(),
                    });
                    scenarios.last_mut().unwrap()
                };
            let baseline: f64 = measured.conventional.parse()?;
            let predictive: f64 = measured.predictive.parse()?;
            let gain = (predictive - baseline) * 100.0 / baseline;
            scenario.comparisons.push(Comparison {
                id: format!("{}-{}", scenario.id, slugify(measured.metric.label())),
                measured,
                calculated_gain: format!("{gain:+.2}%"),
            });
        }
        Ok(Self {
            source: published.source,
            scenarios,
        })
    }
}

static STUDY: LazyLock<Result<Study, String>> =
    LazyLock::new(|| Study::load().map_err(|e| e.to_string()));

fn study() -> BlogResult<&'static Study> {
    STUDY.as_ref().map_err(|e| e.as_str().into())
}

pub(super) fn featured_measurement(projects: &[&Post]) -> BlogResult<Option<&'static Measurement>> {
    if !["mudplot", "mwc26-ai-ran-beamforming"]
        .iter()
        .all(|slug| projects.iter().any(|p| p.slug == *slug))
        || ![
            "mudplot-poster.png",
            "mudplot-print-plain.pdf",
            "mudplot-print-hatched.pdf",
            "mwc26-kit/kit.zip",
        ]
        .iter()
        .all(|file| Path::new("static/media").join(file).is_file())
    {
        return Ok(None);
    }
    let row = study()?
        .scenarios
        .iter()
        .find(|s| s.name == "Irregular UE reports")
        .and_then(|s| {
            s.comparisons
                .iter()
                .find(|c| matches!(c.measured.metric, Metric::Throughput))
        })
        .ok_or("figure kit missing featured throughput comparison")?;
    Ok(Some(&row.measured))
}

#[derive(Template)]
#[template(path = "mwc26-downloads.html")]
struct Downloads {
    commands: String,
}

pub(super) const PRINT_PLATES: [(&str, &str); 2] = [
    ("plain.png", "video/public/mudplot-print/plain.png"),
    ("hatched.png", "video/public/mudplot-print/hatched.png"),
];

#[derive(Template)]
#[template(path = "print-inspector.html")]
struct PrintInspector {
    revision: String,
}

impl PrintInspector {
    fn load() -> BlogResult<Self> {
        let mut hash = 0xcbf2_9ce4_8422_2325;
        for (_, source) in PRINT_PLATES {
            let bytes = std::fs::read(source).map_err(|error| format!("{source}: {error}"))?;
            hash = fnv1a_64_update(hash, &bytes);
        }
        Ok(Self {
            revision: format!("{hash:016x}"),
        })
    }
}

pub(super) fn expand_article(html: &mut String) -> BlogResult<()> {
    const RESULTS: &str = "<!-- mwc26-results -->";
    const DOWNLOADS: &str = "<!-- mwc26-downloads -->";
    const INSPECTOR: &str = "<!-- mudplot-print-inspector -->";
    if let Some(start) = html.find(INSPECTOR) {
        html.replace_range(
            start..start + INSPECTOR.len(),
            &PrintInspector::load()?.render()?,
        );
    }
    if let Some(start) = html.find(RESULTS) {
        html.replace_range(start..start + RESULTS.len(), &study()?.render()?);
    }
    if let Some(start) = html.find(DOWNLOADS) {
        let commands = highlight::render_code_block(
            "python -m pip install -r requirements.txt\npython reproduce.py --data measurements.json --output out\n",
            "sh",
        );
        html.replace_range(
            start..start + DOWNLOADS.len(),
            &Downloads { commands }.render()?,
        );
    }
    Ok(())
}
