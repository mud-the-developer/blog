---
title: "AI Engineering, Video Distillation, and Formal Verification Highlights"
description: "A daily look at new open-source tooling, video model research, and community discussions."
date: 2026-12-13
tags: [news, news-brief, ai, radar]
publish: true
content-classes: [news-digest-note]
---
<div class="news-digest-shell">
  <section class="news-digest-hero">
    <div class="news-digest-hero-copy">
      <p class="section-kicker">Daily Signal Brief</p>
      <h1 data-pretext-target>AI Engineering, Video Distillation, and Formal Verification Highlights</h1>
      <p class="news-digest-lead" data-pretext-target>A daily look at new open-source tooling, video model research, and community discussions.</p>
      <div class="news-digest-actions" role="group" aria-label="News actions">
        <a class="post-cta-link" href="/news/data/snapshots/394beb64acb1583f203b3ee14d4750949703432d682dca20e1cc2aab3a197e9d.json" target="_blank" rel="noreferrer">Source snapshot · captured <time datetime="2026-12-13T14:48:34.006906+09:00">Dec 13, 2026 · 2:48 PM KST</time></a>
        <a class="post-cta-link" href="#digest-archive">Digest archive</a>
        <a class="post-cta-link" href="/posts/news-digest-archive/">Monthly archive</a>
      </div>
    </div>
    <div class="news-digest-meta-grid">
      <div class="news-digest-meta-card">
        <span class="news-digest-meta-label">Issue date</span>
        <strong><time datetime="2026-12-13">Dec 13, 2026</time></strong>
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
          <strong>159 topic memberships · 103 not seen in prior issues</strong>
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
            <rect x="154" y="40" width="191.7" height="18" rx="4" fill="var(--accent)" fill-opacity="0.2" stroke="var(--accent)" stroke-width="1" stroke-dasharray="3 2" />
            <rect x="154" y="40" width="135.0" height="18" rx="4" fill="var(--accent)" />
            <text x="380" y="53" font-family="var(--font-mono)" font-size="12.5" font-weight="700" fill="var(--ink)">71</text>
            <text x="412" y="53" font-family="var(--font-mono)" font-size="10.5" fill="var(--muted)">6 feeds · 1.6×</text>
          </g>
          <g>
            <text x="144" y="91" text-anchor="end" font-family="var(--font-display)" font-size="12.5" font-weight="600" fill="var(--ink)">AI Coding &amp; Dev</text>
            <rect x="154" y="78" width="216" height="18" rx="4" fill="var(--paper-2)" stroke="var(--line)" stroke-width="1" />
            <rect x="154" y="78" width="116.1" height="18" rx="4" fill="var(--accent-2)" fill-opacity="0.2" stroke="var(--accent-2)" stroke-width="1" stroke-dasharray="3 2" />
            <rect x="154" y="78" width="78.3" height="18" rx="4" fill="var(--accent-2)" />
            <text x="380" y="91" font-family="var(--font-mono)" font-size="12.5" font-weight="700" fill="var(--ink)">43</text>
            <text x="412" y="91" font-family="var(--font-mono)" font-size="10.5" fill="var(--muted)">5 feeds · 1.2×</text>
          </g>
          <g>
            <text x="144" y="129" text-anchor="end" font-family="var(--font-display)" font-size="12.5" font-weight="600" fill="var(--ink)">Frontier Models</text>
            <rect x="154" y="116" width="216" height="18" rx="4" fill="var(--paper-2)" stroke="var(--line)" stroke-width="1" />
            <rect x="154" y="116" width="105.3" height="18" rx="4" fill="var(--accent)" fill-opacity="0.2" stroke="var(--accent)" stroke-width="1" stroke-dasharray="3 2" />
            <rect x="154" y="116" width="59.4" height="18" rx="4" fill="var(--accent)" />
            <text x="380" y="129" font-family="var(--font-mono)" font-size="12.5" font-weight="700" fill="var(--ink)">39</text>
            <text x="412" y="129" font-family="var(--font-mono)" font-size="10.5" fill="var(--muted)">4 feeds · 1.0×</text>
          </g>
          <g>
            <text x="144" y="167" text-anchor="end" font-family="var(--font-display)" font-size="12.5" font-weight="600" fill="var(--ink)">AI-RAN &amp; Wireless</text>
            <rect x="154" y="154" width="216" height="18" rx="4" fill="var(--paper-2)" stroke="var(--line)" stroke-width="1" />
            <rect x="154" y="154" width="16.2" height="18" rx="4" fill="var(--accent-2)" fill-opacity="0.2" stroke="var(--accent-2)" stroke-width="1" stroke-dasharray="3 2" />
            <rect x="154" y="154" width="5.4" height="18" rx="4" fill="var(--accent-2)" />
            <text x="380" y="167" font-family="var(--font-mono)" font-size="12.5" font-weight="700" fill="var(--ink)">6</text>
            <text x="412" y="167" font-family="var(--font-mono)" font-size="10.5" fill="var(--muted)">5 feeds · 0.7×</text>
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
          <strong>30 curated · 5 feeds</strong>
        </div>
        <svg class="news-visual-svg" viewBox="0 0 380 220" role="img" aria-label="Curated source mix donut chart and daily news pipeline">
          <circle cx="68" cy="74" r="44" fill="none" stroke="var(--line)" stroke-width="15" />
          <circle cx="68" cy="74" r="44" fill="none" stroke="var(--accent)" stroke-opacity="1" stroke-width="15" stroke-dasharray="90.2 276.5" stroke-dashoffset="-0.0" transform="rotate(-90 68 74)" />
          <circle cx="68" cy="74" r="44" fill="none" stroke="var(--accent-2)" stroke-opacity="1" stroke-width="15" stroke-dasharray="53.3 276.5" stroke-dashoffset="-92.2" transform="rotate(-90 68 74)" />
          <circle cx="68" cy="74" r="44" fill="none" stroke="var(--accent)" stroke-opacity="0.58" stroke-width="15" stroke-dasharray="53.3 276.5" stroke-dashoffset="-147.4" transform="rotate(-90 68 74)" />
          <circle cx="68" cy="74" r="44" fill="none" stroke="var(--accent-2)" stroke-opacity="0.58" stroke-width="15" stroke-dasharray="34.9 276.5" stroke-dashoffset="-202.7" transform="rotate(-90 68 74)" />
          <circle cx="68" cy="74" r="44" fill="none" stroke="var(--ink)" stroke-opacity="0.48" stroke-width="15" stroke-dasharray="34.9 276.5" stroke-dashoffset="-239.6" transform="rotate(-90 68 74)" />
          <text x="68" y="72" text-anchor="middle" font-family="var(--font-mono)" font-size="22" font-weight="700" fill="var(--ink)">30</text>
          <text x="68" y="88" text-anchor="middle" font-family="var(--font-mono)" font-size="9.5" font-weight="600" letter-spacing="0.08em" fill="var(--muted)">SIGNALS</text>
          <g>
            <circle cx="144" cy="23" r="4" fill="var(--accent)" fill-opacity="1" />
            <text x="158" y="26" font-family="var(--font-display)" font-size="11.5" font-weight="550" fill="var(--ink)">GitHub</text>
            <text x="370" y="26" text-anchor="end" font-family="var(--font-mono)" font-size="11" fill="var(--muted)"><tspan fill="var(--ink)" font-weight="700">10</tspan> · 33%</text>
          </g>
          <g>
            <rect x="140" y="39" width="8" height="8" rx="1.5" fill="var(--accent-2)" fill-opacity="1" />
            <text x="158" y="46" font-family="var(--font-display)" font-size="11.5" font-weight="550" fill="var(--ink)">GeekNews</text>
            <text x="370" y="46" text-anchor="end" font-family="var(--font-mono)" font-size="11" fill="var(--muted)"><tspan fill="var(--ink)" font-weight="700">6</tspan> · 20%</text>
          </g>
          <g>
            <rect x="140.5" y="59.5" width="7" height="7" transform="rotate(45 144 63)" fill="var(--accent)" fill-opacity="0.58" />
            <text x="158" y="66" font-family="var(--font-display)" font-size="11.5" font-weight="550" fill="var(--ink)">HF Papers</text>
            <text x="370" y="66" text-anchor="end" font-family="var(--font-mono)" font-size="11" fill="var(--muted)"><tspan fill="var(--ink)" font-weight="700">6</tspan> · 20%</text>
          </g>
          <g>
            <polygon points="144,79 148,87 140,87" fill="var(--accent-2)" fill-opacity="0.58" />
            <text x="158" y="86" font-family="var(--font-display)" font-size="11.5" font-weight="550" fill="var(--ink)">X</text>
            <text x="370" y="86" text-anchor="end" font-family="var(--font-mono)" font-size="11" fill="var(--muted)"><tspan fill="var(--ink)" font-weight="700">4</tspan> · 13%</text>
          </g>
          <g>
            <circle cx="144" cy="103" r="3.5" fill="none" stroke="var(--ink)" stroke-opacity="0.48" stroke-width="2" />
            <text x="158" y="106" font-family="var(--font-display)" font-size="11.5" font-weight="550" fill="var(--ink)">arXiv</text>
            <text x="370" y="106" text-anchor="end" font-family="var(--font-mono)" font-size="11" fill="var(--muted)"><tspan fill="var(--ink)" font-weight="700">4</tspan> · 13%</text>
          </g>
          <line x1="8" y1="146" x2="372" y2="146" stroke="var(--line)" stroke-width="1" />
          <g>
            <rect x="8" y="160" width="104" height="46" rx="9" fill="var(--paper-2)" stroke="var(--line)" stroke-width="1" />
            <text x="60" y="179" text-anchor="middle" font-family="var(--font-mono)" font-size="10" font-weight="700" fill="var(--ink)">5 FEEDS</text>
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
            <text x="320" y="195" text-anchor="middle" font-family="var(--font-mono)" font-size="9.5" fill="var(--muted)">2026-12-13</text>
          </g>
        </svg>
      </article>
    </div>
    <div class="news-digest-lead-strip" aria-label="Editorial picks and context">
      <article class="news-digest-lead-story">
        <p class="section-kicker">Trend radar</p>
        <h3 data-pretext-target>Cross-source clusters today</h3>
        <ul class="news-trend-inline-list">
          <li class="news-trend-inline-item"><a href="https://github.com/addyosmani/agent-skills" target="_blank" rel="noreferrer"><strong>Agentic Systems</strong><span>6 feeds · 1.6× share ratio · Cloudflare Blog AI + GitHub + HF Papers + LinkedIn + X + arXiv</span></a></li>
          <li class="news-trend-inline-item"><a href="https://github.com/addyosmani/agent-skills" target="_blank" rel="noreferrer"><strong>AI Coding &amp; Dev</strong><span>5 feeds · GitHub + HF Papers + LinkedIn + X + arXiv</span></a></li>
          <li class="news-trend-inline-item"><a href="https://github.com/unslothai/unsloth" target="_blank" rel="noreferrer"><strong>Frontier Models</strong><span>4 feeds · GitHub + HF Papers + X + arXiv</span></a></li>
          <li class="news-trend-inline-item"><a href="https://github.com/DietrichGebert/ponytail" target="_blank" rel="noreferrer"><strong>AI-RAN &amp; Wireless</strong><span>5 feeds · GeekNews + GitHub + HF Papers + LinkedIn + X</span></a></li>
        </ul>
      </article>
      <div class="news-digest-lead-cards">
        <a class="news-digest-lead-card news-digest-lead-card--repo" href="https://github.com/rohitg00/ai-engineering-from-scratch" target="_blank" rel="noreferrer">
          <span class="news-digest-lead-index">GH</span>
          <strong data-pretext-target>rohitg00/ai-engineering-from-scratch</strong>
          <em>GitHub · 83.1k stars</em>
        </a>
        <a class="news-digest-lead-card news-digest-lead-card--paper" href="https://huggingface.co/papers/2611.38678" target="_blank" rel="noreferrer">
          <span class="news-digest-lead-index">HF</span>
          <strong data-pretext-target>Causal Self Forcing: Causal Teachers Beat Bidirectional Teachers in Interactive Video Model Distillation</strong>
          <em>HF Papers · 2d ago paper</em>
        </a>
        <a class="news-digest-lead-card news-digest-lead-card--social" href="https://news.hada.io/topic?id=38884&amp;utm_source=geeknews&amp;utm_medium=rss&amp;utm_campaign=news" target="_blank" rel="noreferrer">
          <span class="news-digest-lead-index">GN</span>
          <strong data-pretext-target>Proof of OpenAI&#x27;s extended Riemann hypothesis, passes Lean verification</strong>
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
        <a class="news-digest-compact-row news-digest-compact-row--repo" href="https://github.com/rohitg00/ai-engineering-from-scratch" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--github-com" aria-hidden="true">
            <strong>GH</strong>
            <em>Repo</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--github-com">
              <span class="news-digest-source-mark" aria-hidden="true">GH</span>
              <span class="news-digest-source-label">GitHub</span>
            </span>
            <strong data-pretext-target>rohitg00/ai-engineering-from-scratch</strong>
            <span data-pretext-target>Learn AI Engineering! Learn it. Build it. Ship it for others. Updated 3h ago. 83117 stars, avg 308.5/day, created 270d ago.</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>83.1k</strong>
            <em>stars</em>
            <span>avg 308.5/day · created 270d ago · updated 3h ago</span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--repo" href="https://github.com/addyosmani/agent-skills" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--github-com" aria-hidden="true">
            <strong>GH</strong>
            <em>Repo</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--github-com">
              <span class="news-digest-source-mark" aria-hidden="true">GH</span>
              <span class="news-digest-source-label">GitHub</span>
            </span>
            <strong data-pretext-target>addyosmani/agent-skills</strong>
            <span data-pretext-target>Production-grade engineering skills for AI coding agents. Updated 148d ago. 79637 stars, +800/7d, created 300d ago.</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>79.6k</strong>
            <em>stars</em>
            <span>+800/7d · created 300d ago · updated 148d ago</span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--repo" href="https://github.com/bytedance/deer-flow" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--github-com" aria-hidden="true">
            <strong>GH</strong>
            <em>Repo</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--github-com">
              <span class="news-digest-source-mark" aria-hidden="true">GH</span>
              <span class="news-digest-source-label">GitHub</span>
            </span>
            <strong data-pretext-target>bytedance/deer-flow</strong>
            <span data-pretext-target>An open-source long-horizon SuperAgent harness that researches, codes, and creates. With the help of sandboxes, memories, tools, skill, subagents and message gateway, it handles different l…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>77.5k</strong>
            <em>stars</em>
            <span>+586/7d · created 585d ago · updated 146d ago</span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--repo" href="https://github.com/unslothai/unsloth" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--github-com" aria-hidden="true">
            <strong>GH</strong>
            <em>Repo</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--github-com">
              <span class="news-digest-source-mark" aria-hidden="true">GH</span>
              <span class="news-digest-source-label">GitHub</span>
            </span>
            <strong data-pretext-target>unslothai/unsloth</strong>
            <span data-pretext-target>Local UI to run and train LLMs and diffusion models. Supports GGUF, MLX, Qwen4, DeepSeek-V4.1, MiniMax-H3, Gemma 4, FLUX and more. Updated 147d ago. 68408 stars, +392/7d, created 1110d ago.</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>68.4k</strong>
            <em>stars</em>
            <span>+392/7d · created 1110d ago · updated 147d ago</span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--repo" href="https://github.com/mattpocock/skills" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--github-com" aria-hidden="true">
            <strong>GH</strong>
            <em>Repo</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--github-com">
              <span class="news-digest-source-mark" aria-hidden="true">GH</span>
              <span class="news-digest-source-label">GitHub</span>
            </span>
            <strong data-pretext-target>mattpocock/skills</strong>
            <span data-pretext-target>Skills for Real Engineers. Straight from my .agents directory. Updated 145d ago. 180105 stars, +800/7d, created 313d ago.</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>180.1k</strong>
            <em>stars</em>
            <span>+800/7d · created 313d ago · updated 145d ago</span>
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
            <span>+800/7d · created 229d ago · updated 145d ago</span>
          </span>
        </a>
      </div>
      </section>
      <section class="news-digest-signal-column">
        <p class="section-kicker">Paper queue</p>
        <h3 data-pretext-target>Paper Picks</h3>
        <p data-pretext-target>Research worth bookmarking for a deeper read.</p>
      <div class="news-digest-compact-list">
        <a class="news-digest-compact-row news-digest-compact-row--paper" href="https://huggingface.co/papers/2611.38678" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--huggingface-co" aria-hidden="true">
            <strong>HF</strong>
            <em>Paper</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--huggingface-co">
              <span class="news-digest-source-mark" aria-hidden="true">HF</span>
              <span class="news-digest-source-label">HF Papers</span>
            </span>
            <strong data-pretext-target>Causal Self Forcing: Causal Teachers Beat Bidirectional Teachers in Interactive Video Model Distillation</strong>
            <span data-pretext-target>Causal Self Forcing trains few-step autoregressive video world models by having a Diffusion-Forcing teacher score on-policy student rollouts under noised history, improving long video gener…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>2d ago</strong>
            <em>paper</em>
            <span></span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--paper" href="https://huggingface.co/papers/2612.14777" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--huggingface-co" aria-hidden="true">
            <strong>HF</strong>
            <em>Paper</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--huggingface-co">
              <span class="news-digest-source-mark" aria-hidden="true">HF</span>
              <span class="news-digest-source-label">HF Papers</span>
            </span>
            <strong data-pretext-target>Object Anchor:Scaling Instance-Centric Generative Video Rendering</strong>
            <span data-pretext-target>Generative rendering transforms coarse 3D renderings into photorealistic videos, combining the precise spatial and motion control of 3D graphics with the realism of video generation model.…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>2d ago</strong>
            <em>paper</em>
            <span></span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--paper" href="https://huggingface.co/papers/2612.17232" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--huggingface-co" aria-hidden="true">
            <strong>HF</strong>
            <em>Paper</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--huggingface-co">
              <span class="news-digest-source-mark" aria-hidden="true">HF</span>
              <span class="news-digest-source-label">HF Papers</span>
            </span>
            <strong data-pretext-target>EfficientStream: Towards Real-Time Streaming Video Understanding on Mobile Devices</strong>
            <span data-pretext-target>EfficientStream enables streaming video assistants to process live video efficiently by caching context, offloading evicted key-value pairs to disk, and using timing correction to answer on…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>2d ago</strong>
            <em>paper</em>
            <span></span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--paper" href="https://huggingface.co/papers/2612.17162" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--huggingface-co" aria-hidden="true">
            <strong>HF</strong>
            <em>Paper</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--huggingface-co">
              <span class="news-digest-source-mark" aria-hidden="true">HF</span>
              <span class="news-digest-source-label">HF Papers</span>
            </span>
            <strong data-pretext-target>DONK: Multiplayer World Models with Generative World State</strong>
            <span data-pretext-target>Multiplayer world models must synthesize consistent views of a shared environment while preserving the consequences of each player&#x27;s actions. Existing approaches either leave physical state…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>2d ago</strong>
            <em>paper</em>
            <span></span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--paper" href="https://huggingface.co/papers/2612.16321" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--huggingface-co" aria-hidden="true">
            <strong>HF</strong>
            <em>Paper</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--huggingface-co">
              <span class="news-digest-source-mark" aria-hidden="true">HF</span>
              <span class="news-digest-source-label">HF Papers</span>
            </span>
            <strong data-pretext-target>JoyAI-Retail-VL: E-Commerce Native Multimodal Foundation Models</strong>
            <span data-pretext-target>JoyAI-Retail-VL is a family of retail-focused multimodal language models in 27B dense, 35B-A3B mixture-of-experts, and 4B dense sizes that combines e-commerce domain data, progressive train…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>2d ago</strong>
            <em>paper</em>
            <span></span>
          </span>
        </a>
        <a class="news-digest-compact-row news-digest-compact-row--paper" href="https://huggingface.co/papers/2612.17172" target="_blank" rel="noreferrer">
          <span class="news-digest-row-visual news-digest-row-visual--huggingface-co" aria-hidden="true">
            <strong>HF</strong>
            <em>Paper</em>
          </span>
          <span class="news-digest-compact-copy">
            <span class="news-digest-source-chip news-digest-source-chip--huggingface-co">
              <span class="news-digest-source-mark" aria-hidden="true">HF</span>
              <span class="news-digest-source-label">HF Papers</span>
            </span>
            <strong data-pretext-target>PyRUA-Coder 1.0: Towards a Real-Time Open-World Robot-Use Agent</strong>
            <span data-pretext-target>Robot-use agents must reconcile two seemingly competing objectives: real-time execution and open-world generalization. We observe that the need for explicit reasoning is intrinsically tied…</span>
          </span>
          <span class="news-digest-row-metric">
            <strong>2d ago</strong>
            <em>paper</em>
            <span></span>
          </span>
        </a>
      </div>
      </section>
    </div>
    <div class="news-digest-interrupt-note">
      <p class="section-kicker">Editor note</p>
      <strong data-pretext-target>Open-source engineering repositories offer production-grade skills and hands-on guidance for AI coding agents.</strong>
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
          <span>GeekNews</span>
          <span class="news-digest-source-ledger-track" aria-hidden="true">
            <span style="width: 60.0%"></span>
          </span>
          <strong>6</strong>
        </div>
        <div class="news-digest-source-ledger-row">
          <span>HF Papers</span>
          <span class="news-digest-source-ledger-track" aria-hidden="true">
            <span style="width: 60.0%"></span>
          </span>
          <strong>6</strong>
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
            <span style="width: 40.0%"></span>
          </span>
          <strong>4</strong>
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
    <p class="news-digest-section-description" data-pretext-target>Open-source repositories continue to focus on agentic workflows and local execution. Projects like rohitg00/ai-engineering-from-scratch and addyosmani/agent-skills provide practical references for engineering AI coding agents. Meanwhile, tools like unslothai/unsloth offer local user interfaces to run and train large language models and diffusion models directly on consumer hardware.</p>
    <details class="news-digest-prose-more"><summary>Read full editorial notes (+3)</summary>
      <p class="news-digest-section-description" data-pretext-target>In research, video generation and streaming architectures stand out. Papers such as Causal Self Forcing introduce autoregressive video world model distillation techniques that improve long-form video generation by scoring on-policy student rollouts against diffusion-forcing teachers. Other contributions, like EfficientStream, address the computational demands of streaming video understanding on mobile devices through context caching and timing correction.</p>
      <p class="news-digest-section-description" data-pretext-target>Specialized foundation models also see active exploration. Initiatives like JoyAI-Retail-VL target e-commerce multimodal tasks across various model sizes, while arXiv papers like FM-Pochi-32B explore emergent mathematical reasoning using fully open weights.</p>
      <p class="news-digest-section-description" data-pretext-target>Community channels have turned attention toward formal verification and infrastructure updates. Notable discussions feature Lean verification milestones alongside routine operational releases like the Home Assistant emergency security update.</p>
    </details>
  </section>

  <section id="digest-social" class="news-digest-section">
    <header class="news-digest-section-head">
      <p class="section-kicker">Wire</p>
      <h2 data-pretext-target>Community Chatter</h2>
    </header>
    <p class="news-digest-section-description" data-pretext-target>Directional signals from discussion-heavy sources.</p>
    <div class="news-digest-grid">
      <a class="news-digest-card news-digest-card--social" href="https://news.hada.io/topic?id=38884&amp;utm_source=geeknews&amp;utm_medium=rss&amp;utm_campaign=news" target="_blank" rel="noreferrer">
        <div class="news-digest-card-copy">
          <div class="news-digest-card-topline">
            <span class="news-digest-source-chip news-digest-source-chip--geeknews">
              <span class="news-digest-source-mark" aria-hidden="true">GN</span>
              <span class="news-digest-source-label">GeekNews</span>
            </span>
            <span class="news-digest-card-badge news-digest-card-badge--social">Social</span>
          </div>
          <div class="news-digest-card-eyebrow">
            <span class="news-digest-card-meta">3h ago</span>
          </div>
          <h3 data-pretext-target>Proof of OpenAI&#x27;s extended Riemann hypothesis, passes Lean verification</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on GeekNews 3h ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.hada.io/topic?id=38891&amp;utm_source=geeknews&amp;utm_medium=rss&amp;utm_campaign=news" target="_blank" rel="noreferrer">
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
          <h3 data-pretext-target>cat petting simulator</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on GeekNews 1h ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.hada.io/topic?id=38890&amp;utm_source=geeknews&amp;utm_medium=rss&amp;utm_campaign=news" target="_blank" rel="noreferrer">
        <div class="news-digest-card-copy">
          <div class="news-digest-card-topline">
            <span class="news-digest-source-chip news-digest-source-chip--geeknews">
              <span class="news-digest-source-mark" aria-hidden="true">GN</span>
              <span class="news-digest-source-label">GeekNews</span>
            </span>
            <span class="news-digest-card-badge news-digest-card-badge--social">Social</span>
          </div>
          <div class="news-digest-card-eyebrow">
            <span class="news-digest-card-meta">2h ago</span>
          </div>
          <h3 data-pretext-target>QEMU is wasting your time</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on GeekNews 2h ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.hada.io/topic?id=38885&amp;utm_source=geeknews&amp;utm_medium=rss&amp;utm_campaign=news" target="_blank" rel="noreferrer">
        <div class="news-digest-card-copy">
          <div class="news-digest-card-topline">
            <span class="news-digest-source-chip news-digest-source-chip--geeknews">
              <span class="news-digest-source-mark" aria-hidden="true">GN</span>
              <span class="news-digest-source-label">GeekNews</span>
            </span>
            <span class="news-digest-card-badge news-digest-card-badge--social">Social</span>
          </div>
          <div class="news-digest-card-eyebrow">
            <span class="news-digest-card-meta">3h ago</span>
          </div>
          <h3 data-pretext-target>Acorn Computers co-founder Chris Curry dies at age 80</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on GeekNews 3h ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.hada.io/topic?id=38882&amp;utm_source=geeknews&amp;utm_medium=rss&amp;utm_campaign=news" target="_blank" rel="noreferrer">
        <div class="news-digest-card-copy">
          <div class="news-digest-card-topline">
            <span class="news-digest-source-chip news-digest-source-chip--geeknews">
              <span class="news-digest-source-mark" aria-hidden="true">GN</span>
              <span class="news-digest-source-label">GeekNews</span>
            </span>
            <span class="news-digest-card-badge news-digest-card-badge--social">Social</span>
          </div>
          <div class="news-digest-card-eyebrow">
            <span class="news-digest-card-meta">4h ago</span>
          </div>
          <h3 data-pretext-target>Home Assistant 2026.12.2 Emergency Security Update</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on GeekNews 4h ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.hada.io/topic?id=38869&amp;utm_source=geeknews&amp;utm_medium=rss&amp;utm_campaign=news" target="_blank" rel="noreferrer">
        <div class="news-digest-card-copy">
          <div class="news-digest-card-topline">
            <span class="news-digest-source-chip news-digest-source-chip--geeknews">
              <span class="news-digest-source-mark" aria-hidden="true">GN</span>
              <span class="news-digest-source-label">GeekNews</span>
            </span>
            <span class="news-digest-card-badge news-digest-card-badge--social">Social</span>
          </div>
          <div class="news-digest-card-eyebrow">
            <span class="news-digest-card-meta">8h ago</span>
          </div>
          <h3 data-pretext-target>Hundreds of papers report numbers generated by random numbers as data.</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on GeekNews 8h ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.google.com/rss/articles/CBMiWkFVX3lxTE1Ka2VJWm1QTHdLWkVjOUQ0RXFpVmE1U2QwM0lXVHZOdXJxVlZfZEJGaWV3T0pUOTJ3MTNfOHN3LWtrLVFxUlMwMk41T3kzVVUyaTI5YTBaZVZ1Zw?oc=5" target="_blank" rel="noreferrer">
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
          <h3 data-pretext-target>GPT-6.3 Astra (Max) debuts at #2 on the Agent Arena Index, making @OpenAI the #2 lab just behin…</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on X 3d ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.google.com/rss/articles/CBMiWkFVX3lxTE9ocE9GVWJXM00xV1J5bzlERnVmT3pPU2RjZnhxLWxUM0h2YUVYd1ZvYml4QUtNWHVwUDhfUks5QjlCbGh2Qk5zcTBKMndmdjNzekN1b1ZseWdDZw?oc=5" target="_blank" rel="noreferrer">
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
          <h3 data-pretext-target>The real-world results are in! GPT-6.3 Astra (Max) from @OpenAI debuts at #2 on the Agent Arena…</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on X 3d ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.google.com/rss/articles/CBMiYkFVX3lxTE02b3U0T2w2d3BRNUFQLUQyS3pNaVVGb3ctci1zcl9BNjZWREMwQkQwc2V3RlZncEFCeGNDZEhBSlRGcW8tZ0JTWExSRjh3RUVhOFhWVTc4M0ZpWFNPM01xVXd3?oc=5" target="_blank" rel="noreferrer">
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
          <h3 data-pretext-target>Persistent reasoning seems to be rolling out in the app.</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on X 3d ago.</p>
        </div>
      </a>
      <a class="news-digest-card news-digest-card--social" href="https://news.google.com/rss/articles/CBMiZ0FVX3lxTE0tcFRuYS16V1lxeXg5MDVtRmg5SVE1c092VTNxeldNelBseGxZTnZDNzl0OGpZdW1sRWlXNWR3M1FhaHVCWmtLTWJ3cko5WXBtRFdSOTVaUDJ0VnJFN0pPQ1QxeXJKQTQ?oc=5" target="_blank" rel="noreferrer">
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
          <h3 data-pretext-target>We’ve evaluated a pre-RL checkpoint of Reflection’s upcoming Beam 2.0 model and are seeing subs…</h3>
          <p class="news-digest-card-deck" data-pretext-target>Community signal picked up on X 3d ago.</p>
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
      <a class="news-digest-archive-item" href="/posts/2026-12-10-ai-news-digest/">
        <span class="news-digest-archive-date">2026-12-10</span>
        <strong>AI News Brief — 2026-12-10</strong>
        <span>A daily briefing covering open-source memory systems, agent workflow tools, and new inference research.</span>
      </a>
      <a class="news-digest-archive-item" href="/posts/2026-12-09-ai-news-digest/">
        <span class="news-digest-archive-date">2026-12-09</span>
        <strong>AI News Brief — 2026-12-09</strong>
        <span>Recent releases highlight a shift toward specialized agent infrastructure, advanced latent reasoning architectures, and verifiable hardware acceleration.</span>
      </a>
      <a class="news-digest-archive-item" href="/posts/2026-12-08-ai-news-digest/">
        <span class="news-digest-archive-date">2026-12-08</span>
        <strong>AI News Brief — 2026-12-08</strong>
        <span>Recent releases emphasize context management, retrieval databases, and security hardening across open-source repositories and research papers.</span>
      </a>
      <a class="news-digest-archive-item" href="/posts/2026-12-07-ai-news-digest/">
        <span class="news-digest-archive-date">2026-12-07</span>
        <strong>AI News Brief — 2026-12-07</strong>
        <span>A daily briefing examining open-source agent infrastructure, video reasoning memory, and community discussions.</span>
      </a>
      <a class="news-digest-archive-item" href="/posts/2026-12-06-ai-news-digest/">
        <span class="news-digest-archive-date">2026-12-06</span>
        <strong>AI News Brief — 2026-12-06</strong>
        <span>Recent developments highlight expanding browser agent infrastructure and joint industry alignment on cryptography.</span>
      </a>
      <a class="news-digest-archive-item" href="/posts/2026-12-05-ai-news-digest/">
        <span class="news-digest-archive-date">2026-12-05</span>
        <strong>AI News Brief — 2026-12-05</strong>
        <span>Recent releases trace a steady convergence between foundational architecture design and hands-on developer tooling.</span>
      </a>
    </div>
    <a class="post-cta-link news-digest-archive-link" href="/posts/news-digest-archive/">Browse the monthly archive</a>
  </section>

  <p class="news-digest-footnote">Generated from the curated feed for Dec 13, 2026 as one daily issue.</p>
</div>
