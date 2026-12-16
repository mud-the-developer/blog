use std::{path::Path, sync::LazyLock};

use askama::Template;
use serde::Deserialize;

use crate::{BlogResult, Post, highlight, slugify};

#[derive(Deserialize)]
struct Source {
    case_study: String,
    demo: String,
    scope: String,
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
#[serde(rename_all = "snake_case")]
enum PercentageBasis {
    RelativeChange,
    PercentOfBaseline,
}

impl PercentageBasis {
    fn label(&self) -> &'static str {
        match self {
            Self::RelativeChange => "relative change",
            Self::PercentOfBaseline => "% of baseline",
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
    reported_percentage: String,
    reported_percentage_basis: PercentageBasis,
}

struct Comparison {
    id: String,
    measured: Measurement,
    calculated_percent_of_baseline: Option<String>,
    calculated_relative_change: String,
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
        let published: Published = serde_json::from_str(include_str!(
            "../static/media/mwc26-kit/v3/measurements.json"
        ))?;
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
            let relative_change = (predictive - baseline) * 100.0 / baseline;
            let calculated_percent_of_baseline = matches!(
                measured.reported_percentage_basis,
                PercentageBasis::PercentOfBaseline
            )
            .then(|| format!("{:.2}%", predictive * 100.0 / baseline));
            scenario.comparisons.push(Comparison {
                id: format!("{}-{}", scenario.id, slugify(measured.metric.label())),
                measured,
                calculated_percent_of_baseline,
                calculated_relative_change: format!("{relative_change:+.2}%"),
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
            "project-plates/mudplot-print.webp",
            "project-plates/mudplot-dark-print.webp",
            "project-plates/mudplot-compact-print.webp",
            "project-plates/mudplot-compact-dark-print.webp",
            "mudplot-print-plain.pdf",
            "mudplot-print-hatched.pdf",
            "mwc26-kit/kit-v3.zip",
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

pub(super) fn expand_article(html: &mut String) -> BlogResult<()> {
    const RESULTS: &str = "<!-- mwc26-results -->";
    const DOWNLOADS: &str = "<!-- mwc26-downloads -->";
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
