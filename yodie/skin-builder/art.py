"""Smooth, shaded sprites: drawn 8x bigger, then shrunk so edges blend."""
import math, random
from PIL import Image, ImageDraw, ImageFilter

S = 8
rnd = random.Random(11)

def sprite(w, h, fn):
    big = Image.new("RGBA", (w * S, h * S), (0, 0, 0, 0))
    fn(ImageDraw.Draw(big), w * S, h * S, big)
    return big.resize((w, h), Image.LANCZOS)

def put(img, spr, x, y):
    base = img.convert("RGBA")
    base.alpha_composite(spr, (x, y))
    img.paste(base.convert("RGB"))

def mix(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))

# ---------- weed leaf ----------
def leaf(size, bright=False):
    fillc = (96, 200, 60) if bright else (66, 160, 40)
    edge = (40, 110, 26)
    vein = (170, 245, 120) if bright else (130, 215, 90)

    def draw(d, W, H, big):
        bx, by = W * 0.5, H * 0.74
        L = H * 0.70
        specs = [(0, 1.0), (-28, 0.84), (28, 0.84), (-60, 0.64), (60, 0.64), (-98, 0.36), (98, 0.36)]
        for ang, k in specs:
            a = math.radians(ang - 90)
            ln = L * k
            ux, uy = math.cos(a), math.sin(a)
            px, py = -uy, ux
            left, right = [], []
            n = 14
            for i in range(n + 1):
                t = i / n
                wdt = ln * (0.16 if size >= 13 else 0.115) * math.sin(math.pi * t) ** 0.75
                wdt *= 1.25 if i % 2 else 0.8  # serrated edge
                cx, cy = bx + ux * ln * t, by + uy * ln * t
                left.append((cx + px * wdt, cy + py * wdt))
                right.append((cx - px * wdt, cy - py * wdt))
            poly = left + right[::-1]
            d.polygon(poly, fill=edge)
            # inner fill, a touch smaller, so the outline reads darker
            inner = [(bx + (x - bx) * 0.97, by + (y - by) * 0.97) for x, y in poly]
            shrink = [(x + (bx + ux * ln * 0.5 - x) * 0.12, y + (by + uy * ln * 0.5 - y) * 0.12) for x, y in inner]
            d.polygon(shrink, fill=fillc)
            d.line([(bx, by), (bx + ux * ln * 0.9, by + uy * ln * 0.9)], fill=vein, width=max(1, int(W * 0.035)))
        d.line([(bx, by), (bx, H * 0.99)], fill=edge, width=max(2, int(W * 0.07)))
    return sprite(size, size, draw)

# ---------- stars ----------
def star(size, color=(240, 240, 240)):
    def draw(d, W, H, big):
        cx, cy, R, r = W / 2, H / 2, W * 0.48, W * 0.2
        pts = []
        for i in range(10):
            a = math.radians(-90 + i * 36)
            rr = R if i % 2 == 0 else r
            pts.append((cx + rr * math.cos(a), cy + rr * math.sin(a)))
        d.polygon(pts, fill=color + (255,))
    return sprite(size, size, draw)

# ---------- spider ----------
def spider(w=9, h=9, color=(240, 240, 240)):
    c = color + (255,)
    def draw(d, W, H, big):
        cx, cy = W / 2, H * 0.55
        lw = max(2, int(W * 0.11))
        for side in (-1, 1):
            for i, (ay, ky) in enumerate([(-0.25, -0.35), (-0.08, -0.1), (0.08, 0.15), (0.22, 0.42)]):
                knee = (cx + side * W * 0.3, cy + H * ay - H * 0.12)
                foot = (cx + side * W * 0.47, cy + H * ky + H * 0.12)
                d.line([(cx, cy + H * ay * 0.4), knee, foot], fill=c, width=lw)
        d.ellipse((cx - W * 0.17, cy - H * 0.05, cx + W * 0.17, cy + H * 0.33), fill=c)
        d.ellipse((cx - W * 0.11, cy - H * 0.25, cx + W * 0.11, cy - H * 0.02), fill=c)
    return sprite(w, h, draw)

# ---------- web ----------
def web(w, h, anchor, a0, a1, spokes=6, rings=4, color=(225, 225, 225)):
    c = color + (255,)
    def draw(d, W, H, big):
        ax, ay = anchor[0] * S, anchor[1] * S
        R = max(W, H) * 1.05
        angs = [math.radians(a0 + (a1 - a0) * i / (spokes - 1)) for i in range(spokes)]
        lw = int(S * 0.85)
        for a in angs:
            d.line([(ax, ay), (ax + R * math.cos(a), ay + R * math.sin(a))], fill=c, width=lw)
        for k in range(1, rings + 1):
            rr = R * (k / (rings + 0.4)) ** 1.1
            pts = [(ax + rr * math.cos(a), ay + rr * math.sin(a)) for a in angs]
            for p, q in zip(pts, pts[1:]):
                mx, my = (p[0] + q[0]) / 2, (p[1] + q[1]) / 2
                dx, dy = mx - ax, my - ay
                n = math.hypot(dx, dy) or 1
                sag = rr * 0.12
                d.line([p, (mx - dx / n * sag, my - dy / n * sag), q], fill=c, width=lw, joint="curve")
    return sprite(w, h, draw)

# ---------- scratchy lettering, in the spirit of the logo ----------
STROKES = {
    "Y": [[(0.05, 0), (0.5, 0.5)], [(0.95, 0), (0.5, 0.5)], [(0.5, 0.5), (0.45, 1.18)]],
    "O": "ellipse",
    "D": [[(0.12, -0.02), (0.1, 1.02)], [(0.08, 0.02), (0.6, 0.08), (0.92, 0.45), (0.6, 0.92), (0.08, 1.0)]],
    "I": [[(0.45, -0.02), (0.5, 1.0), (0.56, 1.2)]],
    "E": [[(0.12, 0), (0.1, 1)], [(0.1, 0.02), (0.88, 0)], [(0.1, 0.5), (0.7, 0.47)], [(0.1, 0.98), (0.9, 1.0), (0.92, 1.22)]],
    "L": [[(0.14, -0.02), (0.1, 1.0), (0.06, 1.22)], [(0.1, 0.98), (0.85, 0.97)]],
    "A": [[(0.04, 1.0), (0.5, -0.02)], [(0.5, -0.02), (0.96, 1.0), (1.0, 1.2)], [(0.24, 0.62), (0.76, 0.6)]],
    "N": [[(0.06, 1.2), (0.08, 0)], [(0.08, 0), (0.92, 1.0)], [(0.92, 1.0), (0.94, -0.02)]],
}

def jitter(path, amt=0.035, n=3):
    out = []
    for (x0, y0), (x1, y1) in zip(path, path[1:]):
        for i in range(n):
            t = i / n
            out.append((x0 + (x1 - x0) * t + rnd.uniform(-amt, amt), y0 + (y1 - y0) * t + rnd.uniform(-amt, amt)))
    out.append(path[-1])
    return out

def lettering(text, cap=9, color=(240, 240, 240), stroke=0.15):
    lw_px, gap = 0.72, 0.42  # letter width and gap, in units of cap height
    units = sum(lw_px + gap if ch != " " else 0.6 for ch in text) - gap
    w = math.ceil(units * cap) + 2
    h = math.ceil(cap * 1.3) + 1
    c = color + (255,)
    def draw(d, W, H, big):
        sc = cap * S
        x = S
        lw = max(2, int(sc * stroke))
        for ch in text:
            if ch == " ":
                x += 0.6 * sc
                continue
            spec = STROKES[ch]
            def P(u, v):
                return (x + u * lw_px * sc, S * 0.5 + v * sc)
            if spec == "ellipse":
                pts = [(0.5 + 0.48 * math.cos(a / 20 * 2 * math.pi - 1.2), 0.5 + 0.5 * math.sin(a / 20 * 2 * math.pi - 1.2)) for a in range(19)]
                paths = [pts]
            else:
                paths = spec
            for path in paths:
                pts = [P(u, v) for u, v in jitter(path)]
                d.line(pts, fill=c, width=lw, joint="curve")
                # little spike at the stroke start, like a pen flick
                (x0, y0), (x1, y1) = pts[0], pts[1]
                d.line([(x0, y0), (x0 - (x1 - x0) * 0.25, y0 - (y1 - y0) * 0.25)], fill=c, width=max(1, lw // 2))
            x += (lw_px + gap) * sc
    return sprite(w, h, draw)

# ---------- joint ----------
def joint(length, thick, vertical, lit):
    def draw(d, W, H, big):
        L = H if vertical else W
        T = W if vertical else H
        def rect(a0, a1, color_fn):
            for i in range(int(T)):
                t = abs(i - T / 2) / (T / 2)
                col = color_fn(t)
                if vertical:
                    d.line([(i, a0), (i, a1)], fill=col)
                else:
                    d.line([(a0, i), (a1, i)], fill=col)
        paper = lambda t: mix((250, 250, 248), (170, 170, 165), t ** 2)
        filt = lambda t: mix((228, 180, 120), (150, 105, 60), t ** 2)
        # vertical joints burn at the top; horizontal ones at the right
        if vertical:
            rect(L * 0.18, L * 0.78, paper)
            rect(L * 0.78, L - 1, filt)
            rect(L * 0.08, L * 0.18, lambda t: mix((130, 130, 130), (80, 80, 80), t))
            ember = mix((255, 200, 60), (255, 90, 20), 0.3) if lit else (190, 50, 25)
            d.ellipse((T * 0.15, 0, T * 0.85, L * 0.13), fill=ember + (255,))
        else:
            rect(0, L * 0.2, filt)
            rect(L * 0.2, L * 0.86, paper)
            rect(L * 0.86, L * 0.94, lambda t: mix((130, 130, 130), (80, 80, 80), t))
            ember = (255, 140, 40) if lit else (190, 50, 25)
            d.ellipse((L * 0.92, T * 0.1, L - 1, T * 0.9), fill=ember + (255,))
    w, h = (thick, length) if vertical else (length, thick)
    return sprite(w, h, draw)

# ---------- lighter (flip-top style) ----------
def lighter(w, h, bright):
    def draw(d, W, H, big):
        body = (96, 200, 60) if bright else (66, 160, 40)
        top = H * 0.36
        for i in range(W):
            t = abs(i - W * 0.5) / (W * 0.5)
            d.line([(i, top), (i, H - 1)], fill=mix(mix(body, (255, 255, 255), 0.2), mix(body, (0, 0, 0), 0.5), t ** 1.6))
        d.line([(0, top + H * 0.2), (W, top + H * 0.2)], fill=(20, 60, 15), width=int(S * 0.8))  # lid seam
        d.rectangle((W * 0.05, H * 0.22, W * 0.55, top), fill=(190, 190, 195))            # chimney
        d.ellipse((W * 0.58, H * 0.2, W * 0.95, top + H * 0.04), fill=(120, 120, 125))     # flint wheel
        flame_out = (255, 140, 30) if bright else (210, 80, 25)
        flame_in = (255, 235, 120) if bright else (255, 180, 70)
        d.polygon([(W * 0.3, 0), (W * 0.5, H * 0.22), (W * 0.1, H * 0.22)], fill=flame_out)
        d.ellipse((W * 0.14, H * 0.08, W * 0.46, H * 0.23), fill=flame_out)
        d.ellipse((W * 0.22, H * 0.13, W * 0.38, H * 0.22), fill=flame_in)
    return sprite(w, h, draw)

# ---------- simple arrow glyphs, crisp ----------
def tri(w, h, direction=1, color=(240, 240, 240)):
    def draw(d, W, H, big):
        if direction > 0:
            d.polygon([(0, 0), (W, H / 2), (0, H)], fill=color + (255,))
        else:
            d.polygon([(W, 0), (0, H / 2), (W, H)], fill=color + (255,))
    return sprite(w, h, draw)
