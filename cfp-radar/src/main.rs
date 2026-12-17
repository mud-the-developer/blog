use std::{env, path::Path};

use cfp_radar::{CfpIssue, RadarResult, collect, render_calendar, render_report, validate_issue};
use tokio::fs;

const USAGE: &str = "Usage: cfp-radar update [--date YYYY-MM-DD] | render | validate\n\
    Run from the folder containing config/sources.json. Results go to output/.\n\
    update    Collect official pages and write a new snapshot, report and calendar\n\
    render    Regenerate the report and calendar from a fresh local snapshot\n\
    validate  Check the snapshot and derived files without modifying them";

// The offline report links to the original bytes. Check even unknown objects and
// duplicate keys that the public model ignores.
struct PublicSnapshot;

impl<'de> serde::Deserialize<'de> for PublicSnapshot {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(Self)
    }
}

impl<'de> serde::de::Visitor<'de> for PublicSnapshot {
    type Value = Self;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a snapshot without private notes")
    }

    fn visit_map<M: serde::de::MapAccess<'de>>(self, mut map: M) -> Result<Self, M::Error> {
        while let Some(key) = map.next_key::<String>()? {
            if matches!(key.as_str(), "note" | "privateNote") {
                if map
                    .next_value::<Option<String>>()?
                    .is_some_and(|s| !s.is_empty())
                {
                    return Err(serde::de::Error::custom("nonempty legacy note"));
                }
            } else {
                map.next_value::<Self>()?;
            }
        }
        Ok(self)
    }

    fn visit_seq<S: serde::de::SeqAccess<'de>>(self, mut seq: S) -> Result<Self, S::Error> {
        while seq.next_element::<Self>()?.is_some() {}
        Ok(self)
    }

    fn visit_unit<E>(self) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_bool<E>(self, _: bool) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_i64<E>(self, _: i64) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_u64<E>(self, _: u64) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_f64<E>(self, _: f64) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_str<E>(self, _: &str) -> Result<Self, E> {
        Ok(self)
    }
}

#[tokio::main]
async fn main() -> RadarResult<()> {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        println!("{USAGE}");
        return Ok(());
    };
    let date = match (command.as_str(), args.next(), args.next(), args.next()) {
        ("update", Some(flag), Some(date), None) if flag == "--date" => Some(date),
        ("update" | "render" | "validate", None, None, None) => None,
        ("--help" | "-h", None, None, None) => {
            println!("{USAGE}");
            return Ok(());
        }
        _ => return Err(USAGE.into()),
    };
    let out = Path::new("output");
    let snapshot = out.join("latest.json");
    let issue: CfpIssue = if command == "update" {
        let config = Path::new("config/sources.json");
        collect(
            config,
            &snapshot,
            date.as_deref(),
            concat!("cfp-radar/", env!("CARGO_PKG_VERSION")),
        )
        .await
        .map_err(|error| format!("Collection failed using {}: {error}", config.display()))?
    } else {
        let bytes = fs::read(&snapshot).await.map_err(|error| {
            format!(
                "Cannot read {}: {error}. Run update first.",
                snapshot.display()
            )
        })?;
        let issue: CfpIssue = serde_json::from_slice(&bytes)?;
        serde_json::from_slice::<PublicSnapshot>(&bytes).map_err(|_| {
            "Cannot share output/latest.json with legacy or private notes. Run update to regenerate it."
        })?;
        validate_issue(&issue)?;
        issue
    };
    let domain = env::var("CFP_CALENDAR_DOMAIN").unwrap_or_else(|_| "cfp-radar.local".into());
    if domain.is_empty()
        || !domain
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'.'))
    {
        return Err("CFP_CALENDAR_DOMAIN must be a host name, not a URL".into());
    }
    let calendar = render_calendar(&issue, "CFP Radar", &domain);
    let report = render_report(&issue);
    let files = [("radar.ics", calendar), ("index.html", report)];
    if command == "validate" {
        for (name, expected) in files {
            if fs::read(out.join(name)).await? != expected.as_bytes() {
                return Err(format!(
                    "output/{name} differs from the snapshot. Run render to regenerate it."
                )
                .into());
            }
        }
    } else {
        fs::create_dir_all(out).await?;
        for (name, content) in files {
            fs::write(out.join(name), content).await?;
        }
        if command == "update" {
            fs::write(snapshot, serde_json::to_vec_pretty(&issue)?).await?;
        }
    }
    println!(
        "{}: {} open, {}/{} sources fetched · output/index.html · output/radar.ics",
        issue.issue_date, issue.active_count, issue.fetched_count, issue.source_count
    );
    Ok(())
}
