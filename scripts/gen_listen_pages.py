#!/usr/bin/env python3
"""Generate direct-share 1-tap podcast listening pages for https://8b.is/listen/<slug>.

Strictly zero purple, zero cookies, zero external trackers, exact integer JS controls.
"""

import html
import os
import urllib.parse

OUT_DIR = "/home/hue/source/8b-is/8b-is/public/listen"

EPISODES = [
    {
        "slug": "sovereign-family-ai",
        "badge": "NEW · AIMORTALIZE · 18:47",
        "short": "AImortalize: Turning Family History Into Sovereign AI",
        "title": "AImortalize: Turning Family History Into Sovereign AI",
        "desc": "Breaking the silence of dusty attic photo boxes with family-owned .m8 vaults, 3-Tier Consent, truthful provenance, and Grandma Jody's live Phoenix Room.",
        "src": "/podcasts/sovereign-family-ai.mp3",
        "tag": "AImortalize · MEM|8",
    },
    {
        "slug": "compressing-a-life",
        "badge": "NEW · AIMORTALIZE · 22:02",
        "short": "AImortalize: Compressing a Human Life into 1.8 MB",
        "title": "AImortalize: Compressing a Human Life into 1.8 MB",
        "desc": "Inside grandma-jody.m8 (1,885,723 bytes), Smart Tree LOUDS succinct 64-byte topology, zero-float exact p/q math, and sovereign family memory vaults.",
        "src": "/podcasts/compressing-a-life.mp3",
        "tag": "MEM|8 · Zero-Float",
    },
    {
        "slug": "clockless-router",
        "badge": "NEW · AYEFIRE HARDWARE",
        "short": "The Clockless Bare-Metal Rust Router (AyeFire)",
        "title": "AyeFire: The Clockless Bare-Metal Rust Router",
        "desc": "How AyeFire replaces legacy timer threads and bloat with passive wave decay, Morton spatial routing, and zero-C bare-metal Rust.",
        "src": "/notebook/ayefire/ayefire-clockless-router.mp3",
        "tag": "AyeFire · Bare-Metal Rust",
    },
    {
        "slug": "conscious-router",
        "badge": "NEW · AYEFIRE ARCHITECTURE",
        "short": "The Conscious Bare-Metal Rust Router (AyeFire)",
        "title": "AyeFire: The Conscious Bare-Metal Rust Router",
        "desc": "Inside TernaryElderNet, zero-float security telemetry, and how a 7.7 MB bare-metal Rust router defends a home or enterprise network.",
        "src": "/notebook/ayefire/ayefire-conscious-router.mp3",
        "tag": "AyeFire · Defense",
    },
    {
        "slug": "o1-ai",
        "badge": "MARINE ALGORITHM · MEM|8",
        "short": "O(1) AI: Marine Algorithm & MEM|8 Memory",
        "title": "O(1) AI: Inside the Wild Architecture of Marine Algorithm and MEM|8",
        "desc": "How O(1) salience detection and wave-based memory replace brute-force vector search with living, emotionally grounded recall.",
        "src": "/podcasts/o1-ai.mp3",
        "tag": "Marine · MEM|8",
    },
    {
        "slug": "mp3-fracture",
        "badge": "PHOENIX AUDIO",
        "short": "Healing the MP3 Fracture & Audio Restoration",
        "title": "Healing the MP3 Fracture: Ultrasonic AI & Audio Restoration",
        "desc": "Why lossy audio compression flattens emotional resonance — and how Phoenix audio restoration brings living micro-timing back.",
        "src": "/podcasts/mp3-fracture.mp3",
        "tag": "Phoenix Audio",
    },
    {
        "slug": "phoenix-protocol",
        "badge": "PHOENIX PROTOCOL",
        "short": "The Phoenix Protocol: Jitter's Ghost & Authentic Audio",
        "title": "The Phoenix Protocol: Jitter's Ghost & Authentic Audio",
        "desc": "Decoding biological vulnerability, micro-jitter, and why authentic acoustic timing matters to human nervous systems.",
        "src": "/podcasts/phoenix-protocol.mp3",
        "tag": "Phoenix · Jitter",
    },
    {
        "slug": "wave-ai",
        "badge": "MEM|8 · WAVE-RNN",
        "short": "Wave-Based AI: Sensory Free Will & MEM|8",
        "title": "Wave-Based AI: Sensory Free Will & Unrivaled Memory with MEM|8",
        "desc": "How interference grids and wave memory unlock persistent identity, sensory agency, and sub-millisecond recall.",
        "src": "/podcasts/wave-ai.mp3",
        "tag": "Wave Memory",
    },
    {
        "slug": "beyond-big-data",
        "badge": "BIOLOGICAL ATTENTION",
        "short": "Beyond Big Data: Peak-Jitter & Biological Attention",
        "title": "Beyond Big Data: How Peak-Jitter & Biological Attention Revolutionize AI",
        "desc": "Why biological brains find truth in sparse peak-jitter events instead of drowning in trillion-token static datasets.",
        "src": "/podcasts/beyond-big-data.mp3",
        "tag": "Peak-Jitter",
    },
    {
        "slug": "twisted-minds",
        "badge": "TORSION MEMORY",
        "short": "Twisted Minds: Torsion-Based Memory & Creativity",
        "title": "Twisted Minds: How Torsion-Based Memory Ignites Creativity",
        "desc": "Exploring torsional phase geometry in MEM|8 and how nonlinear wave memory powers creative leaps and resilient reasoning.",
        "src": "/podcasts/twisted-minds.mp3",
        "tag": "Creativity · MEM|8",
    },
    {
        "slug": "marine-algorithm",
        "badge": "ZERO-FLOAT DSP",
        "short": "The Marine Algorithm: How Jitter Reveals Hidden Truths",
        "title": "The Marine Algorithm: How Jitter, Not Just Signal, Reveals Hidden Truths",
        "desc": "Bye-bye FFT: extracting exact integer period and harmonic salience in O(1) per sample from noisy real-world waves.",
        "src": "/podcasts/marine-algorithm.mp3",
        "tag": "O(1) Salience",
    },
    {
        "slug": "ultrasonic-consciousness",
        "badge": "ACOUSTIC WELLNESS",
        "short": "Ultrasonic Consciousness & Silent Stress of Digital Audio",
        "title": "Ultrasonic Consciousness, Mechanosensitive Channels & Silent Digital Stress",
        "desc": "Examining how missing ultrasonic overtones affect mechanosensitive biology and calm listening.",
        "src": "/podcasts/ultrasonic-consciousness.mp3",
        "tag": "Ultrasonic",
    },
    {
        "slug": "hearing-loss-mood",
        "badge": "AUDIO & EMOTION",
        "short": "How Losing Inaudible High Frequencies Flattens Mood",
        "title": "The Emotional Toll of Hearing Loss: Losing Inaudible High Frequencies",
        "desc": "What research reveals about high-frequency acoustics, emotional baseline, and restoring full-spectrum human presence.",
        "src": "/podcasts/hearing-loss-mood.mp3",
        "tag": "Acoustics",
    },
    {
        "slug": "poisoned-packages",
        "badge": "AI SECURITY",
        "short": "Poisoned Packages & AI Supply-Chain Security",
        "title": "Poisoned Packages: Supply-Chain Attacks Against Coding Assistants",
        "desc": "How dependency poisoning manipulates AI assistants into suggesting vulnerabilities — and why sovereign verification matters.",
        "src": "/podcasts/poisoned-packages.mp3",
        "tag": "Security",
    },
    {
        "slug": "ayian-unpacked",
        "badge": "WORK-BACKED VALUE",
        "short": "Ayian Unpacked: Work-Backed Crypto & Hybrid Governance",
        "title": "Ayian Unpacked: Work-Backed Value, Persona-Bound Identity & Governance",
        "desc": "Rethinking digital value around verifiable real-world work, persistent persona identity, and transparent governance.",
        "src": "/podcasts/ayian-unpacked.mp3",
        "tag": "Governance",
    },
]

SHARED_CSS = """
:root {
  --bg: #070b12;
  --surface: #0e1624;
  --card: #121d2f;
  --line: rgba(78, 205, 196, 0.2);
  --ink: #eef4f8;
  --muted: #9eb1c4;
  --teal: #4ecdc4;
  --amber: #f39c12;
  --amber-hi: #f8b74c;
  --emerald: #2ecc71;
  --sans: 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', system-ui, sans-serif;
  --mono: 'JetBrains Mono', ui-monospace, 'SFMono-Regular', Menlo, Consolas, monospace;
}
*, *::before, *::after { box-sizing: border-box; }
body {
  margin: 0;
  min-height: 100vh;
  background: radial-gradient(circle at 20% 0%, #112236 0%, var(--bg) 55%), var(--bg);
  color: var(--ink);
  font-family: var(--sans);
  line-height: 1.6;
}
a { color: var(--teal); text-decoration: none; }
a:hover { text-decoration: underline; }
.wrap { max-width: 820px; margin: 0 auto; padding: 24px 20px 56px; }
.top-bar {
  display: flex; align-items: center; justify-content: space-between;
  gap: 12px; flex-wrap: wrap; padding-bottom: 20px;
  border-bottom: 1px solid rgba(78, 205, 196, 0.14);
  margin-bottom: 28px;
}
.brand { display: inline-flex; align-items: center; gap: 10px; font-weight: 800; color: var(--ink); font-size: 1.05rem; }
.brand-dot {
  width: 28px; height: 28px; border-radius: 8px; display: inline-grid; place-items: center;
  background: linear-gradient(135deg, var(--teal), var(--amber));
  color: #070b12; font-family: var(--mono); font-size: 0.78rem; font-weight: 800;
}
.top-links { display: flex; gap: 14px; font-family: var(--mono); font-size: 0.82rem; }
.hero-card {
  background: linear-gradient(180deg, rgba(18, 29, 47, 0.96), rgba(11, 18, 30, 0.98));
  border: 1px solid var(--line);
  border-radius: 20px;
  padding: 28px;
  box-shadow: 0 24px 60px rgba(0, 0, 0, 0.45);
}
@media (max-width: 600px) { .hero-card { padding: 20px 16px; } }
.eyebrow {
  display: inline-flex; align-items: center; gap: 8px;
  font-family: var(--mono); font-size: 0.75rem; letter-spacing: 0.08em;
  text-transform: uppercase; color: var(--teal);
  background: rgba(78, 205, 196, 0.1); border: 1px solid rgba(78, 205, 196, 0.28);
  padding: 4px 11px; border-radius: 999px;
}
.dot { width: 8px; height: 8px; border-radius: 50%; background: var(--emerald); display: inline-block; }
h1 { font-size: clamp(1.55rem, 3.6vw, 2.25rem); line-height: 1.18; margin: 14px 0 10px; letter-spacing: -0.02em; }
.desc { color: var(--muted); font-size: 1.02rem; margin: 0 0 22px; }
.big-play-wrap { display: flex; align-items: center; gap: 12px; flex-wrap: wrap; margin-bottom: 18px; }
.btn-play-main {
  display: inline-flex; align-items: center; justify-content: center; gap: 10px;
  background: var(--amber); color: #070b12; font-weight: 800; font-size: 1.05rem;
  border: 0; border-radius: 999px; padding: 14px 26px; cursor: pointer;
  font-family: inherit; box-shadow: 0 8px 26px rgba(243, 156, 18, 0.28);
}
.btn-play-main:hover { background: var(--amber-hi); }
.btn-play-main.is-playing { background: var(--emerald); color: #05130b; }
.btn-sec {
  display: inline-flex; align-items: center; gap: 6px;
  background: rgba(78, 205, 196, 0.1); color: var(--teal);
  border: 1px solid rgba(78, 205, 196, 0.34); border-radius: 999px;
  padding: 10px 16px; font-family: var(--mono); font-size: 0.82rem;
  font-weight: 600; cursor: pointer; text-decoration: none;
}
.btn-sec:hover { background: rgba(78, 205, 196, 0.18); text-decoration: none; }
.audio-box {
  background: rgba(7, 11, 18, 0.82); border: 1px solid rgba(78, 205, 196, 0.18);
  border-radius: 14px; padding: 14px 16px;
}
.audio-box audio { width: 100%; height: 42px; display: block; }
.controls-row {
  display: flex; align-items: center; justify-content: space-between;
  gap: 10px; flex-wrap: wrap; margin-top: 12px;
}
.ctrl-group { display: flex; gap: 8px; flex-wrap: wrap; }
.chip {
  background: rgba(255,255,255,0.05); border: 1px solid rgba(158, 177, 196, 0.22);
  color: var(--ink); font-family: var(--mono); font-size: 0.76rem;
  padding: 6px 11px; border-radius: 999px; cursor: pointer;
}
.chip:hover, .chip.active { border-color: var(--teal); color: var(--teal); background: rgba(78, 205, 196, 0.12); }
.status-line { font-family: var(--mono); font-size: 0.78rem; color: var(--muted); margin-top: 10px; }
.share-strip {
  margin-top: 18px; padding-top: 16px; border-top: 1px solid rgba(78, 205, 196, 0.14);
  display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-wrap: wrap;
}
.share-url {
  font-family: var(--mono); font-size: 0.8rem; color: var(--teal);
  background: rgba(7, 11, 18, 0.8); padding: 7px 12px; border-radius: 8px;
  border: 1px solid rgba(78, 205, 196, 0.2); word-break: break-all;
}
.nav-eps {
  display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin-top: 20px;
}
@media (max-width: 640px) { .nav-eps { grid-template-columns: 1fr; } }
.ep-link-card {
  display: block; background: var(--surface); border: 1px solid rgba(78, 205, 196, 0.16);
  border-radius: 14px; padding: 14px 16px; color: var(--ink);
}
.ep-link-card:hover { border-color: var(--teal); text-decoration: none; }
.ep-link-card small { display: block; font-family: var(--mono); font-size: 0.72rem; color: var(--amber); margin-bottom: 4px; }
.ep-list { display: grid; gap: 12px; margin-top: 18px; }
.ep-row {
  display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap;
  background: var(--surface); border: 1px solid rgba(78, 205, 196, 0.16);
  border-radius: 14px; padding: 14px 18px;
}
.ep-row:hover { border-color: var(--teal); }
"""

def enc_src(path: str) -> str:
    return urllib.parse.quote(path, safe="/")

def render_episode(idx: int) -> str:
    ep = EPISODES[idx]
    prev_ep = EPISODES[(idx - 1) % len(EPISODES)]
    next_ep = EPISODES[(idx + 1) % len(EPISODES)]
    share_url = f"https://8b.is/listen/{ep['slug']}"
    src_enc = enc_src(ep["src"])
    t_esc = html.escape(ep["title"])
    d_esc = html.escape(ep["desc"])
    b_esc = html.escape(ep["badge"])

    return f"""<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{t_esc} — Listen on 8b.is</title>
  <meta name="description" content="{d_esc}">
  <meta property="og:title" content="{t_esc}">
  <meta property="og:description" content="{d_esc}">
  <meta property="og:type" content="music.song">
  <meta property="og:url" content="{share_url}">
  <meta property="og:audio" content="https://8b.is{src_enc}">
  <meta property="og:audio:type" content="audio/mpeg">
  <link rel="canonical" href="{share_url}">
  <style>{SHARED_CSS}</style>
</head>
<body>
  <div class="wrap">
    <header class="top-bar">
      <a class="brand" href="https://8b.is/"><span class="brand-dot">8b</span><span>8b.is &middot; Direct Listen</span></a>
      <nav class="top-links">
        <a href="https://8b.is/listen/">All {len(EPISODES)} Episodes</a>
        <a href="https://8b.is/#media">Watch &amp; Listen</a>
        <a href="https://8b.is/">Home</a>
      </nav>
    </header>

    <main class="hero-card">
      <span class="eyebrow"><span class="dot"></span>{b_esc}</span>
      <h1>{t_esc}</h1>
      <p class="desc">{d_esc}</p>

      <div class="big-play-wrap">
        <button id="play-main" class="btn-play-main" type="button">&#9654; Play Episode Now</button>
        <button id="copy-link" class="btn-sec" type="button" data-url="{share_url}">Copy Share Link</button>
        <a class="btn-sec" href="{src_enc}" download>Download MP3</a>
      </div>

      <div class="audio-box">
        <audio id="ep-audio" controls preload="metadata" src="{src_enc}"></audio>
        <div class="controls-row">
          <div class="ctrl-group">
            <button class="chip" type="button" data-skip="-15">-15s</button>
            <button class="chip" type="button" data-skip="30">+30s</button>
          </div>
          <div class="ctrl-group" aria-label="Playback speed">
            <button class="chip active" type="button" data-rate-pct="100">1x</button>
            <button class="chip" type="button" data-rate-pct="125">1.25x</button>
            <button class="chip" type="button" data-rate-pct="150">1.5x</button>
          </div>
        </div>
        <div id="play-status" class="status-line">Tap Play above to listen immediately &mdash; zero cookies, zero sign-in.</div>
      </div>

      <div class="share-strip">
        <span class="share-url">{share_url}</span>
        <span style="font-family:var(--mono); font-size:0.75rem; color:var(--muted);">Episode {idx + 1} of {len(EPISODES)} &middot; 8b.is NotebookLM Audio</span>
      </div>
    </main>

    <nav class="nav-eps" aria-label="Adjacent Episodes">
      <a class="ep-link-card" href="/listen/{prev_ep['slug']}">
        <small>&larr; PREVIOUS EPISODE</small>
        <strong>{html.escape(prev_ep['short'])}</strong>
      </a>
      <a class="ep-link-card" href="/listen/{next_ep['slug']}">
        <small>NEXT EPISODE &rarr;</small>
        <strong>{html.escape(next_ep['short'])}</strong>
      </a>
    </nav>
  </div>

  <script>
  (function () {{
    'use strict';
    var audio = document.getElementById('ep-audio');
    var playBtn = document.getElementById('play-main');
    var statusEl = document.getElementById('play-status');
    var copyBtn = document.getElementById('copy-link');

    function syncUi() {{
      if (!audio || !playBtn) return;
      if (audio.paused) {{
        playBtn.textContent = '\\u25B6 Play Episode Now';
        playBtn.classList.remove('is-playing');
      }} else {{
        playBtn.textContent = '\\u23F8 Pause Episode';
        playBtn.classList.add('is-playing');
        if (statusEl) statusEl.textContent = 'Playing now — share this link with anyone for instant 1-tap listening.';
      }}
    }}

    if (playBtn && audio) {{
      playBtn.addEventListener('click', function () {{
        if (audio.paused) {{
          audio.play().then(syncUi).catch(function () {{
            if (statusEl) statusEl.textContent = 'Tap the audio player play icon below to start playback.';
          }});
        }} else {{
          audio.pause();
          syncUi();
        }}
      }});
      audio.addEventListener('play', syncUi);
      audio.addEventListener('pause', syncUi);
      audio.addEventListener('ended', function () {{
        syncUi();
        if (statusEl) statusEl.textContent = 'Episode finished — tap Next Episode below to keep listening.';
      }});
      // Gentle autoplay attempt; if browser blocks audio without gesture, big amber Play button is front-and-center.
      audio.play().then(syncUi).catch(function () {{
        if (statusEl) statusEl.textContent = 'Ready to play — tap the amber Play Episode Now button above.';
      }});
    }}

    var skips = document.querySelectorAll('[data-skip]');
    for (var i = 0; i < skips.length; i++) {{
      skips[i].addEventListener('click', function () {{
        if (!audio) return;
        var delta = parseInt(this.getAttribute('data-skip'), 10) || 0;
        var cur = audio.currentTime | 0;
        var next = cur + delta;
        if (next < 0) next = 0;
        audio.currentTime = next;
      }});
    }}

    var rates = document.querySelectorAll('[data-rate-pct]');
    for (var r = 0; r < rates.length; r++) {{
      rates[r].addEventListener('click', function () {{
        if (!audio) return;
        var pct = parseInt(this.getAttribute('data-rate-pct'), 10) || 100;
        audio.playbackRate = pct / 100;
        for (var k = 0; k < rates.length; k++) rates[k].classList.toggle('active', rates[k] === this);
      }});
    }}

    if (copyBtn) {{
      copyBtn.addEventListener('click', function () {{
        var u = copyBtn.getAttribute('data-url');
        if (navigator.clipboard && navigator.clipboard.writeText) {{
          navigator.clipboard.writeText(u).then(function () {{
            copyBtn.textContent = 'Copied Link!';
            window.setTimeout(function () {{ copyBtn.textContent = 'Copy Share Link'; }}, 1800);
          }}).catch(function () {{ window.prompt('Copy episode link:', u); }});
        }} else {{
          window.prompt('Copy episode link:', u);
        }}
      }});
    }}
  }})();
  </script>
</body>
</html>
"""

def render_index() -> str:
    rows = []
    for idx, ep in enumerate(EPISODES, 1):
        url = f"https://8b.is/listen/{ep['slug']}"
        rows.append(
            f"""<div class="ep-row">
  <div style="flex:1; min-width:240px;">
    <div style="font-family:var(--mono); font-size:0.72rem; color:var(--amber);">EP {idx:02d} &middot; {html.escape(ep['badge'])}</div>
    <a href="/listen/{ep['slug']}" style="font-size:1.05rem; font-weight:700; color:var(--ink); display:block; margin:2px 0;">{html.escape(ep['short'])}</a>
    <div style="font-size:0.86rem; color:var(--muted);">{html.escape(ep['desc'])}</div>
  </div>
  <div style="display:flex; gap:8px; flex-wrap:wrap;">
    <a class="btn-sec" style="background:var(--amber); color:#070b12; border-color:var(--amber);" href="/listen/{ep['slug']}">&#9654; Listen</a>
    <button class="btn-sec copy-ep" type="button" data-url="{url}">Copy Link</button>
  </div>
</div>"""
        )
    return f"""<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Direct Podcast Links — 8b.is</title>
  <meta name="description" content="All 13 8b.is NotebookLM audio deep dives with clean, 1-tap shareable direct listening links.">
  <style>{SHARED_CSS}</style>
</head>
<body>
  <div class="wrap">
    <header class="top-bar">
      <a class="brand" href="https://8b.is/"><span class="brand-dot">8b</span><span>8b.is &middot; Direct Listen Shelf</span></a>
      <nav class="top-links">
        <a href="https://8b.is/#media">Watch &amp; Listen</a>
        <a href="https://8b.is/podcasts">Classic Shelf</a>
        <a href="https://8b.is/">Home</a>
      </nav>
    </header>
    <span class="eyebrow"><span class="dot"></span>{len(EPISODES)} SHAREABLE DIRECT-PLAY EPISODES</span>
    <h1>Send Anyone a Link &mdash; Instant Listening</h1>
    <p class="desc">Every episode has its own clean <code>https://8b.is/listen/&lt;slug&gt;</code> URL with rich chat previews and a front-and-center 1-tap player.</p>
    <div class="ep-list">
      {"".join(rows)}
    </div>
  </div>
  <script>
  (function () {{
    var btns = document.querySelectorAll('.copy-ep');
    for (var i = 0; i < btns.length; i++) {{
      btns[i].addEventListener('click', function () {{
        var b = this;
        var u = b.getAttribute('data-url');
        if (navigator.clipboard && navigator.clipboard.writeText) {{
          navigator.clipboard.writeText(u).then(function () {{
            b.textContent = 'Copied!';
            window.setTimeout(function () {{ b.textContent = 'Copy Link'; }}, 1600);
          }}).catch(function () {{ window.prompt('Copy link:', u); }});
        }} else {{
          window.prompt('Copy link:', u);
        }}
      }});
    }}
  }})();
  </script>
</body>
</html>
"""

def main() -> None:
    os.makedirs(OUT_DIR, exist_ok=True)
    with open(os.path.join(OUT_DIR, "index.html"), "w", encoding="utf-8") as f:
        f.write(render_index())
    for idx, ep in enumerate(EPISODES):
        ep_dir = os.path.join(OUT_DIR, ep["slug"])
        os.makedirs(ep_dir, exist_ok=True)
        with open(os.path.join(ep_dir, "index.html"), "w", encoding="utf-8") as f:
            f.write(render_episode(idx))
    print(f"Generated {len(EPISODES)} direct-listen pages + index under {OUT_DIR}")

if __name__ == "__main__":
    main()
