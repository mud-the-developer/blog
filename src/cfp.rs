use std::path::Path;

use cfp_radar::{CfpIssue, collect, validate_issue};
use tokio::fs;

use crate::BlogResult;

const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36 mud-blog-cfp-radar/0.1 (+https://mud-blog.pages.dev/cfp/)";

fn render_ics(issue: &CfpIssue) -> String {
    cfp_radar::render_calendar(issue, "Mud's Blog", "mud-blog.pages.dev")
}

fn render_markdown(issue: &CfpIssue) -> String {
    let mut output = String::new();
    output.push_str("---\n");
    output.push_str(&format!(
        "title: \"Call for Papers — {}\"\n",
        issue.issue_date
    ));
    output.push_str(&format!("date: {}\n", issue.issue_date));
    output.push_str("slug: cfp-radar\n");
    output.push_str("tags:\n  - cfp\n  - conferences\n  - workshops\n  - journals\n  - special-issues\n  - wireless\n  - communications\nexcerpt: \"Daily Call For Papers Dashboard with nearest submission deadlines, 1-click Google Calendar add links, and grouped watchlists for wireless/communications venues.\"\n---\n\n");
    output.push_str("Daily call-for-papers tracker for conferences, workshops, and journal special issues relevant to wireless communications, RAN/6G, networking, edge systems, AI systems, and security. Dates are operational leads: always verify the linked official CFP page before planning a submission.\n\n");
    output.push_str("<div class=\"cfp-calendar-sync-banner\"><span class=\"ui-icon\" data-icon=\"calendar\"></span> <strong>1-Click Calendar Sync:</strong> <a class=\"cfp-sync-link\" href=\"webcal://mud-blog.pages.dev/cfp/radar.ics\"><span class=\"ui-icon\" data-icon=\"calendar-plus\"></span><span>Subscribe via Webcal</span></a> <span class=\"cfp-sync-sep\">|</span> <a class=\"cfp-sync-link\" href=\"/cfp/radar.ics\" download><span class=\"ui-icon\" data-icon=\"download\"></span><span>Download .ics</span></a></div>\n\n");
    cfp_radar::append_markdown(&mut output, issue);
    output
}

fn validate_blog_coverage(issue: &CfpIssue) -> BlogResult<()> {
    if issue.source_count < 48 || issue.tracks.len() < 4 {
        return Err("CFP source coverage is too low".into());
    }
    Ok(())
}

pub async fn update_cfp_artifacts(
    root: impl AsRef<Path>,
    issue_date: Option<&str>,
) -> BlogResult<CfpIssue> {
    let root = root.as_ref();
    let issue = collect(
        &root.join("config/cfp_sources.json"),
        &root.join("data/cfp/latest.json"),
        issue_date,
        USER_AGENT,
    )
    .await?;
    validate_blog_coverage(&issue)?;
    persist_cfp_artifacts(root, &issue).await?;
    Ok(issue)
}

async fn load_issue(root: &Path) -> BlogResult<CfpIssue> {
    let issue = serde_json::from_slice(&fs::read(root.join("data/cfp/latest.json")).await?)?;
    validate_issue(&issue)?;
    validate_blog_coverage(&issue)?;
    Ok(issue)
}

pub async fn render_cfp_artifacts(root: impl AsRef<Path>) -> BlogResult<CfpIssue> {
    let root = root.as_ref();
    let issue = load_issue(root).await?;
    persist_cfp_artifacts(root, &issue).await?;
    Ok(issue)
}

async fn persist_cfp_artifacts(root: &Path, issue: &CfpIssue) -> BlogResult<()> {
    let data_dir = root.join("data/cfp");
    let static_data_dir = root.join("static/cfp/data");
    let posts_dir = root.join("posts/cfp");
    fs::create_dir_all(&data_dir).await?;
    fs::create_dir_all(&static_data_dir).await?;
    fs::create_dir_all(&posts_dir).await?;
    let pretty = serde_json::to_string_pretty(issue)?;
    let markdown = render_markdown(issue);
    fs::write(posts_dir.join("cfp-radar.md"), markdown).await?;
    let calendar = render_ics(issue);
    for path in [
        data_dir.join("radar.ics"),
        static_data_dir.join("radar.ics"),
        root.join("static/cfp/radar.ics"),
    ] {
        fs::write(path, &calendar).await?;
    }
    fs::write(static_data_dir.join("latest.json"), &pretty).await?;
    fs::write(data_dir.join("latest.json"), &pretty).await?;
    Ok(())
}

pub async fn validate_cfp_artifacts(root: impl AsRef<Path>) -> BlogResult<CfpIssue> {
    let root = root.as_ref();
    let issue = load_issue(root).await?;
    let static_issue: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("static/cfp/data/latest.json")).await?)?;
    if static_issue != serde_json::to_value(&issue)? {
        return Err("Static CFP JSON differs from the source snapshot".into());
    }
    let expected_calendar = render_ics(&issue);
    for path in [
        "data/cfp/radar.ics",
        "static/cfp/data/radar.ics",
        "static/cfp/radar.ics",
    ] {
        if fs::read_to_string(root.join(path)).await? != expected_calendar {
            return Err(format!("CFP calendar is out of sync: {path}").into());
        }
    }
    let expected_markdown = render_markdown(&issue);
    if fs::read_to_string(root.join("posts/cfp/cfp-radar.md")).await? != expected_markdown {
        return Err("Latest CFP note differs from its source snapshot".into());
    }
    Ok(issue)
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::{OffsetDateTime, format_description::well_known::Rfc3339};

    fn test_issue(date: &str) -> CfpIssue {
        let mut issue: CfpIssue =
            serde_json::from_str(include_str!("../data/cfp/latest.json")).unwrap();
        issue.issue_date = date.to_string();
        issue.generated_at = OffsetDateTime::now_utc().format(&Rfc3339).unwrap();
        issue.active_count = 0;
        issue.with_configured_deadline_count = 0;
        for item in &mut issue.items {
            item.configured_deadline = None;
            item.deadline_cutoff = None;
            item.deadline_verified = false;
            item.last_verified_at = None;
            item.days_until_deadline = None;
            item.deadline_status = "watching official CFP page".into();
        }
        issue
    }

    #[test]
    fn publication_preserves_the_existing_calendar_and_note() {
        let issue: CfpIssue =
            serde_json::from_str(include_str!("../data/cfp/latest.json")).unwrap();
        assert_eq!(render_ics(&issue), include_str!("../data/cfp/radar.ics"));
        assert_eq!(
            render_markdown(&issue),
            include_str!("../posts/cfp/cfp-radar.md")
        );
    }

    #[test]
    fn small_watchlists_are_not_valid_blog_replacements() {
        let mut issue = test_issue("2026-10-15");
        issue.source_count = 47;
        assert!(validate_blog_coverage(&issue).is_err());
        issue.source_count = 48;
        issue.tracks.clear();
        assert!(validate_blog_coverage(&issue).is_err());
    }

    #[test]
    fn official_schedules_keep_submission_dates_separate_from_other_milestones() {
        for (html, expected) in [
            (
                include_str!("../tests/fixtures/cfp/conext2027-dates.html"),
                Some("2026-12-04"),
            ),
            (
                include_str!("../tests/fixtures/cfp/dyspan2027-dates.html"),
                Some("2026-12-07"),
            ),
            (
                include_str!("../tests/fixtures/cfp/icc2027-submission.html"),
                Some("2026-10-16"),
            ),
            (
                include_str!("../tests/fixtures/cfp/icc2027-firm-extension.html"),
                Some("2026-10-30"),
            ),
            (
                include_str!("../tests/fixtures/cfp/iclr2027-dates.html"),
                Some("2026-09-25"),
            ),
            (
                include_str!("../tests/fixtures/cfp/ifip-networking2027-workshop-dates.html"),
                Some("2027-03-22"),
            ),
            (
                include_str!("../tests/fixtures/cfp/mobihoc-closed-workshop.html"),
                None,
            ),
            (
                include_str!("../tests/fixtures/cfp/sec2027-schedule.html"),
                None,
            ),
            (
                include_str!("../tests/fixtures/cfp/sensys2027-submission.html"),
                Some("2026-11-05"),
            ),
            (
                include_str!("../tests/fixtures/cfp/sp2027-submission-cycles.html"),
                Some("2026-11-17"),
            ),
            (
                include_str!("../tests/fixtures/cfp/vtc2027-fall-dates.html"),
                Some("2027-02-01"),
            ),
        ] {
            assert_eq!(
                cfp_radar::submission_date(html, "2026-10-15").as_deref(),
                expected
            );
        }
    }

    #[tokio::test]
    async fn daily_updates_replace_one_note_without_creating_an_archive() -> BlogResult<()> {
        let root = std::env::temp_dir().join(format!(
            "blog-cfp-weeks-{}-{}",
            std::process::id(),
            OffsetDateTime::now_utc().unix_timestamp_nanos()
        ));
        let first = test_issue("2026-10-15");
        persist_cfp_artifacts(&root, &first).await?;
        let second = test_issue("2026-10-16");
        persist_cfp_artifacts(&root, &second).await?;
        let third = test_issue("2026-10-19");
        persist_cfp_artifacts(&root, &third).await?;
        let posts = crate::load_posts(root.join("posts")).await?;
        assert_eq!(posts.len(), 1);
        assert_eq!(posts[0].date, "2026-10-19");
        assert_eq!(
            posts.iter().filter(|post| post.slug == "cfp-radar").count(),
            1
        );
        let page = crate::render_cfp_page(&posts)?;
        assert!(!page.contains("data-cfp-history"));
        assert!(!page.contains("Weekly CFP archive"));
        validate_cfp_artifacts(&root).await?;
        let data_before = fs::read(root.join("data/cfp/latest.json")).await?;
        let calendar_before = fs::read(root.join("data/cfp/radar.ics")).await?;
        render_cfp_artifacts(&root).await?;
        assert_eq!(
            fs::read(root.join("data/cfp/latest.json")).await?,
            data_before
        );
        assert_eq!(
            fs::read(root.join("data/cfp/radar.ics")).await?,
            calendar_before
        );
        validate_cfp_artifacts(&root).await?;
        fs::remove_dir_all(root).await?;
        Ok(())
    }

    #[tokio::test]
    async fn validation_does_not_repair_and_hide_a_stale_calendar() -> BlogResult<()> {
        let root = std::env::temp_dir().join(format!(
            "blog-cfp-validate-{}-{}",
            std::process::id(),
            OffsetDateTime::now_utc().unix_timestamp_nanos()
        ));
        persist_cfp_artifacts(&root, &test_issue("2026-10-15")).await?;
        let path = root.join("static/cfp/radar.ics");
        fs::write(&path, "stale calendar").await?;
        assert!(validate_cfp_artifacts(&root).await.is_err());
        assert_eq!(fs::read_to_string(path).await?, "stale calendar");
        fs::remove_dir_all(root).await?;
        Ok(())
    }
}
