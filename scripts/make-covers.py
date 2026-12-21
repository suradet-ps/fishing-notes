#!/usr/bin/env python3
"""Build the 21:9 article covers used by the home page and article headers.

The covers are made from real frames of the source videos.  Each one is
cropped to a cinematic 21:9 ratio (which also removes most broadcast
lower-thirds) and receives a light, consistent grade so stills from different
channels sit together as one editorial set.

Usage:
    python scripts/make-covers.py

Output:
    content/assets/<slug>-cover.jpg

Posts that are not listed here fall back to their first Markdown image, which
is still cropped by CSS.  `sinking-pencil` is intentionally absent: its opening
night shot is already the best cover, so the article renderer reuses it and
moves it out of the body instead.
"""

from __future__ import annotations

from pathlib import Path

from PIL import Image, ImageDraw, ImageEnhance, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "content" / "assets"

# slug -> source frame in content/assets/
COVERS: dict[str, str] = {
    "area-trout-beginner-complete-guide": "area-trout-cover-src.jpg",
    "area-trout-gravity": "area-trout-gravity-cover-src.jpg",
    "area-trout-matsumoto-basics": "area-trout-matsumoto-cover-src.jpg",
    "area-trout-spoon-swamp": "area-trout-spoon-swamp-cover-src.jpg",
    "ajing-1g-jighead-35mm-worm": "ajing-cover-src.jpg",
    "ajing-beginner-howto": "ajing-howto-cover-src.jpg",
    "10g-shore-spoon-range": "10g-cover-src.jpg",
    "bass-69cm-magnum-spoon": "bass-69cm-magnum-spoon-cover-src.jpg",
    "bass-point-strategy": "bass-point-overhang.jpg",
    "beta-minnow-hidden-hook": "beta-cover-src.jpg",
    "buttobi-spoon-shore-tuning": "buttobi-cover-src.jpg",
    "canta-shittori-maki-spoon": "canta-cover-src.jpg",
    "chuzenji-opening-day-2026": "chuzenji-opening-day-first-fish.jpg",
    "chuzenji-bottomtap-spooning": "chuzenji-bottomtap-cover-src.jpg",
    "chuzenji-tinyklash-dark-hours": "chuzenji-opening.jpg",
    "chuzenji-x9-resolution": "varivas19-lake.jpg",
    "daiwa-silver-creek-stream": "stream-cover.jpg",
    "drift-spin-slide-spoon-guide": "drift-spin-cover-src.jpg",
    "eging-basics": "eging-basics-cast.jpg",
    "eging-beginner": "eging-beginner-cast.jpg",
    "eging-casting": "eging-casting-cast.jpg",
    "fuefuki-snow-stream-minnowing": "fuefuki-cover-src.jpg",
    "genkai-otoshikomi": "genkai-opening.jpg",
    "hata-autumn-tn-strategy": "tn-autumn-cover-src.jpg",
    "hata-bakon-popper-call-up": "bakon-cover-src.jpg",
    "hata-magnum-spoon-masterclass": "hata-magnum-spoon-cover-src.jpg",
    "hata-drivil-80sf-escape-minnow": "drivil-lure.jpg",
    "hata-tygan70-compact-pencil": "tygan70-cover-src.jpg",
    "hata-vibration-secrets": "vibsec-cover-src.jpg",
    "higashiyama-area-trout-cold": "higashi-cover-src.jpg",
    "hiramoto-7-stream-items": "smith-7-items-belt.jpg",
    "hirose14-rock-shore-layers": "hirose14-rock-shore.jpg",
    "inoue-taichi-spoon-bottom-crawl": "inoue-spoon-cover-src.jpg",
    "itou-honnami-snow-river": "itou-honnami-cover-src.jpg",
    "kansai-reservoir-lake-strategy-2026": "kansai-cover-src.jpg",
    "kuma-river-ayu": "kuma-ayu-anglers.jpg",
    "laundry-net-scale-paint": "hirobo-cover-src.jpg",
    "metal-vibe-reef-azusa": "vibe-cover-src.jpg",
    "metal-vibration-day-game-guide": "ima-wade.jpg",
    "mippi-autumn-eging": "mippi-eging-cover-src.jpg",
    "murata-baitcasting": "murata-bait-overhead2.jpg",
    "murata-spinning-casting": "murata-spin-overhead.jpg",
    "night-ajing-orange-led": "night-ajing-cover-src.jpg",
    "ajing-zero-beginner-guide": "ajing-zero-cover-src.jpg",
    "ajing-range-action-pause": "ajing-range-action-pause-cover-src.jpg",
    "ajing-mt-fall-big-aji": "ajing-mt-fall-big-aji-cover-src.jpg",
    "ajing-jighead-selection-4-tips": "ajing-jighead-selection-cover-aji-src.jpg",
    "ajing-stream-river-1g": "ajing-stream-river-cover-src.jpg",
    "tilapia-topwater-ajing": "tilapia-topwater-cover-catch-src.jpg",
    "river-jighead-wacky-tilapia": "river-wacky-cover-tackle-src.jpg",
    "rintaco-1day-10-species": "rintaco-1day-cover-src.jpg",
    "hatatakuma-ehime-no-plan": "hatatakuma-ehime-cover-src.jpg",
    "namiki-6-essentials": "namiki-big-fish.jpg",
    "ono-casting-clinic": "ono-casting-crowd.jpg",
    "popper-lily-pad-pond": "popper-pond-catch.jpg",
    "real-steel-steel-upper": "onuma-catch.jpg",
    "revonik-mogot-anatomy": "mogot-opening.jpg",
    "revonik-saramoa-just-right": "saramoa-lure.jpg",
    "revonik-shindy-trembling-pause": "shindy-catch.jpg",
    "ridemarvel-switchback": "switchback-fight.jpg",
    "rivanyoro-feet-bite": "rivanyoro-catch.jpg",
    "river-mouth-ajing": "river-ajing-cover-src.jpg",
    "sai-river-autumn-trout": "sai-opening.jpg",
    "saltwater-spoon-shore": "saltwater-spoon-catch.jpg",
    "seabass-20hour-challenge": "seabass-20h-night-fish.jpg",
    "seabass-bachi-nuke": "seabass-bachi-overhead.jpg",
    "seabass-preparation": "seabass-prep-lures.jpg",
    "seabass-spoon-shallow-river": "seabass-spoon-river-catch.jpg",
    "shore-metal-vibration": "shore-vibration-cast.jpg",
    "snag-removal-azusa": "snag-cover-src.jpg",
    "spoon-five-techniques": "spoon-five-seasons.jpg",
    "spoon-paint-spray-can": "spray-cover-src.jpg",
    "surface-start-rotation": "surface-start-rotation-strike.jpg",
    "surf-basics-points-lure-control": "surf-basics-cover-src.jpg",
    "sugiyama-daigo-vertical-spooning": "sugi-bung-cover-src.jpg",
    "tenya-madai": "tenya-big-fish.jpg",
    "tilapia-popper-koz": "tilapia-koz-fight.jpg",
    "tilapia-territory-okinawa": "tilapia-tb-catch.jpg",
    "timon-rhomy-higashiyama": "rhomy-opening.jpg",
    "tomoko-sakamoto-boat-seabass": "tomoko-seabass-opening.jpg",
    "tsurihack-tada-maki-challenge": "tsurihack-sunset.jpg",
    "ueno-kanna-winter-hakosuchi": "hakosuchi-biha.jpg",
    "vibration-spring-summer": "vibration-ono-lineup.jpg",
    "yamaki-bass-spoon": "yamaki-bass-spoon-cover-src.jpg",
    "yamaken-river-spoon-basics": "yamaken-spoon-cover-src.jpg",
    "zamami-slj-tenya": "zamami-gt.jpg",
}


# Frames with a channel bug or title card on the left can trim it away before
# the cinematic crop. The value is the fraction removed from the left edge.
LEFT_CROP: dict[str, float] = {
    "daiwa-silver-creek-stream": 0.06,
    "hatatakuma-ehime-no-plan": 0.15,
    "hata-drivil-80sf-escape-minnow": 0.06,
    "murata-baitcasting": 0.22,
    "murata-spinning-casting": 0.22,
    "timon-rhomy-higashiyama": 0.06,
}

# Some stills need the cinematic crop nudged upward to clear a lower-third
# caption without cutting the subject. The value shifts the crop window.
TOP_OFFSET: dict[str, int] = {
    "area-trout-beginner-complete-guide": 45,
    "ajing-1g-jighead-35mm-worm": -116,
    "10g-shore-spoon-range": 84,
    "area-trout-matsumoto-basics": -30,
    "beta-minnow-hidden-hook": -116,
    "buttobi-spoon-shore-tuning": 12,
    "chuzenji-x9-resolution": -23,
    "genkai-otoshikomi": -33,
    "hata-drivil-80sf-escape-minnow": -20,
    "hata-magnum-spoon-masterclass": 45,
    "higashiyama-area-trout-cold": -116,
    "hiramoto-7-stream-items": 40,
    "inoue-taichi-spoon-bottom-crawl": 84,
    "laundry-net-scale-paint": 24,
    "metal-vibe-reef-azusa": -56,
    "night-ajing-orange-led": 12,
    "ajing-zero-beginner-guide": 0,
    "ajing-beginner-howto": -116,
    "ajing-range-action-pause": -100,
    "ajing-mt-fall-big-aji": 0,
    "ajing-stream-river-1g": 0,
    "revonik-saramoa-just-right": 98,
    "rivanyoro-feet-bite": -34,
    "river-mouth-ajing": 45,
    "rintaco-1day-10-species": -6,
    "hatatakuma-ehime-no-plan": 30,
    "snag-removal-azusa": -76,
    "spoon-paint-spray-can": -116,
    "ueno-kanna-winter-hakosuchi": -55,
    "yamaki-bass-spoon": -13,
    "zamami-slj-tenya": -33,
}


def grade(image: Image.Image) -> Image.Image:
    """A restrained, shared grade: slightly muted, gently contrasty."""
    image = ImageEnhance.Color(image).enhance(0.92)
    image = ImageEnhance.Contrast(image).enhance(1.06)
    image = ImageEnhance.Brightness(image).enhance(0.98)

    width, height = image.size
    mask = Image.new("L", (width, height), 0)
    draw = ImageDraw.Draw(mask)
    draw.ellipse(
        [-width * 0.15, -height * 0.2, width * 1.15, height * 1.2],
        fill=255,
    )
    mask = mask.filter(ImageFilter.GaussianBlur(width * 0.08))
    vignette = Image.new("RGB", (width, height), (4, 12, 14))
    return Image.composite(image, vignette, mask)


def main() -> None:
    for slug, source_name in COVERS.items():
        source = ASSETS / source_name
        if not source.is_file():
            raise SystemExit(f"missing source frame: {source}")

        image = Image.open(source).convert("RGB")
        left = round(image.width * LEFT_CROP.get(slug, 0.0))
        if left:
            image = image.crop((left, 0, image.width, image.height))
        # 21:9, full width. The small top offset trims channel bugs and keeps
        # the subject from sitting against the very top edge.
        height = round(image.width * 9 / 21)
        top = max(
            0,
            (image.height - height) // 2 - 12 + TOP_OFFSET.get(slug, 0),
        )
        image = image.crop((0, top, image.width, top + height))
        image = grade(image)

        out = ASSETS / f"{slug}-cover.jpg"
        image.save(out, quality=88, optimize=True)
        print(f"{out.relative_to(ROOT)}  {image.width}x{image.height}")


if __name__ == "__main__":
    main()
