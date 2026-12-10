"""Builds the Yodie Land Winamp skin from Spotifast's built-in skin layout."""
import os, random, shutil, zipfile
import numpy as np
from PIL import Image, ImageDraw

BASE = "/tmp/base"
OUT = "/home/claude/skin/out"
WHITE = (238, 238, 238)
GRAY = (120, 120, 120)
G_HI = (120, 222, 74)    # bright leaf green
G_MID = (74, 170, 46)
G_DK = (38, 100, 24)
TAN = (214, 168, 110)
EMBER = (255, 120, 30)
EMBER_DK = (200, 40, 20)
ASH = (150, 150, 150)

random.seed(7)

# ---------- recolor the template into black / white / weed green ----------
CURVE = [(0, 0), (20, 4), (30, 8), (45, 22), (60, 42), (110, 150), (170, 232), (255, 255)]

def curve(v):
    xs, ys = zip(*CURVE)
    return np.interp(v, xs, ys)

def recolor(im):
    a = np.asarray(im.convert("RGB")).astype(float)
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    lum = 0.299 * r + 0.587 * g + 0.114 * b
    green = (g > r + 40) & (g > b + 20)
    out = np.empty_like(a)
    gray = curve(lum)
    for c in range(3):
        out[..., c] = gray
    t = np.clip(lum / 150.0, 0, 1.25)[..., None]
    dk, hi = np.array(G_DK, float), np.array(G_HI, float)
    gcol = dk + (hi - dk) * np.clip(t, 0, 1)
    gcol = np.where(t > 1, hi + (255 - hi) * (t - 1) * 0.6, gcol)
    out[green] = gcol[green]
    return Image.fromarray(np.clip(out, 0, 255).astype(np.uint8), "RGB")

# ---------- little pixel drawings ----------
def stamp(img, rows, x, y, colors):
    px = img.load()
    for j, row in enumerate(rows):
        for i, ch in enumerate(row):
            if ch in colors:
                px[x + i, y + j] = colors[ch]

LEAF9 = [
    "....#....",
    "....#....",
    ".#..#..#.",
    ".##.#.##.",
    "..#####..",
    "###.#.###",
    "...###...",
    "....s....",
    "....s....",
]
LEAF7 = [
    "...#...",
    ".#.#.#.",
    ".#####.",
    "##.#.##",
    "..###..",
    "...s...",
    "...s...",
]
STAR = [
    "..#..",
    "..#..",
    "#####",
    ".#.#.",
    "#...#",
]
SPIDER = [
    "#.....#",
    ".#.#.#.",
    "..###..",
    "#.###.#",
    ".#####.",
    "#.###.#",
    "..#.#..",
]

def leaf(img, rows, x, y, bright=False):
    stamp(img, rows, x, y, {"#": G_HI if bright else G_MID, "s": G_DK})

# scratchy hand-drawn letters, 5 wide x 8 tall (last row is drips)
FONT = {
    "Y": ["#...#", "#...#", ".#.#.", "..#..", "..#..", "..#..", ".#...", "#...."],
    "O": [".##..", "#..#.", "#...#", "#...#", "#...#", ".#..#", "..##.", "....."],
    "D": ["###..", "#..#.", "#...#", "#...#", "#...#", "#..#.", "##...", "#...."],
    "I": [".###.", "..#..", "..#..", "..#..", "..#..", "..#..", ".##..", "..#.."],
    "E": ["#####", "#....", "#....", "####.", "#....", "#....", ".####", "....#"],
    "L": ["#....", "#....", "#....", "#....", "#....", "#....", "####.", "...#."],
    "A": ["..#..", ".#.#.", ".#.#.", "#...#", "#####", "#...#", "#...#", "#...."],
    "N": ["#...#", "##..#", "#.#.#", "#.#.#", "#..##", "#...#", "#...#", "....#"],
    " ": ["....."] * 8,
}

def write(img, text, x, y, color=WHITE):
    for ch in text:
        stamp(img, FONT[ch], x, y, {"#": color})
        x += 6 if ch != " " else 4
    return x

def text_width(text):
    return sum(6 if c != " " else 4 for c in text) - 1

def scratch_line(d, x0, x1, y, color):
    """A slightly wobbly hand-drawn horizontal line."""
    for x in range(x0, x1):
        yy = y + (1 if random.random() < 0.12 else 0)
        d.point((x, yy), fill=color)

def web(img, cx, cy, radius, a0, a1, color=WHITE, spokes=6, rings=4):
    """Spiderweb anchored at (cx, cy) fanning from angle a0 to a1 (degrees)."""
    d = ImageDraw.Draw(img)
    angs = np.linspace(np.radians(a0), np.radians(a1), spokes)
    for a in angs:
        d.line([(cx, cy), (cx + radius * np.cos(a), cy + radius * np.sin(a))], fill=color)
    for k in range(1, rings + 1):
        rr = radius * k / (rings + 0.3)
        pts = []
        for a in angs:
            sag = rr * (0.9 + random.uniform(-0.05, 0.05))
            pts.append((cx + sag * np.cos(a), cy + sag * np.sin(a)))
        for p, q in zip(pts, pts[1:]):
            # sagging strand between spokes
            mx, my = (p[0] + q[0]) / 2, (p[1] + q[1]) / 2
            dx, dy = mx - cx, my - cy
            n = max(1e-6, np.hypot(dx, dy))
            mid = (mx - dx / n * 1.2, my - dy / n * 1.2)
            d.line([p, mid, q], fill=color)

def fill(img, box, color):
    ImageDraw.Draw(img).rectangle(box, fill=color)

def bg_at(img, x, y):
    return img.getpixel((x, y))

# ---------- build ----------
shutil.rmtree(OUT, ignore_errors=True)
os.makedirs(OUT)
imgs = {}
for f in os.listdir(BASE):
    if f.endswith(".bmp"):
        imgs[f] = recolor(Image.open(os.path.join(BASE, f)))

import art

# main window: logo-style web + dangling spider in the bottom right
m = imgs["main.bmp"]
bg = bg_at(m, 5, 100)
fill(m, (240, 85, 272, 113), bg)
art.put(m, art.web(28, 24, (28, 0), 90, 180, spokes=6, rings=4), 245, 86)
ImageDraw.Draw(m).line([(251, 95), (251, 103)], fill=(200, 200, 200))
stamp(m, SPIDER, 248, 102, {"#": WHITE})
for sx, sy in [(152, 107), (166, 108), (180, 107)]:
    art.put(m, art.star(6), sx, sy)

# title bar: scratchy YODIE LAND lettering, leaf instead of the old icon
t = imgs["titlebar.bmp"]
word_on = art.lettering("YODIE LAND", cap=8)
word_off = art.lettering("YODIE LAND", cap=8, color=(115, 115, 115))
def retitle(y, active, left=None):
    tb = bg_at(t, 30, y + 7)
    word = word_on if active else word_off
    if left is None:
        fill(t, (27 + 10, y + 1, 27 + 264, y + 12), tb)
        x0 = 27 + (275 - word.width) // 2
        art.put(t, word, x0, y + 1)
        dd = ImageDraw.Draw(t)
        line = (150, 150, 150) if active else (70, 70, 70)
        for yy in (y + 5, y + 8):
            scratch_line(dd, 27 + 14, x0 - 12, yy, line)
            scratch_line(dd, x0 + word.width + 12, 27 + 262, yy, line)
        st = art.star(6, (240, 240, 240) if active else (115, 115, 115))
        art.put(t, st, x0 - 9, y + 4); art.put(t, st, x0 + word.width + 3, y + 4)
    else:
        fill(t, (left, y + 1, left + 70, y + 12), tb)
        art.put(t, word, left + 1, y + 1)

retitle(0, True); retitle(15, False); retitle(57, True); retitle(72, False)
retitle(29, True, left=27 + 10); retitle(42, False, left=27 + 10)
for yy, bright in ((0, True), (9, False)):
    fill(t, (0, yy, 8, yy + 8), bg_at(t, 30, 7))
    art.put(t, art.leaf(9, bright), 0, yy)

# control buttons; pressed ones sit 1px lower-right, like a real button press
cb = imgs["cbuttons.bmp"]
def icon_area(x, y, w, h):
    c = bg_at(cb, x + 3, y + h // 2)
    fill(cb, (x + 2, y + 2, x + w - 3, y + h - 3), c)

WHITE_T = (240, 240, 240)
for row, bright in ((0, False), (18, True)):
    for x, w in ((0, 23), (23, 23), (46, 23), (69, 23), (92, 22)):
        icon_area(x, row, w, 18)
    o = 1 if bright else 0
    y = row + 3 + o
    fill(cb, (3 + o, y + 2, 3 + o, y + 10), WHITE_T)
    art.put(cb, art.tri(5, 9, -1), 4 + o, y + 2)
    art.put(cb, art.leaf(11, bright), 10 + o, y)
    art.put(cb, art.leaf(13, bright), 24 + o, y - 1)
    art.put(cb, art.tri(5, 9, 1), 38 + o, y + 2)
    for jx in (52, 58):
        art.put(cb, art.joint(12, 4, True, bright), jx + o, y)
    ImageDraw.Draw(cb).rectangle((74 + o, y - 1, 86 + o, y + 11), outline=WHITE_T)
    art.put(cb, art.leaf(11, bright), 75 + o, y)
    art.put(cb, art.leaf(11, bright), 94 + o, y)
    art.put(cb, art.tri(5, 9, 1), 105 + o, y + 2)
    fill(cb, (110 + o, y + 2, 110 + o, y + 10), WHITE_T)
for row, bright in ((0, False), (16, True)):
    o = 1 if bright else 0
    c = bg_at(cb, 117, row + 8)
    fill(cb, (116, row + 2, 133, row + 13), c)
    art.put(cb, art.lighter(9, 13, bright), 120 + o, row + 1 + o)

# position bar thumb: a joint, lit up while you drag it
pb = imgs["posbar.bmp"]
for x, lit in ((248, False), (278, True)):
    fill(pb, (x, 0, x + 28, 9), bg_at(pb, 5, 5))
    art.put(pb, art.joint(29, 6, False, lit), x, 2)

# volume and balance thumbs: a leaf on a dark disc with a light ring
for name in ("volume.bmp", "balance.bmp"):
    v = imgs[name]
    for x, bright in ((15, False), (0, True)):
        fill(v, (x, 422, x + 13, 432), bg_at(v, 1, 5))
        ImageDraw.Draw(v).ellipse((x + 1, 422, x + 12, 432), fill=(12, 12, 12), outline=(200, 200, 200) if bright else (140, 140, 140))
        art.put(v, art.leaf(9, True), x + 2, 422)

# equalizer: web tucked inside the top-right corner
eq = imgs["eqmain.bmp"]
art.put(eq, art.web(20, 18, (20, 0), 90, 180, spokes=5, rings=3, color=(170, 170, 170)), 252, 14)

for f, im in imgs.items():
    im.save(os.path.join(OUT, f), "BMP")

# visualizer: white-green tops fading to dark green
bands = []
top, bot = np.array((230, 255, 215)), np.array((30, 95, 18))
for i in range(16):
    c = (top + (bot - top) * (i / 15)).round().astype(int)
    bands.append(f"{c[0]},{c[1]},{c[2]} // band {i}")
vis = ["5,5,5 // background", "28,28,28 // grid", *bands,
       "238,238,238 // oscilloscope", "200,200,200 // oscilloscope",
       "200,200,200 // oscilloscope", "150,150,150 // oscilloscope",
       "150,150,150 // oscilloscope", "255,255,255 // peaks"]
open(os.path.join(OUT, "viscolor.txt"), "w").write("\n".join(vis) + "\n")
open(os.path.join(OUT, "pledit.txt"), "w").write(
    "[Text]\nNormal=#D6D6D6\nCurrent=#78DE4A\nNormalBG=#060606\nSelectedBG=#1D2B18\nFont=Arial\n")

# package
wsz = "/home/claude/skin/Yodie Land.wsz"
with zipfile.ZipFile(wsz, "w", zipfile.ZIP_DEFLATED) as z:
    for f in sorted(os.listdir(OUT)):
        z.write(os.path.join(OUT, f), f)

# preview of the main window as Winamp draws it
P = m.copy()
P.paste(t.crop((27, 0, 302, 14)), (0, 0))
for i, x in enumerate((16, 39, 62, 85, 108)):
    w = 22 if i == 4 else 23
    P.paste(cb.crop((x - 16, 0, x - 16 + w, 18)), (x, 88))
P.paste(cb.crop((114, 0, 136, 16)), (136, 89))
P.paste(pb.crop((0, 0, 248, 10)), (16, 72))
P.paste(pb.crop((248, 0, 277, 10)), (16 + 70, 72))
vol = imgs["volume.bmp"]; P.paste(vol.crop((0, 15 * 18, 68, 15 * 18 + 13)), (107, 57))
P.paste(vol.crop((15, 422, 29, 433)), (107 + 40, 58))
bal = imgs["balance.bmp"]; P.paste(bal.crop((9, 0, 47, 13)), (177, 57))
P.paste(bal.crop((15, 422, 29, 433)), (177 + 12, 58))
sr = imgs["shufrep.bmp"]
P.paste(sr.crop((28, 0, 75, 15)), (164, 89)); P.paste(sr.crop((0, 0, 28, 15)), (210, 89))
P.paste(sr.crop((0, 61, 23, 73)), (219, 58)); P.paste(sr.crop((23, 61, 46, 73)), (242, 58))
txt = imgs["text.bmp"]
x = 111
for ch in "FULCRUM - BOBA BOYZ":
    if ch.isalpha():
        k = ord(ch) - 65; P.paste(txt.crop((k * 5, 0, k * 5 + 5, 6)), (x, 27))
    x += 5
num = imgs["numbers.bmp"]
for dgt, x in ((1, 48), (2, 78), (7, 90)):
    P.paste(num.crop((dgt * 9, 0, dgt * 9 + 9, 13)), (x, 26))
P.resize((275 * 4, 116 * 4), Image.NEAREST).save("/home/claude/skin/preview_main.png")
cb.resize((136 * 6, 36 * 6), Image.NEAREST).save("/home/claude/skin/preview_buttons.png")
t.resize((344 * 3, 87 * 3), Image.NEAREST).save("/home/claude/skin/preview_titlebar.png")
print("built", wsz)
