---
title: AI News Digest & Interactive Source Search Desk
slug: ai-news-digest-system
date: 2026-06-09
period: 2026 – Present
role: Blog Automation · Python + Rust + Cloudflare Functions
category: system
status: active
featured: true
themes: [hybrid-llm, systems]
stack: [Python, Rust, Cloudflare Functions, Askama]
demo_url: /news/search/
demo_label: Search news sources
repo: https://github.com/mud-the-developer/blog
tags: [project, system, llm, news, cloudflare, search, trend radar, arxiv, papers, github, digest, sources]
description: Read a daily research briefing or follow a question across papers, code and discussion. Pick sources, check the originals and export a draft without publishing it.
publish: true
---

<div class="project-opening">
<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/ai-news-digest-system-dark.png?v=1" width="1280" height="720"><img src="/assets/media/project-plates/ai-news-digest-system.png?v=1" width="1280" height="720" alt="Four video research candidates from December 2, 2026: a survey, ProxyVerse-15K, DuoEdit and DominoPlanner. An illustrative selection of the survey and DuoEdit becomes a Markdown reading list, not a generated issue." decoding="async"></picture>
  <figcaption>The survey and DuoEdit are example picks from the <a href="https://github.com/mud-the-developer/blog/blob/303b04576083020c27f63725f04973c55e5af3c7/static/news/data/snapshots/2ec85f8f4b1727ba14f277463a7eb8b89c921e2b111e95d6b3ae630ba6b6c1ed.json">December 2, 2026 candidate snapshot</a>.</figcaption>
</figure>
<div>

## Overview

Some mornings I want to know what researchers and engineers are talking about. Other days I have one question: who has released code for a paper I just read?

I built the [daily digest](/news/) for the first kind of reading and [News Search](/news/search/) for the second. Both keep links to the original work. A paper can turn up in the day’s collection without making it into the published briefing.

</div>
</div>

## Reading a daily issue

The **Trend Radar** counts topics in the available collection. A paper about video editing can count toward two topics. A larger share means a larger slice of the collection, not more engagement. **Not seen** means no match in the available issues from the previous seven days. An older paper can qualify.

The [selection rules](https://github.com/mud-the-developer/blog/blob/748b86384a8f80af2687c97e2fb1f4bf380fc603/docs/news-automation.md#L31-L51) balance relevance, variety and prior appearances. An issue links the exact snapshot used for that edition. It’s a trimmed collection of candidates, not the entire upstream feed or a list of citations.

## Following one question

For a question about open radio networks, I search `open RAN` across arXiv and GitHub. I start with the exact keywords, then try the optional expanded query if authors use different terms. I open the paper and repository before choosing which cards to keep.

On the live desk, **Draft from selected news** uses those cards. The issue date labels the draft. It doesn’t turn the search into a historical lookup. I compare the claims with the originals, then download Markdown or use the browser’s print dialog to save a PDF. Neither action publishes an issue.

The example below stops one step earlier. It collects the links for a reading list, using a fixed set of video papers so the selection stays reproducible.

<figure class="project-action" data-project-action="ai-news-digest-system">
  <figcaption><strong>Build a source packet: video research</strong></figcaption>
  <p class="action-note">Choose from four papers in the <a data-news-snapshot href="https://github.com/mud-the-developer/blog/blob/303b04576083020c27f63725f04973c55e5af3c7/static/news/data/snapshots/2ec85f8f4b1727ba14f277463a7eb8b89c921e2b111e95d6b3ae630ba6b6c1ed.json">December 2, 2026 candidate snapshot</a>, captured <time datetime="2026-12-02T21:41:18.870234+09:00">at 9:41 PM KST</time>. The snapshot includes papers the issue did not cite. Your download is a reading list with the selected titles, links and capture time, not an AI-written issue.</p>
  <div class="action-grid" role="group" aria-label="Video research sources">
    <div class="action-panel" data-news-source>
      <p><strong>Survey</strong><br><a href="https://huggingface.co/papers/2612.02428">Video Models as Generative Renderers: Foundations, Interfaces, Systems, and Beyond</a></p>
      <label data-news-pick hidden><input type="checkbox"> Include the survey</label>
    </div>
    <div class="action-panel" data-news-source>
      <p><strong>Training data</strong><br><a href="https://huggingface.co/papers/2611.36315">ProxyVerse-15K: Scaling Editable 3D Proxies for Real Video through Harness Distillation</a></p>
      <label data-news-pick hidden><input type="checkbox"> Include ProxyVerse-15K</label>
    </div>
    <div class="action-panel" data-news-source>
      <p><strong>Local editing</strong><br><a href="https://huggingface.co/papers/2611.35509">DuoEdit: A Unified Local Video Editing Model Learning Only Two Primitive Operators</a></p>
      <label data-news-pick hidden><input type="checkbox"> Include DuoEdit</label>
    </div>
    <div class="action-panel" data-news-source>
      <p><strong>Physics controls</strong><br><a href="https://huggingface.co/papers/2612.02403">DominoPlanner: Making Physical Dynamics Programmable in Video Generation</a></p>
      <label data-news-pick hidden><input type="checkbox"> Include DominoPlanner</label>
    </div>
  </div>
  <div class="action-controls" data-news-export-controls hidden>
    <span role="status" data-news-selection>0 of 4 sources selected</span>
    <button type="button" data-news-export disabled>Download Markdown packet</button>
  </div>
  <p class="action-note"><a href="/news/search/">Open News Search</a> to search other sources and request a separate, unpublished draft.</p>
</figure>

## Architecture

GitHub Actions runs `scripts/generate_news_digest.py` for the published edition. Rust and Askama build the static archive. The [search service](https://github.com/mud-the-developer/blog/blob/748b86384a8f80af2687c97e2fb1f4bf380fc603/functions/api/news-search.js#L648-L740) and draft writer run separately as Cloudflare Pages Functions, so reading an existing issue doesn’t depend on a live search.

**Unavailable** is different from **no matches**. X, LinkedIn, GeekNews and Endigest use the latest snapshot. Hugging Face Papers can fall back to it. Google Scholar may give me a search link instead of a selectable result. The [draft desk](https://github.com/mud-the-developer/blog/blob/748b86384a8f80af2687c97e2fb1f4bf380fc603/src/blog-lab-machine.mjs#L174-L208) keeps source cards separate from the generated text so I can review it. It does not verify the claims for me.

## Automated Endpoints

- [Read the digest and Trend Radar](/news/) · [Search and draft a new issue](/news/search/)
- [Daily collection, retention and publishing](https://github.com/mud-the-developer/blog/blob/748b86384a8f80af2687c97e2fb1f4bf380fc603/docs/news-automation.md)
