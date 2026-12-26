from __future__ import annotations
from pathlib import Path
from PIL import Image, ImageDraw


def create_reference_image(path: Path) -> None:
    image = Image.new("RGB", (640, 360), "#f4f7fb")
    draw = ImageDraw.Draw(image)
    draw.rectangle((24, 24, 616, 336), fill="#ffffff", outline="#183b66", width=4)
    draw.rectangle((56, 72, 224, 240), fill="#176b87")
    draw.ellipse((288, 72, 456, 240), fill="#f0b429")
    draw.line((56, 288, 584, 288), fill="#d64550", width=8)
    path.parent.mkdir(parents=True, exist_ok=True)
    image.save(path, format="PNG", optimize=False)
