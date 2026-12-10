// Album Circle: full screen player for Spicetify.
// Circle album art on the left, synced lyrics on the right, album color gradient behind.
(function albumCircle() {
  const S = window.Spicetify;
  if (!(S && S.Player && S.CosmosAsync && (S.Playbar || S.Topbar) && document.body)) {
    setTimeout(albumCircle, 300);
    return;
  }
  if (window.__albumCircle) return;
  window.__albumCircle = true;
  const P = S.Player;

  const css = `
#ac{position:fixed;inset:0;z-index:99999;display:none;overflow:hidden;color:#fff;background:#111;text-shadow:0 1px 8px rgba(0,0,0,.35);font-family:var(--font-family,system-ui,sans-serif)}
#ac.open{display:block}
#ac.idle{cursor:none}
#ac .bg{position:absolute;inset:-40%;animation:ac-drift 30s ease-in-out infinite alternate;transition:opacity 1.2s;opacity:0}
#ac .bg.show{opacity:1}
@keyframes ac-drift{from{transform:rotate(-12deg) scale(1)}to{transform:rotate(14deg) scale(1.15)}}
#ac .shade{position:absolute;inset:0;background:rgba(0,0,0,.4)}
#ac .main{position:absolute;inset:0;display:flex;align-items:center;gap:6vw;padding:6vh 6vw}
#ac .left{flex:0 0 min(36vw,58vh);display:flex;flex-direction:column;align-items:center;text-align:center;transition:transform .6s}
#ac .disc{position:relative;width:82%;aspect-ratio:1;margin-bottom:4vh}
#ac .ring{position:absolute;inset:-4%;border-radius:50%;border:2px solid rgba(255,255,255,.7);box-shadow:0 0 40px 6px rgba(255,255,255,.25);opacity:.35}
#ac .art{position:absolute;inset:0;border-radius:50%;background:#222 center/cover;box-shadow:0 20px 70px rgba(0,0,0,.5)}
#ac .title{font-size:clamp(20px,3.4vh,40px);font-weight:800;line-height:1.2}
#ac .artist{font-size:clamp(14px,2.2vh,26px);opacity:.75;margin-top:6px}
#ac .progress{width:100%;margin-top:3vh}
#ac .bar{height:16px;display:flex;align-items:center;cursor:pointer}
#ac .track{width:100%;height:5px;border-radius:3px;background:rgba(255,255,255,.25);overflow:hidden}
#ac .fill{height:100%;background:#fff;transform-origin:left;transform:scaleX(0)}
#ac .times{display:flex;justify-content:space-between;font-size:13px;opacity:.7;font-variant-numeric:tabular-nums}
#ac .lyrics{flex:1;min-width:0;height:100%;overflow:hidden;position:relative;-webkit-mask-image:linear-gradient(transparent,#000 18%,#000 82%,transparent)}
#ac .lyrics.static{overflow-y:auto}
#ac .lyrics::-webkit-scrollbar{display:none}
#ac .scroll{padding:40vh 0;transition:transform .55s cubic-bezier(.25,.8,.25,1)}
#ac .static .scroll{padding:12vh 0}
#ac .line{font-size:clamp(22px,4.6vh,54px);font-weight:800;line-height:1.25;padding:1.4vh 0;opacity:.45;cursor:pointer;transition:opacity .35s,transform .35s;transform:scale(.94);transform-origin:left center}
#ac .line.on{opacity:1;transform:scale(1)}
#ac .static .line{opacity:.85;cursor:default;transform:none;font-size:clamp(18px,3vh,32px)}
#ac .note{position:absolute;top:50%;width:100%;font-size:24px;opacity:.6}
#ac.solo .main{justify-content:center}
#ac.solo .lyrics{display:none}
#ac .controls{margin-top:2vh;display:flex;gap:14px;transition:opacity .4s}
#ac .close{position:absolute;top:20px;right:24px;transition:opacity .4s}
#ac button{all:unset;cursor:pointer;width:52px;height:52px;border-radius:50%;display:flex;align-items:center;justify-content:center;background:rgba(0,0,0,.35)}
#ac button:hover,#ac button:focus-visible{background:rgba(255,255,255,.25)}
#ac button svg{width:22px;height:22px;fill:#fff}
#ac.idle .controls,#ac.idle .close{opacity:0;pointer-events:none}
@media (max-aspect-ratio:1/1){#ac .main{flex-direction:column}#ac .left{flex:0 0 auto;width:min(70vw,38vh)}#ac .lyrics{width:100%}}
`;

  const icon = (d) => `<svg viewBox="0 0 24 24"><path d="${d}"/></svg>`;
  const ICON = {
    prev: icon("M6 5h2v14H6zM20 5v14L9 12z"),
    next: icon("M16 5h2v14h-2zM4 5l11 7-11 7z"),
    play: icon("M7 4v16l13-8z"),
    pause: icon("M6 5h4v14H6zM14 5h4v14h-4z"),
    close: icon("M6 4.6 12 10.6 18 4.6 19.4 6 13.4 12 19.4 18 18 19.4 12 13.4 6 19.4 4.6 18 10.6 12 4.6 6z"),
  };

  const style = document.createElement("style");
  style.textContent = css;
  const root = document.createElement("div");
  root.id = "ac";
  root.innerHTML = `
<div class="bg"></div><div class="bg"></div><div class="shade"></div>
<div class="main">
  <div class="left">
    <div class="disc"><div class="ring"></div><div class="art"></div></div>
    <div class="title"></div><div class="artist"></div>
    <div class="progress"><div class="bar"><div class="track"><div class="fill"></div></div></div>
    <div class="times"><span class="now">0:00</span><span class="total">0:00</span></div></div>
    <div class="controls">
  <button class="prev" title="Previous">${ICON.prev}</button>
  <button class="play" title="Play or pause">${ICON.play}</button>
  <button class="next" title="Next">${ICON.next}</button>
</div>
  </div>
  <div class="lyrics"></div>
</div>
<button class="close" title="Close (Esc)">${ICON.close}</button>`;
  document.head.appendChild(style);
  document.body.appendChild(root);

  const $ = (s) => root.querySelector(s);
  const ui = {
    bgs: root.querySelectorAll(".bg"), art: $(".art"), ring: $(".ring"), title: $(".title"), artist: $(".artist"),
    fill: $(".fill"), bar: $(".bar"), now: $(".now"), total: $(".total"), lyrics: $(".lyrics"), play: $(".play"),
  };

  let isOpen = false, uri = null, lines = [], synced = false, active = -1;
  let moved = true, front = 0, shownSecond = -1;
  let beats = [], raf = 0, idleTimer = 0, playingShown = null;

  const fmt = (ms) => {
    const s = Math.max(0, Math.floor(ms / 1000));
    return Math.floor(s / 60) + ":" + String(s % 60).padStart(2, "0");
  };
  const imageUrl = (u) => (u && u.startsWith("spotify:image:") ? "https://i.scdn.co/image/" + u.slice(14) : u || "");

  function track() {
    const item = P.data && (P.data.item || P.data.track);
    if (!item) return null;
    const m = item.metadata || {};
    return {
      uri: item.uri,
      title: item.name || m.title || "",
      artist: (item.artists || []).map((a) => a.name).join(", ") || m.artist_name || m.show_name || m.album_title || "",
      album: (item.album && item.album.name) || m.album_title || "",
      cover: imageUrl(m.image_xlarge_url || m.image_large_url || m.image_url),
      duration: Number((item.duration && item.duration.milliseconds) || m.duration) || P.getDuration() || 0,
    };
  }

  // ---- background colors, picked from the album cover ----
  const FALLBACK = [[60, 60, 90], [90, 50, 90], [30, 70, 90], [40, 40, 50]];

  function paletteFrom(url) {
    return new Promise((done) => {
      const img = new Image();
      img.crossOrigin = "anonymous";
      img.onerror = () => { console.warn("[Album Circle] could not load cover colors"); done(FALLBACK); };
      img.onload = () => {
        try {
          const c = document.createElement("canvas");
          c.width = c.height = 40;
          const g = c.getContext("2d", { willReadFrequently: true });
          g.drawImage(img, 0, 0, 40, 40);
          const d = g.getImageData(0, 0, 40, 40).data;
          const buckets = new Map();
          for (let i = 0; i < d.length; i += 4) {
            const key = (d[i] >> 6) * 16 + (d[i + 1] >> 6) * 4 + (d[i + 2] >> 6);
            const b = buckets.get(key) || [0, 0, 0, 0];
            b[0] += d[i]; b[1] += d[i + 1]; b[2] += d[i + 2]; b[3]++;
            buckets.set(key, b);
          }
          // favor common AND colorful shades, and skip near-duplicates
          const ranked = [...buckets.values()]
            .map((b) => {
              const rgb = [b[0] / b[3], b[1] / b[3], b[2] / b[3]].map(Math.round);
              const sat = (Math.max(...rgb) - Math.min(...rgb)) / 255;
              return { rgb, score: b[3] * (0.25 + sat * 2) };
            })
            .sort((a, b) => b.score - a.score);
          const picked = [];
          for (const { rgb } of ranked) {
            if (picked.every((p) => Math.hypot(p[0] - rgb[0], p[1] - rgb[1], p[2] - rgb[2]) > 60)) picked.push(rgb);
            if (picked.length === 4) break;
          }
          const n = picked.length;
          while (picked.length < 4) picked.push(picked[picked.length % n].map((v) => Math.round(v * 0.55)));
          done(picked);
        } catch (e) {
          console.warn("[Album Circle] cover colors failed", e);
          done(FALLBACK);
        }
      };
      img.src = url;
    });
  }

  function paint([a, b, c, d]) {
    const spot = (col, pos) => `radial-gradient(circle at ${pos}, rgb(${col}) 0, rgba(${col},0) 48%)`;
    front = 1 - front;
    ui.bgs[front].style.backgroundImage = [
      spot(a, "28% 30%"), spot(b, "72% 28%"), spot(c, "70% 74%"), spot(d, "30% 72%"),
      `linear-gradient(135deg, rgb(${a}), rgb(${b}))`,
    ].join(",");
    ui.bgs.forEach((el, i) => el.classList.toggle("show", i === front));
  }

  // ---- lyrics ----
  async function spotifyLyrics(id) {
    const r = await S.CosmosAsync.get(
      `https://spclient.wg.spotify.com/color-lyrics/v2/track/${id}?format=json&vocalRemoval=false&market=from_token`
    );
    const l = r && r.lyrics;
    if (!l || !l.lines || !l.lines.length) return null;
    return {
      synced: l.syncType !== "UNSYNCED",
      lines: l.lines.map((x) => ({ t: Number(x.startTimeMs), text: x.words })),
    };
  }

  function parseLrc(text) {
    const out = [];
    for (const row of text.split("\n")) {
      const m = row.match(/^\[(\d+):(\d+(?:\.\d+)?)\](.*)$/);
      if (m) out.push({ t: (Number(m[1]) * 60 + Number(m[2])) * 1000, text: m[3].trim() });
    }
    return out;
  }

  // free backup lyrics site, used when Spotify has none
  async function lrclibLyrics(t) {
    const q = new URLSearchParams({
      track_name: t.title,
      artist_name: t.artist.split(",")[0],
      album_name: t.album,
      duration: Math.round(t.duration / 1000),
    });
    const r = await fetch("https://lrclib.net/api/get?" + q, { signal: AbortSignal.timeout(6000) });
    if (!r.ok) return null;
    const j = await r.json();
    if (j.syncedLyrics) return { synced: true, lines: parseLrc(j.syncedLyrics) };
    if (j.plainLyrics) return { synced: false, lines: j.plainLyrics.split("\n").map((text) => ({ t: 0, text })) };
    return null;
  }

  async function findLyrics(t) {
    const [, kind, id] = t.uri.split(":");
    if (kind !== "track" && kind !== "local") return null;
    const warn = (e) => (console.warn("[Album Circle] lyrics lookup failed", e), null);
    // never wait more than 5 seconds on Spotify before trying the backup
    const timeout = new Promise((done) => setTimeout(() => done(null), 5000));
    const first = kind === "track" ? await Promise.race([spotifyLyrics(id).catch(warn), timeout]) : null;
    if (first && first.synced) return first;
    const second = await lrclibLyrics(t).catch(warn);
    return second && second.synced ? second : first || second;
  }

  function showLyrics(result) {
    lines = result ? result.lines : [];
    synced = !!(result && result.synced);
    active = -1;
    moved = true;
    ui.lyrics.textContent = "";
    ui.lyrics.scrollTop = 0;
    ui.lyrics.classList.toggle("static", !synced);
    root.classList.toggle("solo", !lines.length);
    if (!lines.length) return;
    const scroll = document.createElement("div");
    scroll.className = "scroll";
    for (const line of lines) {
      const el = document.createElement("div");
      el.className = "line";
      el.textContent = line.text || "♪";
      if (synced) el.onclick = () => P.seek(Math.max(1, Math.round(line.t)));
      scroll.appendChild(el);
    }
    ui.lyrics.appendChild(scroll);
  }

  function followLyrics(pos) {
    if (!synced || !lines.length) return;
    let i = -1;
    while (i + 1 < lines.length && lines[i + 1].t <= pos + 150) i++;
    const scroll = ui.lyrics.firstElementChild;
    if (i !== active) {
      if (scroll.children[active]) scroll.children[active].classList.remove("on");
      if (scroll.children[i]) scroll.children[i].classList.add("on");
      active = i;
    } else if (!moved) return;
    moved = false;
    const el = scroll.children[Math.max(0, i)];
    const y = ui.lyrics.clientHeight / 2 - el.offsetTop - el.offsetHeight / 2;
    scroll.style.transform = `translateY(${Math.round(y)}px)`;
  }

  // ---- pulse ----
  // Uses Spotify's beat timing when it gives it out; otherwise a calm steady pulse.
  async function loadBeats(forUri) {
    beats = [];
    try {
      const data = await S.getAudioData(forUri);
      if (forUri === uri && data && data.beats) beats = data.beats.map((b) => b.start * 1000);
    } catch (e) {}
  }

  function pulseAt(pos) {
    if (!P.isPlaying()) return 0;
    if (!beats.length) return (1 - Math.cos((pos / 1200) * 2 * Math.PI)) / 2 * 0.6;
    let lo = 0, hi = beats.length - 1, last = -1;
    while (lo <= hi) {
      const mid = (lo + hi) >> 1;
      if (beats[mid] <= pos) { last = mid; lo = mid + 1; } else hi = mid - 1;
    }
    return last < 0 ? 0 : Math.exp(-(pos - beats[last]) / 180);
  }

  // ---- screen updates ----
  async function loadSong() {
    const t = track();
    if (!t || t.uri === uri) return;
    uri = t.uri;
    const mine = uri;
    ui.title.textContent = t.title;
    ui.artist.textContent = t.artist;
    ui.art.style.backgroundImage = t.cover ? `url("${t.cover}")` : "none";
    showLyrics(null);
    root.classList.remove("solo");
    const note = document.createElement("div");
    note.className = "note";
    note.textContent = "Loading lyrics…";
    ui.lyrics.appendChild(note);
    loadBeats(mine);
    paletteFrom(t.cover).then((p) => mine === uri && paint(p));
    const found = await findLyrics(t);
    if (mine === uri) showLyrics(found);
  }

  function frame() {
    if (!isOpen) return;
    const pos = P.getProgress(), dur = P.getDuration() || 1;
    ui.fill.style.transform = `scaleX(${Math.min(1, pos / dur)})`;
    const second = Math.floor(pos / 1000);
    if (second !== shownSecond) {
      shownSecond = second;
      ui.now.textContent = fmt(pos);
      ui.total.textContent = fmt(dur);
    }
    const k = pulseAt(pos);
    ui.art.style.transform = `scale(${1 + k * 0.025})`;
    ui.ring.style.transform = `scale(${1 + k * 0.06})`;
    ui.ring.style.opacity = 0.3 + k * 0.55;
    const playing = P.isPlaying();
    if (playing !== playingShown) {
      playingShown = playing;
      ui.play.innerHTML = playing ? ICON.pause : ICON.play;
    }
    followLyrics(pos);
    raf = requestAnimationFrame(frame);
  }

  function wake() {
    root.classList.remove("idle");
    clearTimeout(idleTimer);
    idleTimer = setTimeout(() => root.classList.add("idle"), 2500);
  }

  function open() {
    if (isOpen) return;
    isOpen = true;
    root.classList.add("open");
    root.requestFullscreen && root.requestFullscreen().catch(() => {});
    uri = null;
    loadSong();
    wake();
    raf = requestAnimationFrame(frame);
  }

  function close() {
    if (!isOpen) return;
    isOpen = false;
    root.classList.remove("open");
    cancelAnimationFrame(raf);
    clearTimeout(idleTimer);
    if (document.fullscreenElement === root) document.exitFullscreen().catch(() => {});
  }

  const click = (sel, fn) =>
    $(sel).addEventListener("click", (e) => { e.currentTarget.blur(); fn(); });
  click(".prev", () => P.back());
  click(".play", () => P.togglePlay());
  click(".next", () => P.next());
  click(".close", close);
  ui.bar.addEventListener("click", (e) => {
    const r = ui.bar.getBoundingClientRect();
    const frac = Math.min(1, Math.max(0, (e.clientX - r.left) / r.width));
    P.seek(Math.max(1, Math.round(frac * P.getDuration())));
  });
  root.addEventListener("mousemove", wake);
  window.addEventListener("resize", () => (moved = true));
  document.addEventListener("keydown", (e) => isOpen && e.key === "Escape" && close());
  document.addEventListener("fullscreenchange", () => !document.fullscreenElement && close());
  P.addEventListener("songchange", () => {
    if (!isOpen) return;
    loadSong();
    setTimeout(() => isOpen && loadSong(), 500);
    setTimeout(() => isOpen && loadSong(), 1500);
  });

  const toggle = () => (isOpen ? close() : open());
  if (S.Playbar) new S.Playbar.Button("Album Circle", "enhance", toggle);
  else new S.Topbar.Button("Album Circle", "enhance", toggle);
})();
