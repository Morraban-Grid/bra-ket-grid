#!/usr/bin/env python3
"""Regenerate the README images from real runs of the release binary.

Charts are written by the simulator itself. Terminal images are the program's
standard output drawn with Pillow. Requires Pillow and DejaVu Sans Mono.
"""

import subprocess
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
BINARY = ROOT / "target" / "release" / "bra-ket-grid"
FONT_DIR = Path("/usr/share/fonts/truetype/dejavu")


def simulate(args):
    done = subprocess.run(
        [BINARY, *args], cwd=ROOT, check=True, capture_output=True, text=True
    )
    return done.stdout


def terminal(name, args):
    command = "$ bra-ket-grid " + " ".join(a for a in args)
    lines = [command, "", *simulate(args).rstrip().split("\n")]
    font = ImageFont.truetype(str(FONT_DIR / "DejaVuSansMono.ttf"), 15)
    bold = ImageFont.truetype(str(FONT_DIR / "DejaVuSansMono-Bold.ttf"), 15)
    pad, header, step = 20, 36, 20
    width = int(max(font.getlength(line) for line in lines)) + 2 * pad
    height = header + step * len(lines) + pad
    image = Image.new("RGB", (width, height), "#16181d")
    draw = ImageDraw.Draw(image)
    draw.rectangle([0, 0, width, header - 8], fill="#24272e")
    for i, color in enumerate(["#ff5f57", "#febc2e", "#28c840"]):
        draw.ellipse([14 + i * 20, 8, 26 + i * 20, 20], fill=color)
    for i, line in enumerate(lines):
        draw.text(
            (pad, header + i * step),
            line,
            font=bold if i == 0 else font,
            fill="#7ee787" if i == 0 else "#e6e6e6",
        )
    image.save(ASSETS / f"{name}.png", optimize=True)


def main():
    subprocess.run(["cargo", "build", "--release"], cwd=ROOT, check=True)
    ASSETS.mkdir(exist_ok=True)
    noise = ["--noise", "depolarizing:0.02", "--noise", "amplitude_damping:0.01"]
    terminal(
        "terminal-ghz",
        ["run", "circuits/ghz.qc", *noise, "--readout", "0.01", "--seed", "42"],
    )
    terminal(
        "terminal-grover",
        ["run", "circuits/grover.qc", "--noise", "depolarizing:0.01", "--seed", "7"],
    )
    simulate(
        ["run", "circuits/ghz.qc", *noise, "--readout", "0.01", "--svg", "assets"]
    )
    simulate(["sweep", "circuits/ghz.qc", "--svg", "assets/sweep.svg"])


if __name__ == "__main__":
    main()
