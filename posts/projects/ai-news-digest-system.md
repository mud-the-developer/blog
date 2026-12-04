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
tags: [project, system, llm, news, cloudflare]
description: Automated daily AI/research signal brief paired with an interactive multi-source candidate search and draft exporter running on Cloudflare Pages Functions.
publish: true
---

## Overview

An automated research signal desk that aggregates arXiv papers, GitHub repositories, and technical sources into daily structured digests while providing an interactive search-and-draft tool for custom topics.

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

- **Daily Digest Generator**: GitHub Actions runs `scripts/generate_news_digest.py` to publish daily briefs under `/news/`. An issue links its collection snapshot and capture time. The snapshot lists collected candidates, not necessarily every paper mentioned in the finished issue.
- **Interactive Search Desk**: Cloudflare Pages Functions (`/api/news-search`, `/api/focused-issue`) let readers select sources, export a Markdown draft, or save it as PDF through the browser print dialog. The selected source cards appear separately from the generated copy; the list does not verify the draft's claims.
- **Static + Edge Hybrid**: Core archives are statically compiled with Rust/Askama for fast loads while interactive queries execute on the edge.

## Automated Endpoints

- Daily Desk: [AI News Digest](/news/)
- Interactive Search: [News Search](/news/search/)
