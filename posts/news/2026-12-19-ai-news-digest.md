---
title: "Engineering Agentic Systems and Workspaces"
description: "A look at recent open-source repositories and research papers focusing on agent memory, spatial reasoning, and software engineering infrastructure."
date: 2026-12-19
tags: [news, news-brief, ai, radar]
publish: true
content-classes: [news-digest-note]
---
<div class="news-digest-shell">
  <section class="news-digest-hero">
    <div class="news-digest-hero-copy">
      <p class="section-kicker">Daily Signal Brief</p>
      <h1 data-pretext-target>Engineering Agentic Systems and Workspaces</h1>
      <p class="news-digest-lead" data-pretext-target>A look at recent open-source repositories and research papers focusing on agent memory, spatial reasoning, and software engineering infrastructure.</p>
      <div class="news-digest-actions" role="group" aria-label="News actions">
        <a class="post-cta-link" href="/news/data/snapshots/89392883a477fb2518a874376c22794600cf51c8cbe8cc3b7916d9ca1bc310af.json" target="_blank" rel="noreferrer">Source snapshot · captured <time datetime="2026-12-19T04:17:41.587809+09:00">Dec 19, 2026 · 4:17 AM KST</time></a>
        <a class="post-cta-link" href="#digest-archive">Digest archive</a>
        <a class="post-cta-link" href="/posts/news-digest-archive/">Monthly archive</a>
      </div>
    </div>
    <div class="news-digest-meta-grid">
      <div class="news-digest-meta-card">
        <span class="news-digest-meta-label">Issue date</span>
        <strong><time datetime="2026-12-19">Dec 19, 2026</time></strong>
      </div>
      <div class="news-digest-meta-card">
        <span class="news-digest-meta-label">Top trend</span>
        <strong>Agentic Systems</strong>
      </div>
      <div class="news-digest-meta-card">
        <span class="news-digest-meta-label">Signals</span>
        <strong>10 repos · 10 papers</strong>
      </div>
    </div>
  </section>

  <section class="news-digest-signal-brief" data-digest-layout="editorial-signal" aria-label="Daily signal brief">
    <header class="news-digest-section-head">
      <p class="section-kicker">Daily Brief</p>
      <h2 data-pretext-target>Today’s read list</h2>
    </header>
    <div class="news-digest-visual-brief" data-news-visual-summary aria-label="Issue signal charts and pipeline">
      <article class="news-visual-card">
        <div class="news-visual-head">
          <span>Topic radar</span>
          <strong>155 topic memberships · 104 not seen in prior issues</strong>
        </div>
        <svg class="news-visual-svg" viewBox="0 0 540 220" role="img" aria-label="Topic memberships and prior-issue comparison" aria-describedby="news-topic-chart-caption">
          <g font-family="var(--font-mono)" font-size="10" fill="var(--muted)">
            <text x="154" y="22" text-anchor="middle">0</text>
            <text x="262" y="22" text-anchor="middle">40</text>
            <text x="370" y="22" text-anchor="middle">80</text>
          </g>
          <g stroke="var(--line)" stroke-width="1">
            <line x1="154" y1="30" x2="154" y2="184" />
            <line x1="262" y1="30" x2="262" y2="184" stroke-dasharray="3 3" />
            <line x1="370" y1="30" x2="370" y2="184" stroke-dasharray="3 3" />
          </g>
          <g>
            <text x="144" y="53" text-anchor="end" font-family="var(--font-display)" font-size="12.5" font-weight="600" fill="var(--ink)">Agentic Systems</text>
            <rect x="154" y="40" width="216" height="18" rx="4" fill="var(--paper-2)" stroke="var(--line)" stroke-width="1" />
            <rect x="154" y="40" width="202.5" height="18" rx="4" fill="var(--accent)" fill-opacity="0.2" stroke="var(--accent)" stroke-width="1" stroke-dasharray="3 2" />
            <rect x="154" y="40" width="143.1" height="18" rx="4" fill="var(--accent)" />
            <text x="380" y="53" font-family="var(--font-mono)" font-size="12.5" font-weight="700" fill="var(--ink)">75</text>
            <text x="412" y="53" font-family="var(--font-mono)" font-size="10.5" fill="var(--muted)">6 feeds · 2.1×</text>
          </g>
          <g>
            <text x="144" y="91" text-anchor="end" font-family="var(--font-display)" font-size="12.5" font-weight="600" fill="var(--ink)">Frontier Models</text>
            <rect x="154" y="78" width="216" height="18" rx="4" fill="var(--paper-2)" stroke="var(--line)" stroke-width="1" />
            <rect x="154" y="78" width="108.0" height="18" rx="4" fill="var(--accent-2)" fill-opacity="0.2" stroke="var(--accent-2)" stroke-width="1" stroke-dasharray="3 2" />
            <rect x="154" y="78" width="70.2" height="18" rx="4" fill="var(--accent-2)" />
            <text x="380" y="91" font-family="var(--font-mono)" font-size="12.5" font-weight="700" fill="var(--ink)">40</text>
            <text x="412" y="91" font-family="var(--font-mono)" font-size="10.5" fill="var(--muted)">5 feeds · 1.0×</text>
          </g>
          <g>
            <text x="144" y="129" text-anchor="end" font-family="var(--font-display)" font-size="12.5" font-weight="600" fill="var(--ink)">AI Coding &amp; Dev</text>
            <rect x="154" y="116" width="216" height="18" rx="4" fill="var(--paper-2)" stroke="var(--line)" stroke-width="1" />
            <rect x="154" y="116" width="78.3" height="18" rx="4" fill="var(--accent)" fill-opacity="0.2" stroke="var(--accent)" stroke-width="1" stroke-dasharray="3 2" />
            <rect x="154" y="116" width="45.9" height="18" rx="4" fill="var(--accent)" />
            <text x="380" y="129" font-family="var(--font-mono)" font-size="12.5" font-weight="700" fill="var(--ink)">29</text>
            <text x="412" y="129" font-family="var(--font-mono)" font-size="10.5" fill="var(--muted)">5 feeds · 0.9×</text>
          </g>
          <g>
            <text x="144" y="167" text-anchor="end" font-family="var(--font-display)" font-size="12.5" font-weight="600" fill="var(--ink)">Retrieval &amp; Memory</text>
            <rect x="154" y="154" width="216" height="18" rx="4" fill="var(--paper-2)" stroke="var(--line)" stroke-width="1" />
            <rect x="154" y="154" width="29.7" height="18" rx="4" fill="var(--accent-2)" fill-opacity="0.2" stroke="var(--accent-2)" stroke-width="1" stroke-dasharray="3 2" />
            <rect x="154" y="154" width="21.6" height="18" rx="4" fill="var(--accent-2)" />
            <text x="380" y="167" font-family="var(--font-mono)" font-size="12.5" font-weight="700" fill="var(--ink)">11</text>
            <text x="412" y="167" font-family="var(--font-mono)" font-size="10.5" fill="var(--muted)">4 feeds · 0.8×</text>
          </g>
          <g font-family="var(--font-mono)" font-size="10.5" fill="var(--muted)">
            <rect x="154" y="197" width="12" height="8" rx="2" fill="var(--accent)" />
            <text x="172" y="205">Not in prior issues</text>
            <rect x="298" y="197" width="12" height="8" rx="2" fill="var(--accent)" fill-opacity="0.2" stroke="var(--accent)" stroke-width="1" stroke-dasharray="2 1.5" />
            <text x="316" y="205">All memberships</text>
            <text x="532" y="205" text-anchor="end">Share ratio</text>
          </g>
        </svg>
        <p class="news-visual-caption" id="news-topic-chart-caption"><small>Items can count under two topics. Solid bars show memberships not seen in issues from the previous seven days. Share ratios compare the current candidate pool with a reference share.</small></p>
      </article>
      <article class="news-visual-card">
        <div class="news-visual-head">
          <span>Source mix &amp; pipeline</span>
          <strong>30 curated · 6 feeds</strong>
        </div>
        <svg class="news-visual-svg" viewBox="0 0 380 220" role="img" aria-label="Curated source mix donut chart and daily news pipeline">
          <circle cx="68" cy="74" r="44" fill="none" stroke="var(--line)" stroke-width="15" />
          <circle cx="68" cy="74" r="44" fill="none" stroke="var(--accent)" stroke-opacity="1" stroke-width="15" stroke-dasharray="90.2 276.5" stroke-dashoffset="-0.0" transform="rotate(-90 68 74)" />
          <circle cx="68" cy="74" r="44" fill="none" stroke="var(--accent-2)" stroke-opacity="1" stroke-width="15" stroke-dasharray="71.7 276.5" stroke-dashoffset="-92.2" transform="rotate(-90 68 74)" />
          <circle cx="68" cy="74" r="44" fill="none" stroke="var(--accent)" stroke-opacity="0.58" stroke-width="15" stroke-dasharray="44.1 276.5" stroke-dashoffset="-165.9" transform="rotate(-90 68 74)" />
          <circle cx="68" cy="74" r="44" fill="none" stroke="var(--accent-2)" stroke-opacity="0.58" stroke-width="15" stroke-dasharray="34.9 276.5" stroke-dashoffset="-212.0" transform="rotate(-90 68 74)" />
          <circle cx="68" cy="74" r="44" fill="none" stroke="var(--ink)" stroke-opacity="0.48" stroke-width="15" stroke-dasharray="16.4 276.5" stroke-dashoffset="-248.8" transform="rotate(-90 68 74)" />
          <circle cx="68" cy="74" r="44" fill="none" stroke="var(--muted)" stroke-opacity="0.62" stroke-width="15" stroke-dasharray="7.2 276.5" stroke-dashoffset="-267.2" transform="rotate(-90 68 74)" />
          <text x="68" y="72" text-anchor="middle" font-family="var(--font-mono)" font-size="22" font-weight="700" fill="var(--ink)">30</text>
          <text x="68" y="88" text-anchor="middle" font-family="var(--font-mono)" font-size="9.5" font-weight="600" letter-spacing="0.08em" fill="var(--muted)">SIGNALS</text>
          <g>
            <circle cx="144" cy="23" r="4" fill="var(--accent)" fill-opacity="1" />
            <text x="158" y="26" font-family="var(--font-display)" font-size="11.5" font-weight="550" fill="var(--ink)">GitHub</text>
            <text x="370" y="26" text-anchor="end" font-family="var(--font-mono)" font-size="11" fill="var(--muted)"><tspan fill="var(--ink)" font-weight="700">10</tspan> · 33%</text>
          </g>
          <g>
            <rect x="140" y="39" width="8" height="8" rx="1.5" fill="var(--accent-2)" fill-opacity="1" />
            <text x="158" y="46" font-family="var(--font-display)" font-size="11.5" font-weight="550" fill="var(--ink)">HF Papers</text>
            <text x="370" y="46" text-anchor="end" font-family="var(--font-mono)" font-size="11" fill="var(--muted)"><tspan fill="var(--ink)" font-weight="700">8</tspan> · 27%</text>
          </g>
          <g>
            <rect x="140.5" y="59.5" width="7" height="7" transform="rotate(45 144 63)" fill="var(--accent)" fill-opacity="0.58" />
            <text x="158" y="66" font-family="var(--font-display)" font-size="11.5" font-weight="550" fill="var(--ink)">GeekNews</text>
            <text x="370" y="66" text-anchor="end" font-family="var(--font-mono)" font-size="11" fill="var(--muted)"><tspan fill="var(--ink)" font-weight="700">5</tspan> · 17%</text>
          </g>
          <g>
            <polygon points="144,79 148,87 140,87" fill="var(--accent-2)" fill-opacity="0.58" />
            <text x="158" y="86" font-family="var(--font-display)" font-size="11.5" font-weight="550" fill="var(--ink)">X</text>
            <text x="370" y="86" text-anchor="end" font-family="var(--font-mono)" font-size="11" fill="var(--muted)"><tspan fill="var(--ink)" font-weight="700">4</tspan> · 13%</text>
          </g>
          <g>
            <circle cx="144" cy="103" r="3.5" fill="none" stroke="var(--ink)" stroke-opacity="0.48" stroke-width="2" />
            <text x="158" y="106" font-family="var(--font-display)" font-size="11.5" font-weight="550" fill="var(--ink)">arXiv</text>
            <text x="370" y="106" text-anchor="end" font-family="var(--font-mono)" font-size="11" fill="var(--muted)"><tspan fill="var(--ink)" font-weight="700">2</tspan> · 7%</text>
          </g>
          <g>
            <rect x="139" y="121" width="10" height="4" rx="2" fill="var(--muted)" fill-opacity="0.62" />
            <text x="158" y="126" font-family="var(--font-display)" font-size="11.5" font-weight="550" fill="var(--ink)">LinkedIn</text>
            <text x="370" y="126" text-anchor="end" font-family="var(--font-mono)" font-size="11" fill="var(--muted)"><tspan fill="var(--ink)" font-weight="700">1</tspan> · 3%</text>
          </g>
          <line x1="8" y1="146" x2="372" y2="146" stroke="var(--line)" stroke-width="1" />
          <g>
            <rect x="8" y="160" width="104" height="46" rx="9" fill="var(--paper-2)" stroke="var(--line)" stroke-width="1" />
            <text x="60" y="179" text-anchor="middle" font-family="var(--font-mono)" font-size="10" font-weight="700" fill="var(--ink)">6 FEEDS</text>
            <text x="60" y="195" text-anchor="middle" font-family="var(--font-display)" font-size="9.5" fill="var(--muted)">Across sources</text>
            <line x1="115" y1="183" x2="131" y2="183" stroke="var(--muted)" stroke-width="1.2" />
            <polygon points="135,183 129,179.5 129,186.5" fill="var(--muted)" />
            <rect x="138" y="160" width="104" height="46" rx="9" fill="var(--paper-2)" stroke="var(--line)" stroke-width="1" />
            <text x="190" y="179" text-anchor="middle" font-family="var(--font-mono)" font-size="10" font-weight="700" fill="var(--ink)">CURATION</text>
            <text x="190" y="195" text-anchor="middle" font-family="var(--font-display)" font-size="9.5" fill="var(--muted)">Prior-issue checks</text>
            <line x1="245" y1="183" x2="261" y2="183" stroke="var(--muted)" stroke-width="1.2" />
            <polygon points="265,183 259,179.5 259,186.5" fill="var(--muted)" />
            <rect x="268" y="160" width="104" height="46" rx="9" fill="var(--paper)" stroke="var(--accent)" stroke-width="1.4" />
            <text x="320" y="179" text-anchor="middle" font-family="var(--font-mono)" font-size="10" font-weight="700" fill="var(--accent)">DAILY BRIEF</text>
            <text x="320" y="195" text-anchor="middle" font-family="var(--font-mono)" font-size="9.5" fill="var(--muted)">2026-12-19</text>
          </g>
        </svg>
      </article>
    </div>
    <div class="news-digest-lead-strip" aria-label="Editorial picks and context">
      <article class="news-digest-lead-story">
        <p class="section-kicker">Trend radar</p>
        <h3 data-pretext-target>Cross-source clusters today</h3>
        <ul class="news-trend-inline-list">
          <li class="news-trend-inline-item"><a href="https://github.com/firecrawl/firecrawl" target="_blank" rel="noreferrer"><strong>Agentic Systems</strong><span>6 feeds · 2.1× share ratio · GeekNews + GitHub + HF Papers + LinkedIn + X + arXiv</span></a></li>
          <li class="news-trend-inline-item"><a href="https://github.com/mksglu/context-mode" target="_blank" rel="noreferrer"><strong>Frontier Models</strong><span>5 feeds · GeekNews + GitHub + HF Papers + LinkedIn + X</span></a></li>
          <li class="news-trend-inline-item"><a href="https://github.com/mksglu/context-mode" target="_blank" rel="noreferrer"><strong>AI Coding &amp; Dev</strong><span>5 feeds · GeekNews + GitHub + HF Papers + X + arXiv</span></a></li>
          <li class="news-trend-inline-item"><a href="https://github.com/volcengine/OpenViking" target="_blank" rel="noreferrer"><strong>Retrieval &amp; Memory</strong><span>4 feeds · GeekNews + GitHub + HF Papers + LinkedIn</span></a></li>
        </ul>
      </article>
      <div class="news-digest-lead-cards">
        <a class="news-digest-lead-card news-digest-lead-card--repo" href="https://github.com/firecrawl/firecrawl" target="_blank" rel="noreferrer">
          <span class="news-digest-lead-index">GH</span>
          <strong data-pretext-target>firecrawl/firecrawl</strong>
          <em>GitHub · 150.3k stars</em>
        </a>
        <a class="news-digest-lead-card news-digest-lead-card--paper" href="https://huggingface.co/papers/2612.26210" target="_blank" rel="noreferrer">
          <span class="news-digest-lead-index">HF</span>
          <strong data-pretext-target>SceneCompiler: Build Less, See Better for Token-Efficient Spatial Reasoning over Videos</strong>
          <em>HF Papers · 19h ago paper</em>
        </a>
        <a class="news-digest-lead-card news-digest-lead-card--social" href="https://news.hada.io/topic?id=39251&amp;utm_source=geeknews&amp;utm_medium=rss&amp;utm_campaign=news" target="_blank" rel="noreferrer">
          <span class="news-digest-lead-index">GN</span>
          <strong data-pretext-target>Anthropic&#x27;s Rattle - Rust-style programming language that formally verifies even executable fil…</strong>
          <em>GeekNews · Community wire</em>
        </a>
      </div>
    </div>
    <div class="news-digest-signal-board">
      <section class="news-digest-signal-column">
        <p class="section-kicker">Repo picks</p>
        <h3 data-pretext-target>Repository Picks</h3>
        <p data-pretext-target>GitHub projects selected for this issue.</p>
      <div class="news-digest-compact-list">
        <a class="news-digest-compact-row news-digest-compact-row--repo" href="https://github.com/firecrawl/firecrawl" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--github-com" aria-hidden="true">
            <strong>GH</strong>
            <em>Repo</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--github-com">
              <span class="news-digest-source-mark" aria-hidden="true">GH</span>
              <span class="news-digest-source-label">GitHub</span>
            </span>
            <strong data-pretext-target>firecrawl/firecrawl</strong>
            <span data-pretext-target>Firecrawl is the knowledge infrastructure to make your agents smarter. It connects your agents to the web, and to Alexandria, our library of everything else. Updated 158d ago. 150288 stars,…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>150.3k</strong>
            <em>stars</em>
            <span>+800/7d · created 977d ago · updated 158d ago</span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--repo" href="https://github.com/nexu-io/open-design" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--github-com" aria-hidden="true">
            <strong>GH</strong>
            <em>Repo</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--github-com">
              <span class="news-digest-source-mark" aria-hidden="true">GH</span>
              <span class="news-digest-source-label">GitHub</span>
            </span>
            <strong data-pretext-target>nexu-io/open-design</strong>
            <span data-pretext-target>The 1st Collaborative AI Design Agent Workspace. Local-first and open source. Create motion, prototypes, websites, apps, dashboards, presentations, images, and videos with your team and AI…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>80.3k</strong>
            <em>stars</em>
            <span>+800/7d · created 235d ago · updated 150d ago</span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--repo" href="https://github.com/volcengine/OpenViking" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--github-com" aria-hidden="true">
            <strong>GH</strong>
            <em>Repo</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--github-com">
              <span class="news-digest-source-mark" aria-hidden="true">GH</span>
              <span class="news-digest-source-label">GitHub</span>
            </span>
            <strong data-pretext-target>volcengine/OpenViking</strong>
            <span data-pretext-target>Self-evolving Context Database for AI Agents. Unify Agent Memory, Knowledge RAG and Skills. Updated 3h ago. 43839 stars, avg 126.2/day, created 348d ago.</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>43.8k</strong>
            <em>stars</em>
            <span>avg 126.2/day · created 348d ago · updated 3h ago</span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--repo" href="https://github.com/mksglu/context-mode" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--github-com" aria-hidden="true">
            <strong>GH</strong>
            <em>Repo</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--github-com">
              <span class="news-digest-source-mark" aria-hidden="true">GH</span>
              <span class="news-digest-source-label">GitHub</span>
            </span>
            <strong data-pretext-target>mksglu/context-mode</strong>
            <span data-pretext-target>Free, local plugin that keeps tool output out of your coding agent&#x27;s context window. Sandbox and SQLite FTS5 search, 99% fewer bytes in context. Works with Claude Code, Codex, Pi, OMP, Open…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>42.5k</strong>
            <em>stars</em>
            <span>avg 142.2/day · created 299d ago · updated 5h ago</span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--repo" href="https://github.com/Leonxlnx/taste-skill" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--github-com" aria-hidden="true">
            <strong>GH</strong>
            <em>Repo</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--github-com">
              <span class="news-digest-source-mark" aria-hidden="true">GH</span>
              <span class="news-digest-source-label">GitHub</span>
            </span>
            <strong data-pretext-target>Leonxlnx/taste-skill</strong>
            <span data-pretext-target>Agent skills that give coding agents taste: art direction, reference images and a browser check instead of generic AI pages. Updated 1h ago. 130952 stars, avg 433.8/day, created 302d ago.</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>131.0k</strong>
            <em>stars</em>
            <span>avg 433.8/day · created 302d ago · updated 1h ago</span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--repo" href="https://github.com/alibaba/open-code-review" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--github-com" aria-hidden="true">
            <strong>GH</strong>
            <em>Repo</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--github-com">
              <span class="news-digest-source-mark" aria-hidden="true">GH</span>
              <span class="news-digest-source-label">GitHub</span>
            </span>
            <strong data-pretext-target>alibaba/open-code-review</strong>
            <span data-pretext-target>Secure, fast, efficient, battle-tested at Alibaba&#x27;s scale. Hybrid architecture code review tool: deterministic pipelines + LLM Agent, precise line-level comments, built-in multi-language ru…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>59.6k</strong>
            <em>stars</em>
            <span>avg 277.7/day · created 215d ago · updated 7h ago</span>
          </span>
        </a>
      </div>
      </section>
      <section class="news-digest-signal-column">
        <p class="section-kicker">Paper queue</p>
        <h3 data-pretext-target>Paper Picks</h3>
        <p data-pretext-target>Research worth bookmarking for a deeper read.</p>
      <div class="news-digest-compact-list">
        <a class="news-digest-compact-row news-digest-compact-row--paper" href="https://huggingface.co/papers/2612.26210" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--huggingface-co" aria-hidden="true">
            <strong>HF</strong>
            <em>Paper</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--huggingface-co">
              <span class="news-digest-source-mark" aria-hidden="true">HF</span>
              <span class="news-digest-source-label">HF Papers</span>
            </span>
            <strong data-pretext-target>SceneCompiler: Build Less, See Better for Token-Efficient Spatial Reasoning over Videos</strong>
            <span data-pretext-target>Answering spatial questions from monocular video requires inferring 3D relationships from a sequence of partial 2D views. The evidence for a question is scattered across time and viewpoints…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>19h ago</strong>
            <em>paper</em>
            <span></span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--paper" href="https://huggingface.co/papers/2612.28590" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--huggingface-co" aria-hidden="true">
            <strong>HF</strong>
            <em>Paper</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--huggingface-co">
              <span class="news-digest-source-mark" aria-hidden="true">HF</span>
              <span class="news-digest-source-label">HF Papers</span>
            </span>
            <strong data-pretext-target>RoboForcing: Streaming Action-Conditioned World Models across Embodiments</strong>
            <span data-pretext-target>Action-conditioned video world models offer a promising approach to simulating physical interactions for embodied AI. To support applications such as policy learning, evaluation, and planni…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>19h ago</strong>
            <em>paper</em>
            <span></span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--paper" href="https://huggingface.co/papers/2612.27404" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--huggingface-co" aria-hidden="true">
            <strong>HF</strong>
            <em>Paper</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--huggingface-co">
              <span class="news-digest-source-mark" aria-hidden="true">HF</span>
              <span class="news-digest-source-label">HF Papers</span>
            </span>
            <strong data-pretext-target>COOK-E: Beyond Solo Tasks, Towards Human-Robot Collaboration in Long-Horizon Kitchen Tasks</strong>
            <span data-pretext-target>Are current embodied policies ready to collaborate with real humans? While reliable human-robot collaboration (HRC) requires the joint evaluation of robot manipulation, planning, communicat…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>19h ago</strong>
            <em>paper</em>
            <span></span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--paper" href="https://huggingface.co/papers/2612.29408" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--huggingface-co" aria-hidden="true">
            <strong>HF</strong>
            <em>Paper</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--huggingface-co">
              <span class="news-digest-source-mark" aria-hidden="true">HF</span>
              <span class="news-digest-source-label">HF Papers</span>
            </span>
            <strong data-pretext-target>AutoCV-Bench: Can Frontier Models Autonomously Solve Computer Vision Problems?</strong>
            <span data-pretext-target>Frontier models show strong semantic understanding, yet direct visual inference remains unreliable on precision-demanding tasks and costly at scale. Instead of using them as predictors, we…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>19h ago</strong>
            <em>paper</em>
            <span></span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--paper" href="https://huggingface.co/papers/2612.29005" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--huggingface-co" aria-hidden="true">
            <strong>HF</strong>
            <em>Paper</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--huggingface-co">
              <span class="news-digest-source-mark" aria-hidden="true">HF</span>
              <span class="news-digest-source-label">HF Papers</span>
            </span>
            <strong data-pretext-target>Agentic Behavioral Perception with SubtleLens: Evolving Harnesses for Nonverbal Shifts in Dyadic Interaction</strong>
            <span data-pretext-target>In face-to-face conversation, unspoken meaning often surfaces through fleeting nonverbal shifts: brief visual or vocal departures from personal baselines in dyadic context. Prior paradigms…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>19h ago</strong>
            <em>paper</em>
            <span></span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--paper" href="https://huggingface.co/papers/2612.29327" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--huggingface-co" aria-hidden="true">
            <strong>HF</strong>
            <em>Paper</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--huggingface-co">
              <span class="news-digest-source-mark" aria-hidden="true">HF</span>
              <span class="news-digest-source-label">HF Papers</span>
            </span>
            <strong data-pretext-target>Expert-Reviewed Benchmark and Domain-Specialized LLM for Subsurface Well-Log Interpretation</strong>
            <span data-pretext-target>Well-log interpretation requires reasoning over long, multivariate, depth-indexed measurements. The oil and gas industry relies on it to identify hydrocarbon-bearing zones, estimate reserve…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>19h ago</strong>
            <em>paper</em>
            <span></span>
          </span>
        </a>
      </div>
      </section>
    </div>
    <div class="news-digest-interrupt-note">
      <p class="section-kicker">Editor note</p>
      <strong data-pretext-target>Agent infrastructure is shifting toward specialized local memory and context reduction plugins to preserve context windows.</strong>
      <span>30 curated items made this issue; the source mix below shows where today’s brief came from.</span>
    </div>
    <aside class="news-digest-source-ledger" aria-label="Source mix">
      <p class="section-kicker">Source mix</p>
      <div class="news-digest-source-ledger-list">
        <div class="news-digest-source-ledger-row">
          <span>GitHub</span>
          <span class="news-digest-source-ledger-track" aria-hidden="true">
            <span style="width: 100.0%"></span>
          </span>
          <strong>10</strong>
        </div>
        <div class="news-digest-source-ledger-row">
          <span>HF Papers</span>
          <span class="news-digest-source-ledger-track" aria-hidden="true">
            <span style="width: 80.0%"></span>
          </span>
          <strong>8</strong>
        </div>
        <div class="news-digest-source-ledger-row">
          <span>GeekNews</span>
          <span class="news-digest-source-ledger-track" aria-hidden="true">
            <span style="width: 50.0%"></span>
          </span>
          <strong>5</strong>
        </div>
        <div class="news-digest-source-ledger-row">
          <span>X</span>
          <span class="news-digest-source-ledger-track" aria-hidden="true">
            <span style="width: 40.0%"></span>
          </span>
          <strong>4</strong>
        </div>
        <div class="news-digest-source-ledger-row">
          <span>arXiv</span>
          <span class="news-digest-source-ledger-track" aria-hidden="true">
            <span style="width: 20.0%"></span>
          </span>
          <strong>2</strong>
        </div>
        <div class="news-digest-source-ledger-row">
          <span>LinkedIn</span>
          <span class="news-digest-source-ledger-track" aria-hidden="true">
            <span style="width: 18.0%"></span>
          </span>
          <strong>1</strong>
        </div>
      </div>
    </aside>
  </section>

  <section class="news-digest-section news-digest-beta-overview">
    <header class="news-digest-section-head">
      <p class="section-kicker">Today in AI</p>
      <h2>The day in one pass</h2>
    </header>
    <p class="news-digest-section-description" data-pretext-target>10 repo picks, 10 paper picks, and 10 community items made this issue.</p>
    <p class="news-digest-section-description" data-pretext-target>Open-source tooling for AI agents continues to expand into specialized niches, with projects like Firecrawl providing web connection infrastructure and Volcengine&#x27;s OpenViking offering a self-evolving context database for agent memory and knowledge RAG. Complementing these storage and retrieval layers are context management utilities such as mksglu/context-mode, which aims to keep tool output out of coding agent context windows using local sandboxing and search.</p>
    <details class="news-digest-prose-more"><summary>Read full editorial notes (+3)</summary>
      <p class="news-digest-section-description" data-pretext-target>Design and development workflows are also seeing integrated agent tooling. Projects like nexu-io/open-design provide collaborative local-first workspaces for AI-assisted design, while Leonxlnx/taste-skill introduces specialized agent skills aimed at improving the stylistic and visual output of coding assistants.</p>
      <p class="news-digest-section-description" data-pretext-target>On the research front, recent papers examine multi-modal and spatial challenges. SceneCompiler addresses token-efficient spatial reasoning over monocular videos by structuring 3D relationships across time and viewpoints, while other works such as COOK-E explore human-robot collaboration in long-horizon tasks.</p>
      <p class="news-digest-section-description" data-pretext-target>Community discussions have highlighted various tooling updates and structural questions, including language-level formal verification tools and open-source alternatives like Dive Makeup, reflecting an ongoing industry focus on performance, safety, and verifiable correctness.</p>
    </details>
  </section>

  <section id="digest-social" class="news-digest-section">
    <header class="news-digest-section-head">
      <p class="section-kicker">Wire</p>
      <h2 data-pretext-target>Community Chatter</h2>
    </header>
    <p class="news-digest-section-description" data-pretext-target>Directional signals from discussion-heavy sources.</p>
    <div class="news-digest-grid">
      <a class="news-digest-card news-digest-card--social" href="https://news.hada.io/topic?id=39251&amp;utm_source=geeknews&amp;utm_medium=rss&amp;utm_campaign=news" target="_blank" rel="noreferrer">
        <div class="news-digest-card-copy">
          <div class="news-digest-card-topline">
            <span class="news-digest-source-chip news-digest-source-chip--geeknews">
              <span class="news-digest-source-mark" aria-hidden="true">GN</span>
              <span class="news-digest-source-label">GeekNews</span>
            </span>
            <span class="news-digest-card-badge news-digest-card-badge--social">Social</span>
          </div>
          <div class="news-digest-card-eyebrow">
            <span class="news-digest-card-meta">1h ago</span>
          </div>
          <h3 data-pretext-target>Anthropic&#x27;s Rattle - Rust-style programming language that formally verifies even executable fil…</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on GeekNews 1h ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.hada.io/topic?id=39246&amp;utm_source=geeknews&amp;utm_medium=rss&amp;utm_campaign=news" target="_blank" rel="noreferrer">
        <div class="news-digest-card-copy">
          <div class="news-digest-card-topline">
            <span class="news-digest-source-chip news-digest-source-chip--geeknews">
              <span class="news-digest-source-mark" aria-hidden="true">GN</span>
              <span class="news-digest-source-label">GeekNews</span>
            </span>
            <span class="news-digest-card-badge news-digest-card-badge--social">Social</span>
          </div>
          <div class="news-digest-card-eyebrow">
            <span class="news-digest-card-meta">1h ago</span>
          </div>
          <h3 data-pretext-target>Dive Makeup - OpenAI Skydive open source alternative made in Go, about 30MB of memory.</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on GeekNews 1h ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.hada.io/topic?id=39242&amp;utm_source=geeknews&amp;utm_medium=rss&amp;utm_campaign=news" target="_blank" rel="noreferrer">
        <div class="news-digest-card-copy">
          <div class="news-digest-card-topline">
            <span class="news-digest-source-chip news-digest-source-chip--geeknews">
              <span class="news-digest-source-mark" aria-hidden="true">GN</span>
              <span class="news-digest-source-label">GeekNews</span>
            </span>
            <span class="news-digest-card-badge news-digest-card-badge--social">Social</span>
          </div>
          <div class="news-digest-card-eyebrow">
            <span class="news-digest-card-meta">1h ago</span>
          </div>
          <h3 data-pretext-target>Chat won&#x27;t go away</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on GeekNews 1h ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.hada.io/topic?id=39241&amp;utm_source=geeknews&amp;utm_medium=rss&amp;utm_campaign=news" target="_blank" rel="noreferrer">
        <div class="news-digest-card-copy">
          <div class="news-digest-card-topline">
            <span class="news-digest-source-chip news-digest-source-chip--geeknews">
              <span class="news-digest-source-mark" aria-hidden="true">GN</span>
              <span class="news-digest-source-label">GeekNews</span>
            </span>
            <span class="news-digest-card-badge news-digest-card-badge--social">Social</span>
          </div>
          <div class="news-digest-card-eyebrow">
            <span class="news-digest-card-meta">1h ago</span>
          </div>
          <h3 data-pretext-target>How GitHub Next is shaping the future when AI changes faster than product development</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on GeekNews 1h ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.hada.io/topic?id=39248&amp;utm_source=geeknews&amp;utm_medium=rss&amp;utm_campaign=news" target="_blank" rel="noreferrer">
        <div class="news-digest-card-copy">
          <div class="news-digest-card-topline">
            <span class="news-digest-source-chip news-digest-source-chip--geeknews">
              <span class="news-digest-source-mark" aria-hidden="true">GN</span>
              <span class="news-digest-source-label">GeekNews</span>
            </span>
            <span class="news-digest-card-badge news-digest-card-badge--social">Social</span>
          </div>
          <div class="news-digest-card-eyebrow">
            <span class="news-digest-card-meta">1h ago</span>
          </div>
          <h3 data-pretext-target>TikTok faces largest-ever fine of $2 billion in Europe for &#x27;designed to cause addiction&#x27;</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on GeekNews 1h ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.google.com/rss/articles/CBMiZkFVX3lxTFBPVEdvdDVBZjdxVTRUVndFeXhaVTJ4TnJheDFzdnFqU1NWWko3VGxHUDZPVkNTSmoyS1dYeEk1aTROcHRnMFUwSjYxTlFLSl9QM2VxSS1SZnpIcmRUQXVrQXVtdnlIUQ?oc=5" target="_blank" rel="noreferrer">
        <div class="news-digest-card-copy">
          <div class="news-digest-card-topline">
            <span class="news-digest-source-chip news-digest-source-chip--x-com">
              <span class="news-digest-source-mark" aria-hidden="true">X</span>
              <span class="news-digest-source-label">X</span>
            </span>
            <span class="news-digest-card-badge news-digest-card-badge--social">Social</span>
          </div>
          <div class="news-digest-card-eyebrow">
            <span class="news-digest-card-meta">3d ago</span>
          </div>
          <h3 data-pretext-target>We’re dropping Gemini Helium. Built for speed and efficiency, it brings best-in-class intellige…</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on X 3d ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.google.com/rss/articles/CBMiYEFVX3lxTFBPVFU4NWE1blpaRzhITFdoc2xHN3V0ZlllS3ROckwzc2NsQXpqd3FGWkR1aHhBdVhuZnpRZDh5c0NzdjAyQXhKaGxlMHJxTmJQWmdaQzI2RTZmQ0NwbHNlRQ?oc=5" target="_blank" rel="noreferrer">
        <div class="news-digest-card-copy">
          <div class="news-digest-card-topline">
            <span class="news-digest-source-chip news-digest-source-chip--x-com">
              <span class="news-digest-source-mark" aria-hidden="true">X</span>
              <span class="news-digest-source-label">X</span>
            </span>
            <span class="news-digest-card-badge news-digest-card-badge--social">Social</span>
          </div>
          <div class="news-digest-card-eyebrow">
            <span class="news-digest-card-meta">3d ago</span>
          </div>
          <h3 data-pretext-target>The @ExaAILabs plugin brings agentic web search to ChatGPT and Codex.</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on X 3d ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.google.com/rss/articles/CBMiZkFVX3lxTE1qSksxSk5NekNjUVFBTU5OLWtKQWttb3pMQVVveWhHRl9xeU5uWkdsNmJqLWM1Z25kSjFOQWhNY0ctanpfNjdDV0NYbXl1Q0FSc0JESFRmRjZndHAwSEtOdEttbC02dw?oc=5" target="_blank" rel="noreferrer">
        <div class="news-digest-card-copy">
          <div class="news-digest-card-topline">
            <span class="news-digest-source-chip news-digest-source-chip--x-com">
              <span class="news-digest-source-mark" aria-hidden="true">X</span>
              <span class="news-digest-source-label">X</span>
            </span>
            <span class="news-digest-card-badge news-digest-card-badge--social">Social</span>
          </div>
          <div class="news-digest-card-eyebrow">
            <span class="news-digest-card-meta">3d ago</span>
          </div>
          <h3 data-pretext-target>Hy Image3.5 for professional agentic creative workflows: input one space-cat illustration.</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on X 3d ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.google.com/rss/articles/CBMiWkFVX3lxTE8wdE5BSHRDT0VCMm8yX09zaXFZaVJXMUcwYXNrSUx0NGlsSzA5VElFSE1lYkt6TDl4LWdDdmxud3RJU0FFOEpCb3FNTE5IUE1sbjhhT3BINzdXUQ?oc=5" target="_blank" rel="noreferrer">
        <div class="news-digest-card-copy">
          <div class="news-digest-card-topline">
            <span class="news-digest-source-chip news-digest-source-chip--x-com">
              <span class="news-digest-source-mark" aria-hidden="true">X</span>
              <span class="news-digest-source-label">X</span>
            </span>
            <span class="news-digest-card-badge news-digest-card-badge--social">Social</span>
          </div>
          <div class="news-digest-card-eyebrow">
            <span class="news-digest-card-meta">3d ago</span>
          </div>
          <h3 data-pretext-target>The Tool Use Index is a weighted combination of agents’ scores on six new signals.</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on X 3d ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.google.com/rss/articles/CBMiuAFBVV95cUxQR1JNbmI5RGdTM1RNX1Npbjh0NjhORGNZRzBUN2ZSQWV2V0hNMWxFRlNFWjgwRlNzdnkzSFo0LTdvT0FENk1wU1ZYRVlsTVVnZW8ya2JCblNaNURza0RTdVQwNXJ0RW1TUHYzbjBSRDlfNE9qNlNmX0RoZG5iQTdiSUhaTVhxSUxIU0s0R1MtTy1yb1VzZ2poT21Wa1hsQjJnNDJFWHFneE5oSVA0Y2lrbkZFUGJFZXRT?oc=5" target="_blank" rel="noreferrer">
        <div class="news-digest-card-copy">
          <div class="news-digest-card-topline">
            <span class="news-digest-source-chip news-digest-source-chip--linkedin-com">
              <span class="news-digest-source-mark" aria-hidden="true">in</span>
              <span class="news-digest-source-label">LinkedIn</span>
            </span>
            <span class="news-digest-card-badge news-digest-card-badge--social">Social</span>
          </div>
          <div class="news-digest-card-eyebrow">
            <span class="news-digest-card-meta">3d ago</span>
          </div>
          <h3 data-pretext-target>Simple RAG isn&#x27;t enough when the topic is sensitive.</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on LinkedIn 3d ago.</p>
        </div>
      </a>
    </div>
  </section>

  <section id="digest-archive" class="news-digest-archive">
    <header class="news-digest-section-head">
      <p class="section-kicker">Archive</p>
      <h2 data-pretext-target>Recent issues</h2>
    </header>
    <div class="news-digest-archive-list">
      <a class="news-digest-archive-item" href="/posts/2026-12-18-ai-news-digest/">
        <span class="news-digest-archive-date">2026-12-18</span>
        <strong>AI News Brief — 2026-12-18</strong>
        <span>Developers focus on tool-output compression, multi-provider proxies, and agentic search systems.</span>
      </a>
      <a class="news-digest-archive-item" href="/posts/2026-12-17-ai-news-digest/">
        <span class="news-digest-archive-date">2026-12-17</span>
        <strong>AI News Brief — 2026-12-17</strong>
        <span>Open-source agent infrastructure, novel mesh rendering techniques, and hardware matching tools shape current development cycles.</span>
      </a>
      <a class="news-digest-archive-item" href="/posts/2026-12-16-ai-news-digest/">
        <span class="news-digest-archive-date">2026-12-16</span>
        <strong>AI News Brief — 2026-12-16</strong>
        <span>Recent releases span open-source agent applications, advanced visual encoders, and community debates on open-weight policy.</span>
      </a>
      <a class="news-digest-archive-item" href="/posts/2026-12-15-ai-news-digest/">
        <span class="news-digest-archive-date">2026-12-15</span>
        <strong>AI News Brief — 2026-12-15</strong>
        <span>Recent releases emphasize production throughput, hardware-targeted engines, and structured reasoning methods.</span>
      </a>
      <a class="news-digest-archive-item" href="/posts/2026-12-14-ai-news-digest/">
        <span class="news-digest-archive-date">2026-12-14</span>
        <strong>AI News Brief — 2026-12-14</strong>
        <span>A roundup of recent AI infrastructure tools, agent harnesses, and robotics research from development repositories and papers.</span>
      </a>
      <a class="news-digest-archive-item" href="/posts/2026-12-13-ai-news-digest/">
        <span class="news-digest-archive-date">2026-12-13</span>
        <strong>AI News Brief — 2026-12-13</strong>
        <span>A daily look at new open-source tooling, video model research, and community discussions.</span>
      </a>
      <a class="news-digest-archive-item" href="/posts/2026-12-12-ai-news-digest/">
        <span class="news-digest-archive-date">2026-12-12</span>
        <strong>AI News Brief — 2026-12-12</strong>
        <span>Recent developments emphasize token optimization, real-time control architectures, and rigorous cryptographic model oversight.</span>
      </a>
      <a class="news-digest-archive-item" href="/posts/2026-12-11-ai-news-digest/">
        <span class="news-digest-archive-date">2026-12-11</span>
        <strong>AI News Brief — 2026-12-11</strong>
        <span>An overview of new agent education resources, code review toolkits, and regulatory developments impacting open-weight models.</span>
      </a>
    </div>
    <a class="post-cta-link news-digest-archive-link" href="/posts/news-digest-archive/">Browse the monthly archive</a>
  </section>

  <p class="news-digest-footnote">Generated from the curated feed for Dec 19, 2026 as one daily issue.</p>
</div>
