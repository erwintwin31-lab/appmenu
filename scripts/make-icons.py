#!/usr/bin/env python3
"""App icon for the native app: same logo as before (scripts/make-assets.ps1).

Writes native/assets/appmenu.svg, appmenu-<size>.png and appmenu.ico.
Run once after changing the logo; the results are committed."""
from pathlib import Path
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parent.parent / "native" / "assets"
BG, ACC = (27, 34, 44, 255), (96, 205, 255, 255)

SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 28 28">
<rect width="28" height="28" rx="6.16" fill="#1b222c"/>
<g stroke="#60cdff" stroke-width="1.5" stroke-linecap="round" fill="none">
<rect x="5" y="5" width="8" height="8" rx="2.2" fill="#60cdff" stroke="none"/>
<rect x="15" y="5" width="8" height="8" rx="2.2"/>
<rect x="5" y="15" width="8" height="8" rx="2.2"/>
<path d="M15 19h8M19 15v8"/>
</g>
</svg>
"""


def logo(size: int) -> Image.Image:
    s = size * 4  # draw large, scale down for smooth edges
    u = s / 28
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((0, 0, s - 1, s - 1), radius=s * 0.22, fill=BG)
    w = max(1, round(1.5 * u))
    box = lambda x, y: (x * u, y * u, (x + 8) * u, (y + 8) * u)
    d.rounded_rectangle(box(5, 5), radius=2.2 * u, fill=ACC)
    d.rounded_rectangle(box(15, 5), radius=2.2 * u, outline=ACC, width=w)
    d.rounded_rectangle(box(5, 15), radius=2.2 * u, outline=ACC, width=w)
    d.line((15 * u, 19 * u, 23 * u, 19 * u), fill=ACC, width=w)
    d.line((19 * u, 15 * u, 19 * u, 23 * u), fill=ACC, width=w)
    for x, y in ((15, 19), (23, 19), (19, 15), (19, 23)):  # round caps
        r = w / 2
        d.ellipse((x * u - r, y * u - r, x * u + r, y * u + r), fill=ACC)
    return img.resize((size, size), Image.LANCZOS)


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "appmenu.svg").write_text(SVG, encoding="utf-8")
    for size in (32, 64, 128, 256, 512):
        logo(size).save(OUT / f"appmenu-{size}.png", optimize=True)
    logo(256).save(OUT / "appmenu.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    print("icons written to", OUT)


if __name__ == "__main__":
    main()
