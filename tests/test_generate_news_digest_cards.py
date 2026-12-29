import hashlib
import importlib.util
import json
import os
import sqlite3
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from datetime import datetime, timedelta
from io import StringIO
from pathlib import Path
from unittest.mock import patch

MODULE_PATH = Path(__file__).resolve().parents[1] / "scripts" / "generate_news_digest.py"
SPEC = importlib.util.spec_from_file_location("generate_news_digest", MODULE_PATH)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError("Cannot load the news generator for tests")
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)


class GenerateNewsDigestCardRenderingTests(unittest.TestCase):
    def test_canonical_key_only_for_github_repository_roots(self) -> None:
        for url in ("https://GitHub.com/Org-One/Lib_2.0/?tab=readme#top", "http://github.com/org-one/lib_2.0"):
            self.assertEqual(MODULE.canonical_key_from_url_and_title(url, "Article"), "repo::org-one/lib_2.0")
        for url in (
            "https://notgithub.com/org/lib",
            "https://example.test/?url=https://github.com/org/lib",
            "https://name@github.com/org/lib",
            "ftp://github.com/org/lib",
            "https://github.com/org/lib/issues/2",
            "https://github.com/org/..",
            "https://[bad-host/org/lib",
        ):
            with self.subTest(url=url):
                self.assertEqual(MODULE.canonical_key_from_url_and_title(url, "News Article!"), "news article")

    def test_render_digest_card_lines_includes_summary_and_meta(self) -> None:
        card = MODULE.NewsItem(
            headline="PackForcing",
            title="PackForcing",
            url="https://example.com/paper",
            source="huggingface.co",
            tags=["AI"],
            score=6.2,
            raw_score=3.6,
            published_hours_ago=11,
            stars=0,
            image_url="/news/assets/thumb-paper.svg",
            badge="Paper",
            deck="English one-line paper summary for readable scanning.",
            meta="HF Papers · 11h ago · signal 6.20",
            rank=19,
            rank_delta=-4,
        )

        html = "\n".join(MODULE.render_digest_card_lines(card, extra_classes="news-digest-top-card"))

        self.assertIn('class="news-digest-card news-digest-card--paper news-digest-top-card"', html)
        self.assertIn("news-digest-card-badge--paper", html)
        self.assertIn("English one-line paper summary for readable scanning.", html)
        self.assertIn("HF Papers", html)
        self.assertIn("<h3 data-pretext-target>PackForcing</h3>", html)

    def test_paper_rows_render_full_titles_even_when_headline_is_shortened(self) -> None:
        card = MODULE.NewsItem(
            headline="Demystifying Hidden-State Recurrence: Switchable Latent Reasoning with On-Policy Reinforcement…",
            title="Demystifying Hidden-State Recurrence: Switchable Latent Reasoning with On-Policy Reinforcement Learning",
            url="https://example.com/paper",
            source="huggingface.co",
            tags=["AI"],
            score=6.2,
            raw_score=3.6,
            published_hours_ago=11,
            stars=0,
            image_url="/news/assets/thumb-paper.svg",
            badge="Paper",
            deck="English one-line paper summary for readable scanning.",
            meta="HF Papers · 11h ago · signal 6.20",
            rank=19,
            rank_delta=-4,
        )

        compact_html = "\n".join(MODULE.render_compact_signal_rows([card]))
        card_html = "\n".join(MODULE.render_digest_card_lines(card, extra_classes="news-digest-top-card"))

        self.assertIn("On-Policy Reinforcement Learning", compact_html)
        self.assertIn("On-Policy Reinforcement Learning", card_html)
        self.assertNotIn("On-Policy Reinforcement…", compact_html)
        self.assertNotIn("On-Policy Reinforcement…", card_html)

    def test_render_markdown_uses_signal_brief_rhythm_instead_of_repeated_cards(self) -> None:
        def card(headline: str, badge: str, source: str, score: float, rank: int):
            return MODULE.NewsItem(
                headline=headline,
                title=headline,
                url=f"https://example.com/{rank}",
                source=source,
                tags=["AI"],
                score=score,
                raw_score=score,
                published_hours_ago=rank,
                stars=1000 + rank,
                image_url="/news/assets/thumb-ai.svg",
                badge=badge,
                deck=f"{headline} is a compact evidence summary for the issue.",
                meta=f"{MODULE.source_label(source)} · +{rank * 10}/7d · signal {score:.2f}",
                rank=rank,
                rank_delta=rank if rank % 2 == 0 else None,
            )

        repo_cards = [card("Repo pick", "Repo", "github.com", 8.6, 1), card("Agent toolkit", "Repo", "github.com", 7.3, 2)]
        paper_cards = [card("Paper cluster", "Paper", "huggingface.co", 7.8, 3), card("World model", "Paper", "arxiv.org", 6.9, 4)]
        social_cards = [card("Community thread", "Social", "x.com", 5.4, 5)]
        context = MODULE.DigestContext(
            summary="Repos, papers, and community signals diverged today.",
            top_cards=[repo_cards[0], paper_cards[0], social_cards[0]],
            repo_scoreboard=repo_cards,
            sections=[
                ("repos", "Repository Picks", "GitHub projects selected for this issue.", repo_cards),
                ("papers", "Paper queue", "Papers worth scanning.", paper_cards),
                ("social", "Community wire", "Community posts with signal.", social_cards),
            ],
            source_counts=[{"label": "GitHub", "value": 2}, {"label": "Hugging Face", "value": 1}, {"label": "X", "value": 1}],
        )
        brief = MODULE.BetaDigest(
            title="AI News Brief — Signal Test",
            dek="A richer signal brief.",
            lead="The lead story frames the day before the ledger.",
            article_body=["One paragraph sets the editorial angle."],
            takeaways=["Repo momentum leads", "Paper queue follows", "Social signal trails"],
            section_titles={},
            section_bodies={},
            closing="Keep the ledger for audit.",
        )
        source = MODULE.SourceSnapshot("a" * 64 + ".json", datetime(2026, 4, 13, 9, 30, tzinfo=MODULE.KST))
        html, _stem = MODULE.render_markdown(
            datetime(2026, 4, 14, tzinfo=MODULE.KST),
            datetime(2026, 4, 14, 9, 30, tzinfo=MODULE.KST),
            context,
            brief,
            [],
            source,
        )

        self.assertIn('class="news-digest-signal-brief"', html)
        self.assertIn('data-digest-layout="editorial-signal"', html)
        self.assertIn('class="news-digest-visual-brief"', html)
        self.assertIn('<svg class="news-visual-svg"', html)
        self.assertIn('aria-label="Curated items by section"', html)
        self.assertIn("2 repo picks, 2 paper picks, and 1 community item made this issue.", html)
        self.assertNotIn("not seen in prior issues", html)
        self.assertNotIn("Share ratio", html)
        self.assertIn('class="news-digest-lead-strip"', html)
        self.assertIn('class="news-digest-signal-board"', html)
        self.assertIn('class="news-digest-compact-row', html)
        self.assertIn('class="news-digest-row-visual ', html)
        self.assertIn('class="news-digest-row-metric"', html)
        self.assertIn('class="news-digest-source-ledger"', html)
        self.assertIn('class="news-digest-interrupt-note"', html)
        self.assertNotIn('class="news-digest-compact-rank"', html)
        self.assertNotIn('signal 8.60', html)
        self.assertNotIn('Generated from the ranked feed', html)
        self.assertLess(html.index("news-digest-visual-brief"), html.index("news-digest-lead-strip"))
        self.assertLess(html.index("news-digest-lead-strip"), html.index("news-digest-source-ledger"))
        self.assertIn(source.action(), html)
        self.assertNotIn("/news/data/latest.json", html)
        beta_html, _ = MODULE.render_beta_markdown(
            datetime(2026, 4, 14, tzinfo=MODULE.KST),
            datetime(2026, 4, 14, 9, 30, tzinfo=MODULE.KST),
            context,
            brief,
            source,
        )
        self.assertIn(source.action(), beta_html)
        self.assertIn("2 repo picks, 2 paper picks, and 1 community item made this issue.", beta_html)
        self.assertIn('datetime="2026-04-13T09:30:00+09:00"', beta_html)
        self.assertNotIn("/news/data/latest.json", beta_html)

    def test_topic_chart_counts_memberships_and_preserves_zero(self) -> None:
        context = MODULE.DigestContext(
            summary="", top_cards=[], repo_scoreboard=[], sections=[], source_counts=[],
            trends=[
                {"label": "Agentic Systems", "count": 3, "fresh_count": 0, "sources": ["GitHub"]},
                {"label": "AI Coding", "count": 2, "fresh_count": 1, "sources": ["GitHub"]},
                {"label": "Research", "count": 2, "fresh_count": 3, "sources": ["arXiv"]},
            ],
        )
        html = "\n".join(MODULE.render_digest_visual_summary(context, "2026-12-01", 0, 0, 0))
        self.assertIn("7 topic memberships · 3 not seen in prior issues", html)
        self.assertIn("Items can count under two topics.", html)
        self.assertIn("not seen in issues from the previous four weeks", html)
        self.assertIn('aria-describedby="news-topic-chart-caption"', html)
        self.assertIn('y="40" width="0.0" height="18" rx="4" fill="var(--accent)"', html)
        self.assertIn("All memberships", html)
        self.assertNotIn("24h", html)
        self.assertNotIn("7d window", html)


class GenerateNewsDigestAutomationTests(unittest.TestCase):
    def test_public_hub_is_utf8_and_never_contains_private_memory(self) -> None:
        context = MODULE.DigestContext(
            summary="연구 — résumé", top_cards=[], repo_scoreboard=[], sections=[], source_counts=[],
            mempalace_context=[{"content": "PRIVATE_CONTEXT_TEST_MARKER", "wing": "private"}],
        )
        issue = datetime(2026, 10, 17, tzinfo=MODULE.KST)
        with tempfile.TemporaryDirectory() as directory, patch.object(MODULE, "GENERATED_DIR", Path(directory)), patch.object(MODULE, "recent_archive_entries", return_value=[]):
            MODULE.write_hub_json(issue, issue, context, "audit")
            text = (Path(directory) / "latest.json").read_bytes().decode("utf-8")
            self.assertNotIn("PRIVATE_CONTEXT_TEST_MARKER", text)
            self.assertNotIn("mempalace_context", json.loads(text))
            self.assertEqual(json.loads(text)["summary"], "연구 — résumé")
        self.assertEqual(context.mempalace_context[0]["content"], "PRIVATE_CONTEXT_TEST_MARKER")

    def test_json_file_reader_requires_utf8_objects_and_never_overwrites_bad_data(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            path = Path(temp_dir) / "feed.json"
            path.write_text('{"note":"연구"}', encoding="utf-8")
            self.assertEqual(MODULE.read_json_object(path), {"note": "연구"})
            for invalid in ["not-json", "[]"]:
                path.write_text(invalid, encoding="utf-8")
                with self.assertRaises(ValueError):
                    MODULE.read_json_object(path)
                self.assertEqual(path.read_text(encoding="utf-8"), invalid)

    def test_model_json_requires_an_object(self) -> None:
        for invalid in ["", "not-json", "[]"]:
            with self.assertRaises(ValueError):
                MODULE.parse_llm_json(invalid)
        self.assertEqual(MODULE.parse_llm_json('{"ok":true}'), {"ok": True})

    def test_model_endpoints_require_https_before_network_io(self) -> None:
        for scheme in ("file:///tmp", "http://provider.test"):
            with (
                self.subTest(scheme=scheme),
                patch.dict(os.environ, {"NVIDIA_API_KEY": "test-key", "NVIDIA_NIM_BASE_URL": scheme}, clear=True),
                patch.dict(MODULE.BETA_DIGEST_CACHE, {}, clear=True),
                patch.object(MODULE.urllib.request.OpenerDirector, "open") as fetch,
            ):
                with self.assertRaises(MODULE.GemmaRequestError):
                    MODULE.gemma_json_request("unsafe-endpoint-test", {"task": "test"})
                fetch.assert_not_called()

    def test_model_key_never_enters_request_url_or_error_text(self) -> None:
        with (
            patch.dict(os.environ, {"GOOGLE_AI_API_KEY": "private-test-value"}, clear=True),
            patch.dict(MODULE.BETA_DIGEST_CACHE, {}, clear=True),
            patch.object(MODULE.urllib.request.OpenerDirector, "open", side_effect=ValueError("private-test-value")) as fetch,
        ):
            with self.assertRaises(MODULE.GemmaRequestError) as failure:
                MODULE.gemma_json_request("private-test", {"task": "test"})
            req = fetch.call_args.args[0]
            self.assertNotIn("private-test-value", req.full_url)
            self.assertEqual(req.get_header("X-goog-api-key"), "private-test-value")
            self.assertNotIn("private-test-value", str(failure.exception))

    def test_modern_kst_dates_use_portable_labels(self) -> None:
        issue = MODULE.issue_date_from_args("2026-04-14")
        self.assertEqual(issue.utcoffset().total_seconds(), 9 * 60 * 60)
        self.assertEqual(MODULE.issue_date_label(issue), "Apr 14, 2026")
        generated = datetime(2026, 4, 14, 9, 30, tzinfo=MODULE.KST)
        self.assertEqual(MODULE.generated_timestamp_label(generated), "Apr 14, 2026 · 9:30 AM KST")

    def test_keyword_digest_stem_uses_date_and_keywords(self) -> None:
        issue_dt = datetime(2026, 4, 14, tzinfo=MODULE.KST)
        stem = MODULE.digest_stem_for(issue_dt, ["open RAN", "Gemma 4"])
        self.assertRegex(stem, r"^2026-04-14-open-ran-gemma-4-[0-9a-f]{12}-news-digest$")
        self.assertEqual(stem, MODULE.digest_stem_for(issue_dt, ["Open RAN", "gemma 4"]))
        self.assertNotEqual(stem, MODULE.digest_stem_for(issue_dt, ["open RAN Gemma 4"]))
        self.assertNotEqual(MODULE.digest_stem_for(issue_dt), MODULE.digest_stem_for(issue_dt, ["ai"]))

    def test_google_api_key_supports_common_google_env_names(self) -> None:
        old_values = {key: os.environ.get(key) for key in ["GOOGLE_AI_API_KEY", "GOOGLE_API_KEY", "GEMINI_API_KEY"]}
        try:
            for key in old_values:
                os.environ.pop(key, None)
            os.environ["GEMINI_API_KEY"] = "gemini-test-key"
            self.assertEqual(MODULE.google_ai_api_key(), "gemini-test-key")
            self.assertTrue(MODULE.gemma_beta_enabled())
        finally:
            for key, value in old_values.items():
                if value is None:
                    os.environ.pop(key, None)
                else:
                    os.environ[key] = value

    def test_nvidia_nim_is_primary_capable_and_gemini_remains_available(self) -> None:
        keys = ["NVIDIA_API_KEY", "GOOGLE_AI_API_KEY", "GOOGLE_API_KEY", "GEMINI_API_KEY"]
        old_values = {key: os.environ.get(key) for key in keys}
        try:
            for key in keys:
                os.environ.pop(key, None)
            os.environ["NVIDIA_API_KEY"] = "nim-test-key"
            self.assertTrue(MODULE.gemma_beta_enabled())
            self.assertEqual(MODULE.nvidia_api_url(), "https://integrate.api.nvidia.com/v1/chat/completions")
            self.assertTrue(MODULE.nvidia_model_name())
            os.environ["GEMINI_API_KEY"] = "gemini-fallback-key"
            self.assertEqual(MODULE.google_ai_api_key(), "gemini-fallback-key")
        finally:
            for key, value in old_values.items():
                if value is None:
                    os.environ.pop(key, None)
                else:
                    os.environ[key] = value

    def test_mempalace_context_reads_local_chroma_documents_for_keyword(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            db_path = Path(temp_dir) / "chroma.sqlite3"
            con = sqlite3.connect(db_path)
            con.executescript(
                """
                create table embedding_metadata(id integer, key text, string_value text, int_value integer, float_value real, bool_value integer);
                create virtual table embedding_fulltext_search using fts5(string_value, tokenize='trigram');
                insert into embedding_metadata(id, key, string_value) values
                    (1, 'chroma:document', 'O-RAN RIC and xApp notes for AI news automation'),
                    (1, 'wing', 'projects'),
                    (1, 'room', 'blog'),
                    (2, 'chroma:document', 'unrelated cooking memory'),
                    (2, 'wing', 'personal'),
                    (2, 'room', 'misc');
                insert into embedding_fulltext_search(rowid, string_value) values
                    (1, 'O-RAN RIC and xApp notes for AI news automation'),
                    (2, 'unrelated cooking memory');
                """
            )
            con.commit()
            con.close()

            found = MODULE.load_mempalace_context(["O-RAN"], palace_path=Path(temp_dir), limit=3)
            self.assertEqual(len(found), 1)
            self.assertIn("O-RAN RIC", found[0]["content"])
            self.assertEqual(found[0]["wing"], "projects")

    def test_gemma_payload_includes_keyword_and_mempalace_context(self) -> None:
        context = MODULE.DigestContext(
            summary="Daily AI signals.",
            top_cards=[],
            repo_scoreboard=[],
            sections=[],
            source_counts=[],
            keywords=["open ran"],
            mempalace_context=[{"content": "User tracks O-RAN RIC and xApp news.", "wing": "projects", "room": "blog"}],
        )
        payload = MODULE.gemma_overview_payload(datetime(2026, 4, 14, tzinfo=MODULE.KST), context)
        self.assertEqual(payload["keyword_focus"], ["open ran"])
        self.assertIn("mempalace_context", payload)
        self.assertIn("O-RAN RIC", payload["mempalace_context"][0]["content"])
        self.assertIn(MODULE.EDITORIAL_EVIDENCE_RULE, payload["constraints"])

    def test_editorial_summary_does_not_relabel_pick_as_measured_leader(self) -> None:
        pick = {"title": "pick/coding", "source": "github.com", "url": "https://github.com/pick/coding", "rank": 5}
        leader = {"title": "leader/agent", "source": "github.com", "url": "https://github.com/leader/agent", "rank": 1}
        summary = MODULE.issue_summary({"repos": [pick, leader]})
        self.assertTrue(summary.startswith("Repository pick: pick/coding."))
        self.assertNotIn("leader/agent", summary)
        self.assertNotIn("velocity", summary)
        model_card = MODULE.editorial_card_payload(MODULE.to_card(pick))
        self.assertNotIn("rank", model_card)
        self.assertNotIn("score", model_card)

    def test_unsupported_model_claims_use_deterministic_public_copy(self) -> None:
        context = MODULE.DigestContext(
            summary="Repository pick: acme/tool.", top_cards=[], repo_scoreboard=[], sections=[], source_counts=[],
        )
        issue = datetime(2026, 12, 1, tzinfo=MODULE.KST)
        expected = MODULE.fallback_beta_digest(issue, context)
        for field, claim in (
            ("dek", "GitHub velocity is led by acme/tool."),
            ("title", "Fastest-growing repository today"),
            ("lead", "acme/tool is today's biggest GitHub repository."),
            ("takeaways", ["acme/tool ranked #1 on GitHub."]),
            ("article_body", ["acme/tool gained significant traction within 24 hours."]),
        ):
            with (
                self.subTest(claim=claim),
                patch.object(MODULE, "gemma_beta_enabled", return_value=True),
                patch.dict(MODULE.BETA_DIGEST_CACHE, {}, clear=True),
                patch.object(MODULE, "gemma_json_request", return_value={field: claim}) as request,
            ):
                brief = MODULE.generate_gemma_beta_digest(issue, context)
                self.assertEqual(brief, expected)
                unsafe = MODULE.normalize_overview({field: claim}, issue)
                MODULE.BETA_DIGEST_CACHE[MODULE.beta_digest_cache_key(issue, context)] = unsafe.__dict__
                cached = MODULE.generate_gemma_beta_digest(issue, context)
                self.assertEqual(cached, expected)
                request.assert_called_once()

    def test_model_copy_may_report_an_explicit_source_observation(self) -> None:
        card = MODULE.to_card({
            "title": "acme/tool", "source": "github.com", "url": "https://github.com/acme/tool",
            "stars": 63155, "recentStars7d": 674, "repoAgeDays": 396, "publishedHoursAgo": 3214,
        })
        context = MODULE.DigestContext(
            summary="Repository pick: acme/tool.", top_cards=[card], repo_scoreboard=[card], sections=[], source_counts=[],
        )
        issue = datetime(2026, 12, 1, tzinfo=MODULE.KST)
        observation = "The source snapshot reports 674 stars added over seven days for acme/tool."
        with (
            patch.object(MODULE, "gemma_beta_enabled", return_value=True),
            patch.dict(MODULE.BETA_DIGEST_CACHE, {}, clear=True),
            patch.object(MODULE, "gemma_json_request", return_value={"dek": observation}),
        ):
            brief = MODULE.generate_gemma_beta_digest(issue, context)
        self.assertEqual(brief.dek, observation)

    def test_overview_and_caches_cannot_override_curated_counts(self) -> None:
        raw = {
            slug: [
                {"title": f"AI research selection {index}", "source": host, "url": f"https://{host}/test-{index}"}
                for index in range(count)
            ]
            for slug, host, count in (("repos", "github.com", 2), ("papers", "arxiv.org", 8), ("social", "x.com", 1))
        }
        cards = {slug: [MODULE.to_card(item) for item in items] for slug, items in raw.items()}
        cards["hot24"] = [cards["repos"][0], cards["papers"][0]]
        context = MODULE.DigestContext(
            summary=MODULE.issue_summary(raw),
            top_cards=cards["hot24"], repo_scoreboard=cards["repos"], source_counts=[],
            sections=[(slug, heading, description, cards[slug]) for slug, heading, description in MODULE.SECTION_SPECS],
        )
        issue = datetime(2026, 12, 1, tzinfo=MODULE.KST)
        source = MODULE.SourceSnapshot("a" * 64 + ".json", issue)
        payload = MODULE.gemma_overview_payload(issue, context)
        paper_section = next(section for section in payload["digest"]["sections"] if section["slug"] == "papers")
        self.assertEqual(paper_section["selected_count"], 8)
        self.assertEqual(len(paper_section["items"]), 6)
        totals = "2 repo picks, 8 paper picks, and 1 community item made this issue."
        self.assertIn(totals, context.summary)

        safe = {"dek": "An open-source approach to AI research."}
        wrong = {
            "article_body": [
                "The issue includes five community discussions.",
                "It also covers 7 key repository picks and 6 papers.",
            ]
        }
        for mode, draft in (("model", safe), ("model", wrong), ("raw-cache", wrong), ("brief-cache", wrong)):
            with (
                self.subTest(mode=mode, draft=draft),
                patch.object(MODULE, "gemma_beta_enabled", return_value=True),
                patch.dict(MODULE.BETA_DIGEST_CACHE, {}, clear=True),
                patch.object(MODULE.urllib.request.OpenerDirector, "open", side_effect=AssertionError("unexpected network request")),
            ):
                if mode == "model":
                    with patch.object(MODULE, "gemma_json_request", return_value=draft):
                        brief = MODULE.generate_gemma_beta_digest(issue, context)
                else:
                    if mode == "raw-cache":
                        MODULE.BETA_DIGEST_CACHE[MODULE.overview_cache_key(issue, context)] = draft
                    else:
                        cached = MODULE.normalize_overview(draft, issue)
                        MODULE.BETA_DIGEST_CACHE[MODULE.beta_digest_cache_key(issue, context)] = cached.__dict__
                    brief = MODULE.generate_gemma_beta_digest(issue, context)
                self.assertIsNotNone(brief)
                html, _ = MODULE.render_markdown(issue, issue, context, brief, [], source)
                overview = html.split("The issue in one pass", 1)[1].split("</section>", 1)[0]
                self.assertIn(totals, overview)
                if draft is safe:
                    self.assertIn(safe["dek"], html)
                else:
                    self.assertEqual(brief, MODULE.fallback_beta_digest(issue, context))
                    for paragraph in wrong["article_body"]:
                        self.assertNotIn(paragraph, html)


class GenerateNewsDigestSnapshotTests(unittest.TestCase):
    def setUp(self) -> None:
        root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.posts = root / "posts"
        self.vendor = root / "vendor.json"
        self.latest = root / "static" / "latest.json"
        self.hub = root / "data" / "latest.json"
        self.archive = self.posts / "news-digest-archive.md"
        self.enterContext(patch.multiple(
            MODULE, POSTS_DIR=self.posts, SOURCE_PATH=self.vendor, SNAPSHOT_PATH=self.latest,
            GENERATED_DIR=self.hub.parent, NEWS_ASSET_DIR=root / "assets",
            TRANSLATION_CACHE_PATH=self.hub.parent / "translations.json",
            BETA_DIGEST_CACHE_PATH=self.hub.parent / "beta.json",
        ))
        self.enterContext(patch.dict(os.environ, {}, clear=True))
        self.enterContext(patch.object(MODULE.urllib.request.OpenerDirector, "open", side_effect=AssertionError("unexpected network request")))
        self.today = datetime.now(tz=MODULE.KST).replace(hour=0, minute=0, second=0, microsecond=0)

    def run_issue(self, issue: datetime, *options: str) -> None:
        with patch.object(sys, "argv", ["generate_news_digest.py", "--date", issue.date().isoformat(), "--no-mempalace", *options]), redirect_stdout(StringIO()):
            MODULE.main()

    def choose_feed(self, issue: datetime, marker: str) -> None:
        self.vendor.write_text(json.dumps({
            "generatedAt": issue.isoformat(), "errors": [marker], "all": [], "sourceCounts": {},
            "mempalace_context": ["PRIVATE_CONTEXT_TEST_MARKER"],
        }), encoding="utf-8")

    def create_public_snapshot(self, issue: datetime, marker: str) -> tuple[Path, bytes, object]:
        content = (json.dumps({
            "generatedAt": issue.isoformat(), "errors": [marker], "all": [],
            "sourceCounts": {}, "paperCount": 0,
        }, indent=1) + "\n").encode()
        source = MODULE.write_issue_snapshot(content, issue)
        return MODULE.snapshot_archive_dir() / source.filename, content, source

    def test_same_day_keyword_and_daily_reruns_keep_distinct_immutable_sources(self) -> None:
        self.choose_feed(self.today, "first")
        self.run_issue(self.today)
        daily = self.posts / f"{MODULE.digest_stem_for(self.today)}.md"
        first_bytes = self.latest.read_bytes()
        first_name = hashlib.sha256(first_bytes).hexdigest() + ".json"
        self.assertIn(first_name, daily.read_text(encoding="utf-8"))
        originals = tuple(path.read_bytes() for path in (daily, self.latest, self.hub, self.archive))
        self.assertIn("Latest source snapshot", self.archive.read_text(encoding="utf-8"))
        self.assertNotIn(b"PRIVATE_CONTEXT_TEST_MARKER", first_bytes)

        self.choose_feed(self.today, "second")
        self.run_issue(self.today, "--keywords", "ai")
        focused_stem = MODULE.digest_stem_for(self.today, ["ai"])
        focused = self.posts / f"{focused_stem}.md"
        second_name = MODULE.SNAPSHOT_LINK_RE.search(focused.read_text(encoding="utf-8"))[1]
        self.assertNotEqual(first_name, second_name)
        self.assertEqual(tuple(path.read_bytes() for path in (daily, self.latest, self.hub, self.archive)), originals)
        self.assertEqual(json.loads((self.hub.parent / f"{focused_stem}.json").read_bytes())["keywords"], ["ai"])
        self.assertNotIn(focused_stem, self.archive.read_text(encoding="utf-8"))

        self.choose_feed(self.today, "third")
        self.run_issue(self.today)
        new_name = MODULE.SNAPSHOT_LINK_RE.search(daily.read_text(encoding="utf-8"))[1]
        self.assertNotIn(new_name, {first_name, second_name})
        self.assertEqual((MODULE.snapshot_archive_dir() / first_name).read_bytes(), first_bytes)
        self.assertIn(second_name, focused.read_text(encoding="utf-8"))
        self.assertEqual(json.loads((MODULE.snapshot_archive_dir() / second_name).read_bytes())["errors"], ["second"])

    def test_historical_run_reuses_exact_bytes_and_does_not_refresh_latest(self) -> None:
        self.choose_feed(self.today, "rolling")
        self.run_issue(self.today)
        originals = tuple(path.read_bytes() for path in (self.latest, self.hub, self.archive))
        historical = self.today - timedelta(days=2)
        captured = historical - timedelta(days=1)
        path, content, source = self.create_public_snapshot(captured, "historical")
        daily = self.posts / f"{MODULE.digest_stem_for(historical)}.md"
        daily.write_text(source.action(), encoding="utf-8")
        self.run_issue(historical)
        self.run_issue(historical, "--keyword", "open RAN")
        focused = self.posts / f"{MODULE.digest_stem_for(historical, ['open RAN'])}.md"
        for post in (daily, focused):
            self.assertIn(source.action(), post.read_text(encoding="utf-8"))
        self.assertEqual(path.read_bytes(), content)
        self.assertEqual(tuple(path.read_bytes() for path in (self.latest, self.hub, self.archive)), originals)
        with self.assertRaisesRegex(ValueError, "No archived source snapshot"):
            self.run_issue(captured)
        path.write_bytes(content + b"\n")
        with self.assertRaisesRegex(ValueError, "does not match its URL"):
            self.run_issue(historical)

    def test_daily_and_prune_only_keep_recent_navigation_on_published_issues(self) -> None:
        self.posts.mkdir()
        expired = self.today - timedelta(days=3)
        boundary = expired + timedelta(days=1)
        draft = boundary + timedelta(days=1)

        def stub(issue, publish="true", keywords=None):
            stem = MODULE.digest_stem_for(issue, keywords)
            path = self.posts / f"{stem}.md"
            path.write_text(f"---\ndescription: {stem}\npublish: {publish}\n---\n", encoding="utf-8")
            return path, f"/posts/{stem}/"

        def card(url):
            return f'      <a class="news-digest-archive-item" href="{url}">\n        <span>Saved excerpt</span>\n      </a>\n'

        expired_post, expired_url = stub(expired)
        draft_post, draft_url = stub(draft, publish="False # still drafting")
        boundary_post, boundary_url = stub(boundary, publish='"True" # retained')
        focused_post, _ = stub(boundary, keywords=["open RAN"])
        frozen_prefix = (
            'Editorial copy and <time datetime="2026-04-01T08:00:00+09:00">capture time</time>.\n'
            f'An editorial <a href="{expired_url}">reference outside navigation</a>.\n'
            '  <section id="digest-archive" class="news-digest-archive">\n'
            '    <header><h2>Recent issues</h2></header>\n'
            '    <div class="news-digest-archive-list">\n'
        )
        frozen_suffix = (
            '    </div>\n'
            '    <a class="post-cta-link news-digest-archive-link" href="/posts/news-digest-archive/">Browse the monthly archive</a>\n'
            '  </section>\n'
        )

        def frozen_bytes(prefix, cards):
            return (prefix + "".join(cards) + frozen_suffix).replace("\n", "\r\n").encode()

        originals = {post: post.read_text(encoding="utf-8") + frozen_prefix for post in (boundary_post, focused_post)}
        for post, prefix in originals.items():
            post.write_bytes(frozen_bytes(prefix, [card(boundary_url), card(draft_url), card(expired_url)]))

        self.choose_feed(self.today, "daily")
        self.run_issue(self.today, "--retention-days", "3")
        today_url = f"/posts/{MODULE.digest_stem_for(self.today)}/"
        today_post = self.posts / f"{MODULE.digest_stem_for(self.today)}.md"
        self.assertFalse(expired_post.exists())
        self.assertTrue(draft_post.exists())
        self.assertIn(boundary_url, today_post.read_text(encoding="utf-8"))
        for post, prefix in originals.items():
            self.assertEqual(post.read_bytes(), frozen_bytes(prefix, [card(boundary_url)]))
        for text in (today_post.read_text(encoding="utf-8"), self.archive.read_text(encoding="utf-8")):
            self.assertNotIn(expired_url, text)
            self.assertNotIn(draft_url, text)
        hub = json.loads(self.hub.read_bytes())
        self.assertEqual([entry["url"] for entry in hub["archives"]], [today_url, boundary_url])

        self.run_issue(self.today + timedelta(days=1), "--prune-only", "--retention-days", "3")
        self.assertFalse(boundary_post.exists())
        self.assertEqual(focused_post.read_bytes(), frozen_bytes(originals[focused_post], []))
        for text in (today_post.read_text(encoding="utf-8"), self.archive.read_text(encoding="utf-8")):
            self.assertNotIn(boundary_url, text)
        self.assertEqual([entry["url"] for entry in json.loads(self.hub.read_bytes())["archives"]], [today_url])

    def test_prune_only_preserves_old_snapshot_referenced_by_retained_issue(self) -> None:
        self.choose_feed(self.today, "rolling")
        self.run_issue(self.today)
        old = self.today - timedelta(days=60)
        boundary = old + timedelta(days=1)
        shared, _, shared_source = self.create_public_snapshot(old, "shared")
        dropped, _, dropped_source = self.create_public_snapshot(old, "orphaned")
        new, _, _ = self.create_public_snapshot(boundary, "boundary")
        old_post = self.posts / f"{MODULE.digest_stem_for(old)}.md"
        old_beta = self.posts / f"{old.date()}-ai-news-beta-digest.md"
        kept_post = self.posts / f"{MODULE.digest_stem_for(boundary)}.md"
        old_post.write_text(shared_source.action(), encoding="utf-8")
        old_beta.write_text(dropped_source.action(), encoding="utf-8")
        kept_post.write_text(shared_source.action(), encoding="utf-8")
        self.vendor.unlink()
        self.run_issue(self.today, "--prune-only", "--retention-days", "0")
        self.assertTrue(dropped.exists())
        self.run_issue(self.today, "--prune-only")
        self.assertFalse(old_post.exists())
        self.assertFalse(old_beta.exists())
        self.assertFalse(dropped.exists())
        self.assertTrue(kept_post.exists())
        self.assertTrue(shared.exists())
        self.assertTrue(new.exists())


class GenerateNewsDigestRetentionTests(unittest.TestCase):


    def test_prune_old_digests_keeps_recent_60_days_and_archive(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            posts_dir = Path(temp_dir)
            old_file = posts_dir / "2026-09-26-ai-news-digest.md"
            old_beta = posts_dir / "2026-09-20-ai-news-beta-digest.md"
            boundary_file = posts_dir / "2026-09-27-ai-news-digest.md"
            latest_file = posts_dir / "2026-11-25-ai-news-digest.md"
            archive_file = posts_dir / "news-digest-archive.md"
            for file_path in (old_file, old_beta, boundary_file, latest_file, archive_file):
                file_path.write_text("---\ntitle: test\n---\n", encoding="utf-8")

            removed = MODULE.prune_old_digests(
                datetime(2026, 11, 25, tzinfo=MODULE.KST),
                retention_days=60,
                posts_dir=posts_dir,
            )
            self.assertEqual([path.name for path in removed], [old_beta.name, old_file.name])
            self.assertFalse(old_file.exists())
            self.assertFalse(old_beta.exists())
            self.assertTrue(boundary_file.exists())
            self.assertTrue(latest_file.exists())
            self.assertTrue(archive_file.exists())

    def test_recent_digest_memory_captures_compact_rows_and_cools_down_repeats(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            posts_dir = Path(temp_dir)
            yesterday = posts_dir / "2026-11-24-ai-news-digest.md"
            yesterday.write_text(
                (
                    '<a class="news-digest-compact-row" href="https://github.com/acme/repeat-agent">'
                    '<span class="news-digest-row-visual"><strong>GH</strong></span>'
                    '<strong data-pretext-target>acme/repeat-agent</strong>'
                    '<p>Autonomous coding agent benchmark harness</p></a>'
                ),
                encoding="utf-8",
            )
            with patch.object(MODULE, "POSTS_DIR", posts_dir):
                memory = MODULE.load_recent_digest_memory(datetime(2026, 11, 25, tzinfo=MODULE.KST))
            self.assertEqual(memory.days_loaded, 1)
            self.assertEqual(memory.canonical_keys["repo::acme/repeat-agent"], 1)
            self.assertEqual(memory.key_last_seen_days["repo::acme/repeat-agent"], 1)
            repeated = {
                "title": "acme/repeat-agent — Autonomous coding agent",
                "url": "https://github.com/acme/repeat-agent",
                "source": "github_hot",
                "type": "repo",
            }
            fresh = {
                "title": "acme/fresh-kernel — Fast FP8 attention kernel",
                "url": "https://github.com/acme/fresh-kernel",
                "source": "github_hot",
                "type": "repo",
            }
            with patch.object(MODULE, "RECENT_DIGEST_MEMORY", memory):
                self.assertGreater(MODULE.recent_digest_penalty(repeated), 10.0)
                self.assertLessEqual(MODULE.recent_digest_penalty(fresh), 0.0)
                picked = MODULE.prefer_fresh_candidates([repeated, fresh])
                self.assertEqual([item["url"] for item in picked], [fresh["url"]])

    def test_a_repeat_costs_less_for_every_week_that_passed(self) -> None:
        item = {"title": "acme/repeat", "url": "https://github.com/acme/repeat", "source": "github_hot", "type": "repo"}
        fresh = {"title": "acme/fresh", "url": "https://github.com/acme/fresh", "source": "github_hot", "type": "repo"}
        issue = datetime(2026, 11, 30, tzinfo=MODULE.KST)
        penalties, repeated = [], []
        for days in (7, 14, 21, 28):
            with tempfile.TemporaryDirectory() as directory, patch.object(MODULE, "POSTS_DIR", Path(directory)):
                day = (issue - timedelta(days=days)).date()
                (Path(directory) / f"{day}-ai-news-digest.md").write_text(f'<a href="{item["url"]}"><h3>{item["title"]}</h3></a>', encoding="utf-8")
                memory = MODULE.load_recent_digest_memory(issue)
            with patch.object(MODULE, "RECENT_DIGEST_MEMORY", memory):
                penalties.append(MODULE.recent_digest_penalty(item))
                repeated.append(item in MODULE.prefer_fresh_candidates([item, fresh]))
        self.assertEqual(penalties, sorted(set(penalties), reverse=True))
        self.assertEqual(repeated, [False, True, True, True])

    def test_repo_velocity_prefers_emerging_breakout_over_stagnant_incumbent(self) -> None:
        emerging = {
            "title": "nova/fast-vllm — New speculative decoder",
            "url": "https://github.com/nova/fast-vllm",
            "source": "github_hot",
            "type": "repo",
            "stars": 1800,
            "recentStars7d": 1200,
            "repoAgeDays": 18,
        }
        incumbent = {
            "title": "legacy/mega-wrapper — Old LLM wrapper",
            "url": "https://github.com/legacy/mega-wrapper",
            "source": "github_hot",
            "type": "repo",
            "stars": 95000,
            "recentStars7d": 150,
            "repoAgeDays": 980,
        }
        self.assertGreater(MODULE.repo_local_bonus(emerging), MODULE.repo_local_bonus(incumbent))

    def test_detect_trend_clusters_scores_cross_source_bursts_with_fresh_leads(self) -> None:
        items = [
            {
                "title": "acme/kv-cache-engine — Sub-millisecond vLLM inference engine",
                "url": "https://github.com/acme/kv-cache-engine",
                "source": "github_hot",
                "type": "repo",
                "score": 8.2,
            },
            {
                "title": "FlashKV: Quantized KV-Cache Compression for Long-Context Serving",
                "url": "https://arxiv.org/abs/2611.12345",
                "source": "arxiv",
                "type": "paper",
                "score": 7.6,
            },
            {
                "title": "FP4 Serving Throughput Analysis on Blackwell",
                "url": "https://huggingface.co/papers/2611.12346",
                "source": "hf_papers",
                "type": "paper",
                "score": 7.4,
            },
        ]
        with patch.object(MODULE, "RECENT_DIGEST_MEMORY", MODULE.RecentDigestMemory()):
            trends = MODULE.detect_trend_clusters(items, limit=4)
        self.assertTrue(trends)
        top = trends[0]
        self.assertEqual(top["slug"], "inference")
        self.assertGreaterEqual(len(top["sources"]), 2)
        self.assertEqual(len({item["source"] for item in top["items"]}), 2)
        self.assertLessEqual(top["burst_ratio"], 4.5)

    def test_topic_memberships_overlap_and_check_only_four_prior_weeks(self) -> None:
        issue = datetime(2026, 12, 1, tzinfo=MODULE.KST)
        items = [
            {"title": "KV cache serving with vLLM for coding", "source": "arxiv.org", "url": "https://arxiv.org/abs/2611.00111", "publishedHoursAgo": 1},
            {"title": "Quantized inference on Blackwell for coding", "source": "arxiv.org", "url": "https://arxiv.org/abs/2611.00222", "publishedHoursAgo": 400},
        ]
        with tempfile.TemporaryDirectory() as directory, patch.object(MODULE, "POSTS_DIR", Path(directory)):
            for offset, item in [(0, items[1]), (28, items[0]), (29, items[1])]:
                day = (issue - timedelta(days=offset)).date()
                (Path(directory) / f"{day}-ai-news-digest.md").write_text(
                    f'<a href="{item["url"]}"><h3>{item["title"]}</h3></a>', encoding="utf-8"
                )
            memory = MODULE.load_recent_digest_memory(issue)
        with patch.object(MODULE, "RECENT_DIGEST_MEMORY", memory):
            trends = MODULE.detect_trend_clusters(items)
        counts = {trend["slug"]: (trend["count"], trend["fresh_count"]) for trend in trends}
        self.assertEqual(counts, {"inference": (2, 1), "coding": (2, 1)})

if __name__ == "__main__":
    unittest.main()
