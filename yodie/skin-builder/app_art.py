"""Yodie Land: the app's logo, as white lines on see-through.

Writes assets/yodie/logo.png from yodie/logo.png. The app's icons are vector
art (see assets/yodie/CREDITS.md); only the logo is a picture. Run from the
repo root:

    python yodie/skin-builder/app_art.py
"""
import os

from PIL import Image

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
OUT = os.path.join(ROOT, "assets", "yodie")


def logo():
    """White lines on see-through, cropped to the drawing."""
    src = Image.open(os.path.join(ROOT, "yodie", "logo.png")).convert("L")
    alpha = src.point(lambda v: 0 if v < 24 else v)
    img = Image.new("RGBA", src.size, (255, 255, 255, 0))
    img.putalpha(alpha)
    return img.crop(alpha.getbbox())


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    logo().save(os.path.join(OUT, "logo.png"))
    print("wrote", os.path.join(OUT, "logo.png"))
