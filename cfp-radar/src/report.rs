use std::fmt::Write;

use time::{
    OffsetDateTime, UtcOffset, format_description::well_known::Rfc3339, macros::format_description,
};

use super::{CfpIssue, collection_warnings, deadline_cell, venue_cell};

fn text(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// A portable page: filters work on file:// without a server, CDN or network access.
pub fn render_report(issue: &CfpIssue) -> String {
    let mut html = String::from(include_str!("../web/report.html"));
    let checked = OffsetDateTime::parse(&issue.generated_at, &Rfc3339)
        .expect("validated generation timestamp")
        .to_offset(UtcOffset::UTC)
        .format(format_description!(
            "[day] [month repr:short] [year], [hour]:[minute] UTC"
        ))
        .expect("valid generation timestamp");
    write!(
        html,
        "<p class=\"status\">{}/{} sources reached · <time data-cfp-generated-at=\"{}\">{}</time></p>",
        issue.fetched_count, issue.source_count, issue.generated_at, checked
    )
    .unwrap();
    for warning in collection_warnings(issue) {
        write!(html, "<p role=\"status\">{}</p>", text(&warning)).unwrap();
    }
    html.push_str(r#"<p data-cfp-stale-warning role="status" hidden>This snapshot is over 36 hours old. Run update before relying on these dates.</p>
<section class="cfp-table-scroll" aria-label="Tracked calls">
<table><thead><tr><th scope="col">Venue</th><th scope="col">Deadline</th><th scope="col">Type</th><th scope="col">Field</th></tr></thead><tbody>"#);
    for item in issue.items.iter().filter(|item| !item.is_closed()) {
        write!(
            html,
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            venue_cell(item),
            deadline_cell(item),
            text(&item.venue_type),
            text(&item.track)
        )
        .unwrap();
    }
    html.push_str(r#"</tbody></table>
<p data-cfp-empty role="status" hidden>No current calls match. Clear the filters or check the source list.</p>
</section>
<p>Expand a venue for its official call. Dates without a time use the Korean calendar day (UTC+9). Check the official deadline before submitting.</p>
</main>
<script type="module">
"#);
    html.push_str(include_str!("../web/cfp-deadlines.mjs"));
    html.push_str("</script>\n</body>\n</html>\n");
    html
}
