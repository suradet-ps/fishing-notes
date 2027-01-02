#!/usr/bin/env python3
"""Regenerate the 1200x630 `og-image.png` social-share banner.

Usage:
    python scripts/render-og-image.py

The card uses a real frame from the source videos (the same cover set as the
site) so shared links carry the journal's photography, not a generic logo.
"""

from __future__ import annotations

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "og-image.png"
COVER = ROOT / "content" / "assets" / "spoon-five-seasons.jpg"

W, H = 1200, 630

# Fill the card with the cover, cropping the excess width.
photo = Image.open(COVER).convert("RGB")
scale = max(W / photo.width, H / photo.height)
photo = photo.resize(
    (round(photo.width * scale), round(photo.height * scale)),
    Image.Resampling.LANCZOS,
)
left = (photo.width - W) // 2
top = (photo.height - H) // 2
photo = photo.crop((left, top, left + W, top + H))

# Darken the photo enough for the type, strongest on the left.
shade = Image.new("RGBA", (W, H), (0, 0, 0, 0))
shade_px = shade.load()
for y in range(H):
    for x in range(W):
        # 78% at the left edge, fading out around 72% of the width.
        strength = max(0.0, 1.0 - x / (W * 0.72))
        alpha = int(205 * strength)
        # A little extra darkness toward the bottom.
        alpha = max(alpha, int(90 * (y / H) ** 2))
        shade_px[x, y] = (26, 7, 15, min(alpha, 225))
photo = Image.alpha_composite(photo.convert("RGBA"), shade).convert("RGB")

img = photo
draw = ImageDraw.Draw(img, "RGBA")

accent = "#fb7185"
cream = "#fff1f3"
muted = "#e3bfc7"

font_dir = Path(r"C:\Windows\Fonts")
title_font = ImageFont.truetype(str(font_dir / "LeelaUIb.ttf"), 70)
thai_font = ImageFont.truetype(str(font_dir / "LeelawUI.ttf"), 31)
small_font = ImageFont.truetype(str(font_dir / "tahoma.ttf"), 22)
mono_font = ImageFont.truetype(str(font_dir / "consola.ttf"), 19)

# Master mark: faceted rose ribbon in a wine tile at the top right.
logo_scale = 1.45
logo_x = 1118 - 170 * logo_scale
logo_y = 77
draw.rounded_rectangle(
    [logo_x - 24, logo_y - 18, logo_x + 170 * logo_scale + 24, logo_y + 144 * logo_scale + 18],
    radius=24,
    fill=(34, 9, 19, 242),
    outline=(255, 228, 230, 72),
    width=2,
)
logo_polys = [
    ([(132, 120), (198, 66), (198, 98), (152, 136)], "#be123c"),
    ([(36, 120), (112, 172), (198, 104), (198, 136), (112, 202), (36, 148)], "#f43f5e"),
    ([(36, 120), (112, 66), (198, 136), (198, 168), (112, 96), (36, 148)], "#fb7185"),
    ([(36, 120), (68, 98), (68, 126), (36, 148)], "#ffe4e6"),
]
for points, fill in logo_polys:
    draw.polygon(
        [
            (logo_x + (x - 32) * logo_scale, logo_y + (y - 62) * logo_scale)
            for x, y in points
        ],
        fill=fill,
    )

# Accent rule and section label.
draw.rectangle([80, 78, 148, 83], fill=accent)
draw.text((80, 104), "FISHING NOTES  /  FIELD NOTES FROM JAPAN", font=mono_font, fill=accent)

# Headline.
draw.text((78, 158), "อ่านน้ำให้เป็น", font=title_font, fill=cream)
draw.text((78, 244), "แล้วปลาจะตามมา", font=title_font, fill=accent)

# Deck and topics.
draw.text(
    (82, 360),
    "บันทึกตกปลาเหยื่อปลอมจากคลิปโปรญี่ปุ่น",
    font=thai_font,
    fill=cream,
)
draw.text(
    (82, 414),
    "ซีบาส · แบส · อีจิ้ง · เท็นยะ",
    font=thai_font,
    fill=muted,
)

# Footer line.
draw.line([(82, 540), (1118, 540)], fill=(255, 241, 243, 55), width=1)
draw.text((82, 560), "suradet-ps.github.io/fishing-notes", font=small_font, fill=muted)
draw.text((1118, 560), "ภาพจากคลิปต้นฉบับ", font=small_font, fill=muted, anchor="ra")

img.save(OUT, "PNG", optimize=True)
print(f"saved {OUT} ({W}x{H})")
