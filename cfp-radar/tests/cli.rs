use std::{fs, process::Command};

use serde_json::json;
use time::{Duration, OffsetDateTime, format_description::well_known::Rfc3339};

#[test]
fn one_venue_renders_offline_and_validation_never_repairs_or_refreshes_it() {
    let now = OffsetDateTime::now_utc();
    let root = std::env::temp_dir().join(format!(
        "cfp-radar-{}-{}",
        std::process::id(),
        now.unix_timestamp_nanos()
    ));
    let out = root.join("output");
    fs::create_dir_all(&out).unwrap();
    let snapshot = out.join("latest.json");
    let calendar = out.join("radar.ics");
    let generated = now.format(&Rfc3339).unwrap();
    let mut issue = json!({
        "generatedAt": generated, "issueDate": "2027-01-01", "sourceCount": 1,
        "activeCount": 1, "fetchedCount": 1, "conferenceCount": 1, "workshopCount": 0,
        "journalCount": 0, "withConfiguredDeadlineCount": 1, "tracks": {"Networks": 1},
        "items": [{
            "acronym": "Sample", "title": "Signals <and> Systems", "venueType": "Conference",
            "track": "Networks", "url": "https://www.ieee.org/cfp", "conferenceDates": "",
            "location": "Seoul", "tags": [], "note": "", "verifiedRank": "", "verifiedRankSource": "",
            "verifiedRankYear": "", "impactFactor": "", "impactFactorYear": "",
            "configuredDeadline": "2027-01-11", "daysUntilDeadline": 10, "deadlineStatus": "due in 10 days",
            "deadlineVerified": true, "lastVerifiedAt": generated, "fetchStatus": "fetched",
            "evidenceUrl": "https://www.ieee.org/cfp", "deadlineSignals": ["Paper submission deadline: January 11, 2027"]
        }]
    });
    let initial = serde_json::to_vec(&issue).unwrap();
    fs::write(&snapshot, &initial).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_cfp-radar"))
            .args(args)
            .current_dir(&root)
            .env("CFP_CALENDAR_DOMAIN", "research.example")
            .output()
            .unwrap()
    };
    let rendered = run(&["render"]);
    assert!(
        rendered.status.success(),
        "{}",
        String::from_utf8_lossy(&rendered.stderr)
    );
    let events = fs::read_to_string(&calendar).unwrap();
    assert!(events.contains("@research.example\r\n"));
    assert!(events.contains("DTSTART;VALUE=DATE:20270111\r\n"));
    let report = fs::read_to_string(out.join("index.html")).unwrap();
    assert!(report.contains("Signals &lt;and&gt; Systems"));
    assert!(report.contains("https://www.ieee.org/cfp"));
    assert!(run(&["validate"]).status.success());
    fs::write(&calendar, "old feed").unwrap();
    assert!(!run(&["validate"]).status.success());
    assert_eq!(fs::read_to_string(&calendar).unwrap(), "old feed");
    assert!(!run(&["render", "--date", "2027-01-01"]).status.success());
    assert_eq!(fs::read(&snapshot).unwrap(), initial);
    for key in ["note", "privateNote"] {
        let mut legacy = issue.clone();
        legacy["items"][0][key] = json!("DoNotDisclose");
        let bytes = serde_json::to_vec(&legacy).unwrap();
        fs::write(&snapshot, &bytes).unwrap();
        for command in ["render", "validate"] {
            let result = run(&[command]);
            assert!(!result.status.success());
            let error = String::from_utf8(result.stderr).unwrap();
            assert!(error.contains("update"));
            assert!(!error.contains("DoNotDisclose"));
            assert_eq!(fs::read(&snapshot).unwrap(), bytes);
            assert_eq!(fs::read_to_string(&calendar).unwrap(), "old feed");
            assert_eq!(fs::read_to_string(out.join("index.html")).unwrap(), report);
        }
    }
    issue["generatedAt"] = (now - Duration::hours(37)).format(&Rfc3339).unwrap().into();
    fs::write(&snapshot, serde_json::to_vec(&issue).unwrap()).unwrap();
    assert!(!run(&["render"]).status.success());
    assert_eq!(fs::read_to_string(&calendar).unwrap(), "old feed");
    fs::remove_dir_all(root).unwrap();
}
