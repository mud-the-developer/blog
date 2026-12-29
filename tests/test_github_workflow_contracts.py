import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
UPDATE_WORKFLOW = ROOT / ".github" / "workflows" / "update-news-digest.yml"
CFP_WORKFLOW = ROOT / ".github" / "workflows" / "update-cfp-radar.yml"
DEPLOY_WORKFLOW = ROOT / ".github" / "workflows" / "deploy-cloudflare-pages.yml"


class GithubWorkflowContractTests(unittest.TestCase):
    def read_workflows(self) -> tuple[str, str]:
        return UPDATE_WORKFLOW.read_text(), DEPLOY_WORKFLOW.read_text()

    def read_cfp_workflow(self) -> str:
        return CFP_WORKFLOW.read_text()

    def test_news_workflow_keeps_weekly_and_manual_generation_contracts(self) -> None:
        update, _deploy = self.read_workflows()

        self.assertIn('cron: "20 15 * * 0"', update)
        self.assertIn("workflow_dispatch:", update)
        self.assertIn("date:", update)
        self.assertIn("keywords:", update)
        self.assertIn("mempalace_limit:", update)
        self.assertIn('args+=(--date "${INPUT_DATE}")', update)
        self.assertIn('args+=(--keywords "${INPUT_KEYWORDS}")', update)
        self.assertIn('args+=(--mempalace-limit "${INPUT_MEMPALACE_LIMIT}")', update)
        self.assertIn('echo "historical=true" >> "$GITHUB_OUTPUT"', update)
        self.assertIn("steps.issue.outputs.historical == 'false' && steps.issue.outputs.private_source == 'true'", update)
        self.assertIn("steps.issue.outputs.historical == 'false' && steps.issue.outputs.private_source == 'false'", update)

    def test_news_workflow_preserves_source_freshness_and_coverage_gates(self) -> None:
        update, _deploy = self.read_workflows()

        self.assertIn('Path("vendor/blog_news/data/latest.json")', update)
        self.assertIn('Path("static/news/data/latest.json")', update)
        self.assertIn("age_hours > 36", update)
        self.assertIn("GitHub fetch error", update)
        self.assertIn("rate limit", update)
        self.assertIn('source_counts.get("github.com", 0) < 8', update)
        self.assertIn("paper_count < 8", update)
        self.assertIn("validated source payload", update)
        self.assertIn("Validate news source freshness\n        if: ${{ steps.issue.outputs.historical == 'false' }}", update)

    def test_news_workflow_commits_rebuild_artifacts_without_legacy_paths(self) -> None:
        update, _deploy = self.read_workflows()

        self.assertIn("paths=(data/news posts/news static/news/data static/news/assets)", update)
        self.assertNotIn("content/generated/news", update)
        self.assertNotIn("content/posts/news", update)
        self.assertIn("NVIDIA_NIM_MODEL: ${{ vars.NVIDIA_NIM_MODEL || secrets.NVIDIA_NIM_MODEL }}", update)
        self.assertIn('git status --porcelain -- "${paths[@]}"', update)
        self.assertIn('git add -A -- "${paths[@]}"', update)
        self.assertIn('git "${auth[@]}" pull --rebase origin main', update)
        self.assertIn('git "${auth[@]}" push origin HEAD:main', update)

    def test_deploy_runs_after_push_or_successful_news_generation_and_verifies_before_pages_deploy(self) -> None:
        update, deploy = self.read_workflows()

        self.assertNotIn("deploy-cloudflare-pages.yml/dispatches", update)
        self.assertNotIn("Bearer ***", update)
        self.assertNotRegex(update, re.compile(r"Authorization: Bearer\s*$", re.MULTILINE))
        self.assertIn("contents: write", update)
        self.assertNotIn("actions: write", update)

        self.assertIn("push:", deploy)
        self.assertIn("workflow_run:", deploy)
        self.assertIn("Update News Digest", deploy)
        self.assertIn("Update CFP Radar", deploy)
        self.assertIn("Update Scholar Cache", deploy)
        self.assertIn("github.event.workflow_run.conclusion == 'success'", deploy)
        self.assertIn("- main", deploy)
        self.assertLess(deploy.index("npm run build"), deploy.index("pages deploy dist"))
        self.assertLess(deploy.index("npm test"), deploy.index("pages deploy dist"))
        self.assertLess(deploy.index("npm run lint"), deploy.index("pages deploy dist"))
        self.assertIn("pages secret put GOOGLE_AI_API_KEY", deploy)
        self.assertIn('add_unredirected_header("Authorization", "Bearer " + os.environ["CLOUDFLARE_API_TOKEN"])', deploy)
        self.assertIn("CLOUDFLARE_API_TOKEN", deploy)
        self.assertIn("CLOUDFLARE_ACCOUNT_ID", deploy)
        self.assertIn("CLOUDFLARE_ACCOUNT_ID}\" =~ ^[A-Za-z0-9]{32}$", deploy)
        self.assertIn("api.cloudflare.com/client/v4/accounts/{account}/pages/projects/{project}", deploy)
        self.assertNotIn("npx wrangler", deploy)
        self.assertIn("/projects/ /cv/ /writing/ /cfp/ /news/", deploy)
        self.assertIn("/cv/jinhyuk-kim-cv.pdf", deploy)

    def test_lighthouse_targets_v3_routes_instead_of_removed_legacy_slugs(self) -> None:
        lh_workflow = (ROOT / ".github" / "workflows" / "lighthouse-ci.yml").read_text()
        lh_config = (ROOT / ".github" / "lighthouserc.json").read_text()
        self.assertNotIn("/posts/home/", lh_workflow)
        self.assertIn("http://127.0.0.1:4173/", lh_workflow)
        self.assertNotIn("/posts/home/", lh_config)
        self.assertNotIn("2026-07-14-ai-news-digest", lh_config)
        for route in ("/projects/", "/cv/", "/writing/", "/cfp/", "/news/"):
            self.assertIn(route, lh_config)

    def test_cfp_workflow_refreshes_daily_and_publishes_only_current_artifacts(self) -> None:
        cfp = self.read_cfp_workflow()

        self.assertIn('name: Update CFP Radar', cfp)
        self.assertIn('cron: "30 15 * * *"', cfp)
        self.assertIn("runs-on: windows-latest", cfp)
        self.assertIn("defaults:\n      run:\n        shell: bash", cfp)
        self.assertIn("workflow_dispatch:", cfp)
        self.assertIn("date:", cfp)
        self.assertLess(cfp.index("cargo build"), cfp.index("mud-blog.exe cfp update"))
        self.assertIn("cargo run -- cfp validate", cfp)
        self.assertIn("npm run build", cfp)
        self.assertIn("paths=(data/cfp posts/cfp static/cfp)", cfp)
        self.assertIn("npm test", cfp)
        self.assertIn("npm run lint", cfp)
        self.assertIn('git "${auth[@]}" pull --rebase origin main', cfp)
        self.assertIn('git "${auth[@]}" push origin HEAD:main', cfp)
        self.assertIn("deploy runs via workflow_run", cfp)
        self.assertIn("Refresh daily CFP Radar", cfp)
        self.assertNotIn("weekly", cfp)
        self.assertNotRegex(cfp, r"uses: [^\n]+@(?:v[0-9]+|stable)\b")


if __name__ == "__main__":
    unittest.main()
