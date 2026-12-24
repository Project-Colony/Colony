#!/usr/bin/env python3
"""Draws the Colony mark: a world, the crescents of light on its rings, and the gold
domes that sit on them.

    assets/brand/draw.py path/to/Project-Colony-Resources

Writes the SVG files next to this script, the two logos of the README into png/ and
the application icon into ../icons/. Needs fontTools, rsvg-convert and ImageMagick.
The wordmark is drawn as outlines.
"""

import json
import math
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
NIGHT, SAND, DUSK, INK = "#0B0D14", "#DCC4B2", "#6B5A57", "#14161F"
GOLD = "#E8AC3F"
# The world, its sea, land and clouds, in the light and in the night.
DAY, NIGHT_SIDE = ("#9ADAEE", "#D9C08E", "#FFFFFF"), ("#14304A", "#3D4038", "#3C6280")

# Each ring: half axes, turn, where it starts and stops in degrees, its width at the
# thickest point, and where that point is between the two ends.
RINGS = [
    (104, 88, -24, 128, 392, 13, 0.45, "sand"),
    (85, 70, 28, -62, 168, 10, 0.46, "dusk"),
    (60, 50, -14, 84, 300, 8, 0.50, "sand"),
]
# The domes: which ring they are on, where, in degrees, and their size.
DOMES = [(0, 206, 5), (0, 228, 8), (0, 250, 5), (1, 36, 4), (1, 61, 6.2), (1, 86, 4)]
WORLD = 38
# Below 64 pixels thin ends vanish: fewer and thicker crescents, a larger world.
SMALL = [
    (106, 92, -24, 128, 392, 24, 0.45, "sand"),
    (76, 64, 28, -56, 168, 16, 0.50, "dusk"),
]
SMALL_DOMES = [(0, 226, 15)]
SMALL_WORLD = 45
# The ground of the planet on the organisation page, seen from the same side, as flat
# shapes for a world of radius 1000.
GROUND = json.loads((HERE / "world.json").read_text())


def ring(rx, ry, turn, start, stop, width, peak, fill, nodes=14):
    """A crescent along an ellipse, thick at `peak` and closed to a point at both ends."""
    cos, sin = math.cos(math.radians(turn)), math.sin(math.radians(turn))

    def edge(u, side):
        t = math.radians(start + (stop - start) * u)
        nx, ny = ry * math.cos(t), rx * math.sin(t)
        k = u / peak if u < peak else (1 - u) / (1 - peak)
        half = side * width / 2 * max(0.0, math.sin(k * math.pi / 2)) ** 0.8 / math.hypot(nx, ny)
        x, y = rx * math.cos(t) + nx * half, ry * math.sin(t) + ny * half
        return 128 + x * cos - y * sin, 128 + x * sin + y * cos

    def curve(side, us):
        """Cubic segments through the edge, with its own slope at every node."""
        out, step = [], (us[1] - us[0]) / 3
        slope = lambda u: [(a - b) / (2e-4) for a, b in zip(edge(min(1, u + 1e-4), side), edge(max(0, u - 1e-4), side))]
        for a, b in zip(us, us[1:]):
            (x0, y0), (x1, y1), (p, q), (r, s) = edge(a, side), edge(b, side), slope(a), slope(b)
            out.append(f"C{x0 + p * step:.2f} {y0 + q * step:.2f} {x1 - r * step:.2f} {y1 - s * step:.2f} {x1:.2f} {y1:.2f}")
        return "".join(out)

    us = [0.002 + 0.996 * i / nodes for i in range(nodes + 1)]
    x, y = edge(us[0], 1)
    x1, y1 = edge(us[-1], -1)
    return f'<path fill="{fill}" d="M{x:.2f} {y:.2f}{curve(1, us)}L{x1:.2f} {y1:.2f}{curve(-1, us[::-1])}Z"/>'


def on_ring(ring_, degrees):
    rx, ry, turn = ring_[:3]
    c, s, t = math.cos(math.radians(turn)), math.sin(math.radians(turn)), math.radians(degrees)
    x, y = rx * math.cos(t), ry * math.sin(t)
    return 128 + x * c - y * s, 128 + x * s + y * c


def dome(ring_, degrees, size, fill):
    x, y = on_ring(ring_, degrees)
    return f'<circle cx="{x:.2f}" cy="{y:.2f}" r="{size}" fill="{fill}"/>'


def world(r, day, night, detail=True):
    """The planet, and the part of it that is in the light: half a circle, cut by a wider
    one."""
    c, s = math.cos(math.radians(-35)), math.sin(math.radians(-35))
    x0, y0, x1, y1 = 128 + r * s, 128 - r * c, 128 - r * s, 128 + r * c
    lit = f"M{x0:.2f} {y0:.2f}A{r} {r} 0 0 1 {x1:.2f} {y1:.2f}A{r / 0.62:.2f} {r / 0.62:.2f} 0 0 0 {x0:.2f} {y0:.2f}Z"

    def ground(tones):
        if not detail:
            return ""
        return f'<g transform="translate(128 128) scale({r / 1000})"><path fill-rule="evenodd" fill="{tones[1]}" d="{GROUND["land"]}"/><path fill-rule="evenodd" fill="{tones[2]}" d="{GROUND["clouds"]}"/></g>'

    clips = f'<clipPath id="world"><circle cx="128" cy="128" r="{r}"/></clipPath><clipPath id="day"><path d="{lit}"/></clipPath>' if detail else ""
    dark = f'<g{" clip-path=\'url(#world)\'" if detail else ""}><circle cx="128" cy="128" r="{r}" fill="{night[0]}"/>{ground(night)}</g>' if night else ""
    return f'{clips}{dark}<g{" clip-path=\'url(#day)\'" if detail else ""}><path fill="{day[0]}" d="{lit}"/>{ground(day)}</g>'


def mark(small=False, sand=SAND, dusk=DUSK, gold=GOLD, day=DAY, night=NIGHT_SIDE, detail=True):
    tones, rings = {"sand": sand, "dusk": dusk}, SMALL if small else RINGS
    return (
        "".join(ring(*r[:7], tones[r[7]]) for r in rings)
        + "".join(dome(rings[i], a, size, gold) for i, a, size in (SMALL_DOMES if small else DOMES) if gold)
        + world(SMALL_WORLD if small else WORLD, day, night, detail and not small)
    )


def svg(body, width=256, height=256):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}"><title>Colony</title>{body}</svg>\n'


def tile(body):
    return f'<rect width="256" height="256" rx="56" fill="{NIGHT}"/>{body}'


if __name__ == "__main__":
    from fontTools.pens.svgPathPen import SVGPathPen
    from fontTools.pens.transformPen import TransformPen
    from fontTools.ttLib import TTFont

    font = TTFont(pathlib.Path(sys.argv[1]) / "crates/colony-ui/assets/fonts/JetBrainsMonoNerdFont/JetBrainsMonoNerdFont-Bold.ttf")
    glyphs, cmap = font.getGlyphSet(), font.getBestCmap()

    def word(text, x, y, size, fill):
        pen, k = SVGPathPen(glyphs, ntos=lambda v: f"{v:.2f}"), size / font["head"].unitsPerEm
        for c in text:
            glyphs[cmap[ord(c)]].draw(TransformPen(pen, (k, 0, 0, -k, x, y)))
            x += glyphs[cmap[ord(c)]].width * k
        return f'<path fill="{fill}" d="{pen.getCommands()}"/>'

    light = dict(sand="#8A6A55", dusk="#C9B6A8", gold="#D9971E", day=("#6FBEDB", "#C9AC74", "#FFFFFF"), night=("#1B3C5A", "#4A4C40", "#4A7393"))
    white = dict(sand="#FFFFFF", dusk="#FFFFFF", gold=None, day=("#FFFFFF",) * 3, night=None, detail=False)
    files = {
        "colony-icon": svg(tile(mark())), "colony-icon-small": svg(tile(mark(True))),
        "colony-mark": svg(mark()), "colony-mark-light": svg(mark(**light)),
        "colony-mark-mono": svg(mark(**white)),
        "colony-logo": svg(f'<g transform="translate(0 0)">{mark()}</g>' + word("Colony", 288, 164, 112, "#F1E6D6"), 712, 256),
        "colony-logo-light": svg(mark(**light) + word("Colony", 288, 164, 112, INK), 712, 256),
    }
    (HERE / "png").mkdir(exist_ok=True)
    for name, text in files.items():
        (HERE / f"{name}.svg").write_text(text)
    icons = HERE.parent / "icons"

    def png(name, out, width):
        subprocess.run(["rsvg-convert", "-w", str(width), HERE / f"{name}.svg", "-o", out], check=True)

    png("colony-logo", HERE / "png/colony-logo-512.png", 512)
    png("colony-logo-light", HERE / "png/colony-logo-light-1024.png", 1024)
    png("colony-icon", icons / "icon.png", 256)
    with tempfile.TemporaryDirectory() as folder:
        sizes = [pathlib.Path(folder) / f"{size}.png" for size in (16, 24, 32, 48, 64, 128, 256)]
        for out in sizes:
            png("colony-icon-small" if int(out.stem) < 64 else "colony-icon", out, out.stem)
        subprocess.run(["magick", *sizes, icons / "icon.ico"], check=True)
