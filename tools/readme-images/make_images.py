"""Turns the pictures from capture.mjs into the images of the main README."""
import json
import shutil
import sys
from collections import Counter
from math import isqrt
from pathlib import Path

from PIL import Image, ImageChops

frames = Path(sys.argv[1] if len(sys.argv) > 1 else "frames")
assets = Path(__file__).resolve().parents[2] / "docs" / "assets"


def gif(name: str, width: int) -> None:
    pictures, times = [], []
    for file, ms in json.loads((frames / name / "times.json").read_text()):
        picture = Image.open(frames / name / file).convert("RGB")
        picture = picture.resize((width, round(picture.height * width / picture.width)), Image.LANCZOS)
        if pictures and ImageChops.difference(pictures[-1], picture).getbbox() is None:
            times[-1] += ms
        else:
            pictures.append(picture)
            times.append(ms)
    # One palette for all, made from pictures spread over the whole recording, so colours don't flicker.
    # The square root keeps the colours of small things, such as an icon, from being swallowed by the background.
    seen = Counter()
    for picture in pictures[:: max(1, len(pictures) // 20)]:
        for count, colour in picture.getcolors(picture.width * picture.height):
            seen[colour] += count
    dots = [colour for colour, count in seen.items() if count > 20 for _ in range(isqrt(count))]
    sheet = Image.new("RGB", (len(dots), 1))
    sheet.putdata(dots)
    palette = sheet.quantize(255, method=Image.Quantize.MEDIANCUT)
    ready = [p.quantize(palette=palette, dither=Image.Dither.NONE) for p in pictures]
    target = assets / f"{name}.gif"
    ready[0].save(target, save_all=True, append_images=ready[1:], duration=times, loop=0, optimize=False, disposal=1)
    print(target.name, len(ready), "frames", sum(times) / 1000, "s", target.stat().st_size // 1024, "KB")


for name, width in (("pc", 900), ("phone", 800)):
    if (frames / name / "times.json").exists():
        gif(name, width)
for picture in (frames / "themes").glob("*.png"):
    shutil.copy(picture, assets / f"theme-{picture.name}")
    print(f"theme-{picture.name}", picture.stat().st_size // 1024, "KB")
