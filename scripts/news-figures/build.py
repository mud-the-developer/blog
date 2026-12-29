#!/usr/bin/env python3
"""Draw the parts used by the daily news picks and write templates/news_figures.svg.

    python3 scripts/news-figures/build.py           # write the sprite
    python3 scripts/news-figures/build.py --check   # fail when the sprite is out of date

Every part is built from a few solids in one isometric projection, lit from the upper left. x runs
down to the right, y down to the left and z up. A part is measured, then centred and scaled to fill
its symbol. Fixed colours are attributes; `nf-mark` and `nf-mark-line` take the page's mark
colour and `nf-fine` marks detail that the page hides when a part is drawn small.
"""
import math
import sys
from collections.abc import Callable, Iterable
from pathlib import Path

OUTPUT = Path(__file__).resolve().parents[2] / "templates/news_figures.svg"
HALF = 56
MARGIN = 2
COS, SIN = math.cos(math.radians(30)), 0.5
TURNS = range(2, 9)  # Where a wall turns from the lit to the shaded side, in tenths of its width.
Point = tuple[float, float]


def stroke(colour: str, width: float) -> str:
    return f'fill="none" stroke="{colour}" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round"'


def fill(paint: str, line: str = "") -> str:
    return f'fill="{paint}"' + (f' stroke="{line}" stroke-width=".6"' if line else "")


def mark_line(width: float) -> str:
    return f'class="nf-mark-line" stroke-width="{width}"'


CONTOUR = "#9aa2a9"
STYLES = {
    # Bodies: matte ceramic, metal, glass, circuit board.
    "top": fill("url(#nf-top)", CONTOUR),
    "front": fill("url(#nf-front)", CONTOUR),
    "back": fill("#c3c9ce", CONTOUR),
    "side": fill("#c3c9ce"),
    "clay": fill("url(#nf-clay)", CONTOUR),
    "ball": fill("url(#nf-ball)", CONTOUR),
    "metal": fill("url(#nf-metal)", CONTOUR),
    "glass": fill("url(#nf-glass)", "#8ea9bd"),
    "screen": fill("url(#nf-screen)", "#8ea9bd"),
    "lens": fill("url(#nf-lens)"),
    "board": fill("#dfe8ec", CONTOUR),
    "gold": fill("#c9b68e"),
    # Flat marks printed on a body.
    "mark": 'class="nf-mark"',
    "dark": fill("#2f363e"),
    "tyre": fill("#3a4149"),
    "die": fill("#59636d"),
    "bay": fill("#c4cacf"),
    "patch": fill("#bfc6cb"),
    "pale": fill("#d0d9df"),
    "soft": fill("#93adc1"),
    "window": fill("#5d7590"),
    "eye": fill("#a9c3fb"),
    "glint": fill("#fff"),
    "code": fill("#aab4be"),
    "comment": fill("#69747f"),
    "rotor": 'fill="#a9c3d5" fill-opacity=".45"',
    # Lines.
    "edge": 'class="nf-fine" ' + stroke("#fff", 1),
    "hair": 'class="nf-fine" ' + stroke("#868e95", 0.9),
    "key": 'class="nf-fine" ' + fill("#cbd1d6"),
    "pin": 'class="nf-fine" ' + fill("#b7a27a"),
    "trace": 'class="nf-fine" ' + stroke("#fff", 1.3),
    "groove": stroke("#bdc4c9", 0.9),
    "ink": stroke("#8f979e", 2),
    "tick": stroke("#868e95", 2),
    "fan": stroke("#868e95", 2.6),
    "blade": stroke("#f7f7f6", 3),
    "arm": stroke("#bcc3c8", 6),
    "leg": stroke("#cfd4d8", 3.2),
    "brace": stroke("#a1a9af", 1.6),
    "road": stroke("#b9c1c7", 4),
    "hand": stroke("#2f363e", 3.4),
    "shackle": stroke("#8a9198", 9),
    "shine": stroke("#eeece6", 4.2),
    "mark-line": mark_line(3.4),
    "mark-thick": mark_line(5),
}
# Strokes reach past their path by half their width.
REACH = {"arm": 3, "shackle": 4.5}


def number(value: float) -> str:
    text = f"{value:.1f}".removesuffix(".0")
    return "0" if text == "-0" else text


def project(x: float, y: float, z: float) -> Point:
    return (x - y) * COS, (x + y) * SIN - z


def circle(cx: float, cy: float, radius: float, count: int = 0) -> list[Point]:
    count = count or max(10, min(32, round(radius * 1.3) + 8))
    turn = 2 * math.pi / count
    return [(cx + radius * math.cos(i * turn), cy + radius * math.sin(i * turn)) for i in range(count)]


def rounded(x0: float, y0: float, x1: float, y1: float, radius: float) -> list[Point]:
    radius = min(radius, (x1 - x0) / 2, (y1 - y0) / 2)
    if radius <= 0:
        return [(x1, y0), (x1, y1), (x0, y1), (x0, y0)]
    steps = 2 if radius < 2.5 else 3 if radius < 5 else 5 if radius < 15 else 9
    corners = ((x1 - radius, y0 + radius), (x1 - radius, y1 - radius), (x0 + radius, y1 - radius), (x0 + radius, y0 + radius))
    points = []
    for corner, (cx, cy) in enumerate(corners):
        for step in range(steps + 1):
            angle = math.pi / 2 * (corner - 1 + step / steps)
            points.append((cx + radius * math.cos(angle), cy + radius * math.sin(angle)))
    return points


def hull(points: Iterable[Point]) -> list[Point]:
    """Convex outline, by Andrew's monotone chain."""
    ordered = sorted(set(points))

    def half(run: list[Point]) -> list[Point]:
        out: list[Point] = []
        for px, py in run:
            while len(out) > 1:
                (ax, ay), (bx, by) = out[-2:]
                if (bx - ax) * (py - ay) - (by - ay) * (px - ax) > 0:
                    break
                out.pop()
            out.append((px, py))
        return out[:-1]

    return half(ordered) + half(ordered[::-1])


class Part:
    """Collects the shapes of one part, back to front."""

    def __init__(self, scale: float = 1, dx: float = 0, dy: float = 0) -> None:
        self.shapes: list[tuple[str, str]] = []
        self.scale, self.dx, self.dy = scale, dx, dy
        self.left = self.top = math.inf
        self.right = self.bottom = -math.inf

    def path(self, points: Iterable[Point], closed: bool = True, reach: float = 0) -> str:
        placed = [(x * self.scale + self.dx, y * self.scale + self.dy) for x, y in points]
        for x, y in placed:
            self.left, self.right = min(self.left, x - reach), max(self.right, x + reach)
            self.top, self.bottom = min(self.top, y - reach), max(self.bottom, y + reach)
        return "M" + "L".join(f"{number(x)} {number(y)}" for x, y in placed) + ("Z" if closed else "")

    def fitted(self) -> "Part":
        """An empty part whose placement makes a second drawing of the same shapes fill the symbol."""
        width, height = self.right - self.left, self.bottom - self.top
        # Compact parts look larger than long ones, so their area is limited as well.
        scale = min(2 * (HALF - MARGIN) / max(width, height), 88 / math.sqrt(width * height))
        return Part(scale, -scale * (self.left + self.right) / 2, -scale * (self.top + self.bottom) / 2)

    def add(self, style: str, points: Iterable[Point], closed: bool = True) -> None:
        self.raw(STYLES[style], self.path(points, closed, REACH.get(style, 0)))

    def raw(self, attributes: str, path: str) -> None:
        # One element for a run of equal flat marks. A gradient spans its own shape, so those stay apart.
        if self.shapes and self.shapes[-1][0] == attributes and "url(" not in attributes and "opacity" not in attributes:
            path = self.shapes.pop()[1] + path
        self.shapes.append((attributes, path))

    # Marks on a plane. "x" faces right, "y" faces left and "z" faces up; `at` is the plane's position.
    def on(self, plane: str, at: float, points: Iterable[Point]) -> list[Point]:
        place = {"x": lambda a, b: (at, a, b), "y": lambda a, b: (a, at, b), "z": lambda a, b: (a, b, at)}[plane]
        return [project(*place(a, b)) for a, b in points]

    def rect(self, style: str, plane: str, at: float, a0: float, b0: float, a1: float, b1: float, radius: float = 0) -> None:
        self.add(style, self.on(plane, at, rounded(a0, b0, a1, b1, radius)))

    def dot(self, style: str, plane: str, at: float, a: float, b: float, radius: float) -> None:
        self.add(style, self.on(plane, at, circle(a, b, radius)))

    def line(self, style: str, plane: str, at: float, *points: Point) -> None:
        self.add(style, self.on(plane, at, points), closed=False)

    def beam(self, style: str, *points: tuple[float, float, float]) -> None:
        self.add(style, [project(*point) for point in points], closed=False)

    # Solids.
    def slab(self, x0: float, y0: float, z0: float, width: float, depth: float, height: float, radius: float = 4,
             top: str = "top", wall: str = "wall") -> None:
        """A box with rounded upright edges. `wall` names the gradient family of its sides."""
        plan = rounded(x0, y0, x0 + width, y0 + depth, radius)
        upper = [project(x, y, z0 + height) for x, y in plan]
        lower = [project(x, y, z0) for x, y in plan]
        left = min(range(len(plan)), key=lambda i: upper[i][0])
        right = max(range(len(plan)), key=lambda i: upper[i][0])
        front = [(right + i) % len(plan) for i in range((left - right) % len(plan) + 1)]
        side = [upper[i] for i in front] + [lower[i] for i in reversed(front)]
        turn = "round" if radius * 2 >= min(width, depth) else min(max(round(10 * width / (width + depth)), TURNS[0]), TURNS[-1])
        if wall == "mark":
            self.add("mark", side)
            self.raw(fill(f"url(#nf-dim-{turn})"), self.path(side))
        else:
            self.raw(fill(f"url(#nf-{wall}-{turn})", CONTOUR), self.path(side))
        self.add(top, upper)
        if top == "mark":
            self.raw('fill="#fff" fill-opacity=".28"', self.path(upper))
        else:
            self.add("edge", [upper[i] for i in front], closed=False)

    def cylinder(self, x: float, y: float, z: float, radius: float, height: float, top: str = "top", wall: str = "wall") -> None:
        self.slab(x - radius, y - radius, z, 2 * radius, 2 * radius, height, radius, top, wall)

    def panel(self, x0: float, y0: float, z0: float, width: float, depth: float, height: float, radius: float = 4,
              face: str = "front") -> None:
        """An upright board whose broad face looks to the left. Its corners are rounded in the face."""
        self.extrude(rounded(x0, z0, x0 + width, z0 + height, radius), y0, y0 + depth, face)

    def extrude(self, outline: list[Point], back: float, front: float, face: str = "front", plane: str = "y") -> None:
        near = self.on(plane, front, outline)
        self.add("back", hull(near + self.on(plane, back, outline)))
        self.add(face, near)
        self.add("edge", near)

    def sphere(self, x: float, y: float, radius: float, style: str = "ball") -> None:
        self.add(style, circle(x, y, radius, 32))

    def shadow(self, x: float, y: float, radius: float) -> None:
        """Contact shading on the ground. Call it first."""
        x, y, radius = x * self.scale + self.dx, y * self.scale + self.dy, radius * self.scale
        across, down = number(radius), number(radius / 2)
        self.raw(fill("url(#nf-floor)"), (
            f"M{number(x - radius)} {number(y)}a{across} {down} 0 1 0 {number(2 * radius)} 0a{across} {down} 0 1 0 {number(-2 * radius)} 0"
        ))

    def markup(self) -> str:
        return "".join(f'<path {attributes} d="{path}"/>' for attributes, path in self.shapes)


# --- radio and devices --------------------------------------------------------


def antenna(p: Part) -> None:
    p.shadow(4, 45, 30)
    p.cylinder(6, -10, -50, 4, 58, wall="metal")
    p.panel(-30, -6, -26, 60, 11, 74, 6)
    for column in range(4):
        for row in range(5):
            x, z = -24 + column * 12.6, -20.5 + row * 13.2
            p.rect("mark" if column in (1, 2) and 1 <= row <= 3 else "patch", "y", 5, x, z, x + 9.4, z + 9.4, 2)


def tower(p: Part) -> None:
    p.shadow(0, 47, 46)
    p.slab(-21, -21, -53, 42, 42, 6, 5)
    levels = (-47, -23, -3, 13, 26)
    corners = ((-14, 14), (14, 14), (14, -14))

    def taper(z: float) -> float:
        return 1 - (z + 47) / 100 * 0.85

    for (ax, ay), (bx, by) in zip(corners, corners[1:]):
        for low, high in zip(levels, levels[1:]):
            k, m = taper(low), taper(high)
            p.beam("brace", (ax * k, ay * k, low), (bx * m, by * m, high))
            p.beam("brace", (bx * k, by * k, low), (ax * m, ay * m, high))
            p.beam("brace", (ax * m, ay * m, high), (bx * m, by * m, high))
    for x, y in corners:
        p.beam("leg", (x, y, -47), (x * taper(30), y * taper(30), 30))
    p.cylinder(0, 0, 24, 12, 4)
    p.cylinder(0, 0, 28, 2.4, 25, wall="metal")
    for x in (-20, 7):
        p.panel(x, 4, 26, 12, 5, 26, 2.5)
        p.rect("mark", "y", 9, x + 3, 30, x + 9, 48, 1.5)


def satellite(p: Part) -> None:
    p.shadow(0, 46, 34)
    for x0, x1 in ((-50, -16), (16, 50)):
        if x0 > 0:
            p.slab(-12, -12, -10, 24, 24, 24, 4)
            p.dot("metal", "y", 12, 0, 1, 7.5)
            p.dot("mark", "y", 12, 0, 1, 3)
            p.cylinder(0, 0, 14, 8, 3, "metal", "metal")
        p.beam("arm", (x0 - 4 if x0 > 0 else x1, 0, 3), (x0 if x0 > 0 else x1 + 4, 0, 3))
        p.slab(x0, -13, 2, x1 - x0, 26, 2, 1, "mark", "mark")
        for step in range(1, 4):
            x = x0 + (x1 - x0) * step / 4
            p.line("trace", "z", 4, (x, -13), (x, 13))
        p.line("trace", "z", 4, (x0, 0), (x1, 0))


def router(p: Part) -> None:
    p.shadow(0, 26, 58)
    for x in (-24, 0, 24):
        p.panel(x - 3, -24, -12, 6, 4, 48, 2.6)
        p.dot("mark", "y", -20, x, 31, 1.8)
    p.slab(-38, -24, -26, 76, 46, 15, 9)
    p.rect("groove", "z", -11, -25, -12, 25, 11, 5)
    for index in range(5):
        p.dot("mark" if index < 3 else "patch", "y", 22, -21 + index * 9, -18.5, 2.3)
    for index in range(4):
        p.line("hair", "x", 38, (-12 + index * 7, -22), (-12 + index * 7, -15))


def phone(p: Part) -> None:
    p.shadow(3, 46, 32)
    p.panel(-23, -4, -44, 46, 7, 92, 9)
    p.rect("screen", "y", 3, -19.4, -40.4, 19.4, 44.4, 6)
    p.rect("dark", "y", 3, -6, 38, 6, 41, 1.4)
    p.rect("mark", "y", 3, -14, -34, 14, -10, 4)
    p.rect("soft", "y", 3, -14, -2.5, 14, 1.8, 2)
    p.rect("soft", "y", 3, -14, 7.5, 6, 11.8, 2)
    p.rect("pale", "y", 3, -14, 18, 9, 31, 3)


def laptop(p: Part) -> None:
    p.shadow(-2, 26, 58)
    p.panel(-36, -30, -14, 72, 5, 54, 5)
    p.rect("screen", "y", -25, -32.4, -8, 32.4, 36.4, 2)
    p.rect("mark", "y", -25, -28, 22, -6, 32, 2)
    p.rect("pale", "y", -25, 0, 22, 28, 32, 2)
    for z, width in ((15, 40), (8, 50), (1, 30)):
        p.rect("soft", "y", -25, -28, z, -28 + width, z + 3.2, 1.4)
    p.slab(-36, -25, -22, 72, 48, 6, 5)
    for row in range(4):
        for column in range(9):
            x, y = -30.5 + column * 6.9, -20 + row * 5.8
            p.rect("key", "z", -16, x, y, x + 5.4, y + 4.3, 0.8)
    p.rect("groove", "z", -16, -11, 7, 11, 18, 2)


def car(p: Part) -> None:
    p.shadow(2, 26, 60)
    p.slab(-43, -18, -20, 86, 36, 17, 11)
    p.slab(-25, -15, -3, 49, 30, 15, 9)
    p.rect("window", "y", 15, -18, -1, -1.5, 9, 2)
    p.rect("window", "y", 15, 1.5, -1, 16.5, 9, 2)
    p.rect("window", "x", 24, -9, -1, 9, 9, 2)
    for x in (-24, 25):
        p.dot("tyre", "y", 18.2, x, -19, 9.5)
        p.dot("metal", "y", 18.4, x, -19, 5)
    for y in (-12, 5):
        p.rect("mark", "x", 43, y, -12, y + 7, -7.5, 1.5)
    p.slab(-6, -5, 12, 10, 10, 5, 4)
    p.dot("mark", "z", 17, -1, 0, 2.6)


def drone(p: Part) -> None:
    p.shadow(0, 40, 40)
    spots = ((-25, -25), (25, -25), (-25, 25), (25, 25))
    for x, y in spots[:3]:
        p.beam("arm", (x * 0.4, y * 0.4, 4), (x, y, 4))
    p.slab(-15, -15, -5, 30, 30, 15, 9)
    p.beam("arm", (14, 14, 4), (25, 25, 4))
    for x, y in spots:
        p.cylinder(x, y, 1, 3.4, 9)
        p.dot("rotor", "z", 12, x, y, 14.5)
        p.beam("blade", (x - 10, y + 8, 12), (x + 10, y - 8, 12))
        p.dot("mark", "z", 13, x, y, 2.6)
    p.dot("dark", "y", 15, -4, 2, 5.4)
    p.dot("lens", "y", 15, -4, 2, 3.4)


def robot(p: Part) -> None:
    p.shadow(0, 50, 40)
    p.slab(-18, -14, -55, 36, 28, 21, 9)
    p.slab(-28, -22, -32, 56, 44, 50, 11)
    p.rect("dark", "y", 22, -20, -18, 20, 10, 8)
    for x in (-12.5, 5.5):
        p.rect("eye", "y", 22, x, -9, x + 7, 3, 3.4)
    p.dot("metal", "x", 28, 0, -7, 7)
    p.dot("mark", "x", 28, 0, -7, 3.4)
    p.cylinder(0, 0, 18, 2.2, 14, wall="metal")
    p.sphere(0, -36, 5.4, "mark")


def sensor(p: Part) -> None:
    p.shadow(4, 34, 48)
    p.slab(-31, -19, -30, 62, 38, 48, 7)
    p.slab(-14, -11, 18, 22, 22, 7, 3)
    for style, radius in (("metal", 18.5), ("dark", 14.6), ("lens", 10.6)):
        p.dot(style, "y", 19, -4, -5, radius)
    p.dot("glint", "y", 19, -8, -1, 3)
    p.dot("mark", "y", 19, 21, 10, 2.8)


def pin(p: Part) -> None:
    p.shadow(0, 32, 56)
    p.slab(-31, -31, -30, 62, 62, 6, 7)
    p.line("road", "z", -24, (-31, 8), (31, 8))
    p.line("road", "z", -24, (-10, -31), (-10, 31))
    p.line("road", "z", -24, (13, 8), (31, -18))
    p.rect("pale", "z", -24, -26, -25, -15, 2, 2)
    p.rect("pale", "z", -24, -4, 14, 26, 26, 2)
    p.add("bay", [(x, 24 + y / 2) for x, y in circle(0, 0, 9, 16)])
    drop = [(0, 25)] + [(24 * math.sin(a), -26 - 24 * math.cos(a)) for a in (math.radians(t) for t in range(115, -116, -10))]
    p.add("clay", drop)
    p.sphere(0, -26, 10.5, "mark")
    p.sphere(-3.4, -29.4, 2.8, "glint")


# --- computing ----------------------------------------------------------------


def chip(p: Part) -> None:
    p.shadow(0, 10, 64)
    p.slab(-31, -31, -15, 62, 62, 5, 5, "board", "board")
    for index in range(6):
        a = -22.5 + index * 9
        p.rect("pin", "y", 31, a - 2, -14.4, a + 2, -11)
        p.rect("pin", "x", 31, a - 2, -14.4, a + 2, -11)
    for x, y in ((-26, -8), (-26, 2), (-8, -26), (2, -26)):
        p.rect("patch", "z", -10, x - 2, y - 2.6, x + 2, y + 2.6, 1)
    p.slab(-20, -20, -10, 40, 40, 11, 4, "metal", "metal")
    p.rect("mark", "z", 1, -12.5, -12.5, 12.5, 12.5, 3)
    for a in (-6.5, 0, 6.5):
        p.line("trace", "z", 1, (a, -8), (a, 8))
    p.line("hair", "z", 1, (-17, 14), (-14, 17))


def gpu(p: Part) -> None:
    p.shadow(4, 24, 62)
    p.rect("gold", "y", 17, -28, -24, 18, -17)
    p.slab(-46, -17, -18, 92, 34, 17, 5)
    p.rect("mark", "y", 17, -39, -12.5, -8, -6, 2)
    for index in range(10):
        p.line("hair", "y", 17, (-1 + index * 4.2, -13.5), (-1 + index * 4.2, -5.5))
    for x in (-22, 21):
        p.dot("bay", "z", -1, x, 0, 15)
        p.dot("groove", "z", -1, x, 0, 15)
        for blade in range(7):
            angle = blade * 2 * math.pi / 7
            curve = ((5, 0.0), (10.5, 0.45), (13.6, 0.75))
            p.line("fan", "z", -1, *((x + r * math.cos(angle + t), r * math.sin(angle + t)) for r, t in curve))
        p.dot("mark", "z", -1, x, 0, 4.8)


def memory(p: Part) -> None:
    p.shadow(4, 32, 56)
    for y, active in ((-16, False), (10, True)):
        p.panel(-44, y - 2, -26, 88, 4, 42, 2.5, "board")
        for index in range(4):
            x = -39 + index * 20.4
            p.rect("mark" if active and index < 2 else "die", "y", y + 2, x, -11, x + 16.4, 10, 1.6)
        for index in range(14):
            if index != 8:
                p.rect("gold", "y", y + 2, -40 + index * 5.8, -25, -36.4 + index * 5.8, -17.5)


def storage(p: Part) -> None:
    p.shadow(0, 34, 48)
    for level in range(3):
        z = -35 + level * 21
        p.cylinder(0, 0, z, 33, 17)
        ring = [(33 * math.cos(math.radians(a)), 33 * math.sin(math.radians(a))) for a in range(72, 112, 5)]
        p.add("mark-line", [project(x, y, z + 7) for x, y in ring], closed=False)
        p.add("hair", [project(33 * math.cos(math.radians(a)), 33 * math.sin(math.radians(a)), z + 7) for a in range(4, 28, 6)], closed=False)
    p.dot("groove", "z", 24, 0, 0, 26)


def server(p: Part) -> None:
    p.shadow(0, 38, 56)
    for unit in range(4):
        z = -40 + unit * 17
        p.slab(-26, -28, z, 52, 56, 15, 3)
        p.rect("bay", "y", 28, -21.5, z + 3, 8, z + 12, 1.5)
        for line in range(3):
            p.line("hair", "y", 28, (-14 + line * 7.4, z + 4), (-14 + line * 7.4, z + 11))
        p.dot("mark", "y", 28, 15.5, z + 7.5, 2.8)
        for line in range(5):
            p.line("hair", "x", 26, (-18 + line * 9, z + 4.4), (-18 + line * 9, z + 10.6))


def cloud(p: Part) -> None:
    p.shadow(4, 38, 50)
    puffs = [circle(-22, -8, 16.5, 28), circle(2, 5, 24, 28), circle(25, -7, 17, 28)]
    lobes = [rounded(-38.5, -24.5, 42, -4, 10), *puffs]
    # Contours first, so that none shows inside the joined shape.
    for style in ("back", "side"):
        for lobe in lobes:
            p.add(style, hull(p.on("y", 11, lobe) + p.on("y", -11, lobe)))
    faces = [p.on("y", 11, lobe) for lobe in lobes]
    for face in faces:
        p.add("back", face)  # Its contour stays visible around the joined face.
    p.raw(fill("url(#nf-front)"), "".join(p.path(hull(face)) for face in faces))
    for index in range(3):
        p.rect("mark" if index == 0 else "patch", "y", 11, -21 + index * 15, -16, -11 + index * 15, -10, 2)


def battery(p: Part) -> None:
    p.shadow(0, 44, 40)
    p.slab(-22, -18, -45, 44, 36, 76, 9)
    p.slab(-9, -8, 31, 18, 16, 7, 5, "metal", "metal")
    p.rect("bay", "y", 18, -13.5, -38, 13.5, 24, 5)
    for level in range(4):
        p.rect("mark" if level < 2 else "pale", "y", 18, -10, -34.5 + level * 14, 10, -23.5 + level * 14, 2.4)


# --- ideas --------------------------------------------------------------------


def model(p: Part) -> None:
    p.shadow(0, 30, 60)
    for level in range(3):
        z = -28 + level * 22
        glass = level == 1
        p.slab(-30, -30, z, 60, 60, 5, 6, "glass" if glass else "top", "glass" if glass else "wall")
        if level:
            p.line("groove", "z", z + 5, *((-16 + 16 * i, -16 if i % 2 else 16) for i in range(3)))
        for column in range(3):
            for row in range(3):
                on = glass or (column + row + level) % 3 == 0
                p.dot("mark" if on else "patch", "z", z + 5, -16 + column * 16, -16 + row * 16, 4)


def data(p: Part) -> None:
    p.shadow(0, 18, 62)
    for level, (dx, dy) in enumerate(((3, -3), (-2, 2), (0, 0))):
        p.slab(-26 + dx, -34 + dy, -24 + level * 9, 52, 68, 4, 3)
    for row, width in enumerate((30, 38, 34)):
        p.line("ink", "z", -2, (-18, -26 + row * 7), (-18 + width, -26 + row * 7))
    for column, height in enumerate((10, 20, 14, 28, 22)):
        x = -18 + column * 8
        p.rect("mark" if column == 3 else "patch", "z", -2, x, 28 - height, x + 5.8, 28, 1.4)


def code(p: Part) -> None:
    p.shadow(4, 40, 52)
    p.panel(-42, -4, -34, 84, 8, 68, 7)
    p.rect("dark", "y", 4, -37, -29, 37, 17, 4)
    for index in range(3):
        p.dot("mark" if index == 0 else "patch", "y", 4, -33 + index * 8, 25.5, 2.6)
    lines = (
        ("mark", 10, -31, 17), ("code", 10, -11, 28), ("code", 1, -24, 24), ("comment", 1, 3, 15),
        ("comment", -8, -24, 13), ("code", -8, -8, 28), ("mark", -17, -31, 21), ("code", -25, -31, 10),
    )
    for style, z, x, width in lines:
        p.rect(style, "y", 4, x, z, x + width, z + 4.2, 1.8)


def dial(p: Part) -> None:
    p.shadow(5, 45, 40)
    p.extrude(circle(0, 0, 42, 40), -7, 7, "metal")
    p.dot("front", "y", 7, 0, 0, 36.5)


def gauge(p: Part) -> None:
    dial(p)
    for index in range(9):
        angle = math.radians(215 - index * 31.25)
        style = "mark-line" if index > 5 else "tick"
        p.line(style, "y", 7, *((r * math.cos(angle), r * math.sin(angle)) for r in (26, 32)))
    p.line("hand", "y", 7, (-5, -5), (18, 16))
    p.dot("mark", "y", 7, 0, 0, 5)
    p.rect("patch", "y", 7, -10, -25, 10, -17, 2)


def clock(p: Part) -> None:
    dial(p)
    for hour in range(12):
        angle = math.radians(hour * 30)
        inner = 28 if hour % 3 else 25
        p.line("tick", "y", 7, *((r * math.cos(angle), r * math.sin(angle)) for r in (inner, 32)))
    p.line("hand", "y", 7, (0, 0), (0, 23))
    p.line("mark-line", "y", 7, (0, 0), (15, -9))
    p.dot("mark", "y", 7, 0, 0, 4.2)


def check(p: Part) -> None:
    dial(p)
    p.line("mark-thick", "y", 7, (-15, 0), (-4, -13), (17, 13))


def lock(p: Part) -> None:
    p.shadow(0, 40, 46)
    arch = [(16 * math.cos(math.radians(a)), 20 + 16 * math.sin(math.radians(a))) for a in range(0, 181, 15)]
    p.line("shackle", "y", 0, (16, 0), *arch, (-16, 0))
    p.line("shine", "y", 2, (16, 0), *arch, (-16, 0))
    p.slab(-28, -15, -42, 56, 30, 46, 8)
    p.dot("mark", "y", 15, 0, -15, 6.5)
    p.rect("mark", "y", 15, -2.6, -31, 2.6, -15, 1.6)


def user(p: Part) -> None:
    p.shadow(3, 40, 46)
    shoulders = [(36 * math.cos(math.radians(a)), 38 + 9 * math.sin(math.radians(a))) for a in range(0, 181, 12)]
    arch = [(-36, 30)] + [(36 * math.cos(math.radians(a)), 24 - 25 * math.sin(math.radians(a))) for a in range(180, -1, -12)] + [(36, 30)]
    p.add("clay", shoulders + arch)
    p.add("mark", [(-11, 1), (0, 19), (11, 1), (6, 3.6), (0, 4.4), (-6, 3.6)])
    p.sphere(0, -22, 20)


def spectrum(p: Part) -> None:
    p.shadow(0, 26, 60)
    p.slab(-44, -17, -30, 88, 34, 6, 5)
    for index, height in enumerate((8, 15, 40, 54, 34, 13, 22, 9)):
        on = index in (2, 3, 4)
        p.slab(-39 + index * 10, -9, -24, 6.4, 18, height, 1.6, "mark" if on else "top", "mark" if on else "wall")


def switch(p: Part) -> None:
    """The chooser: one way in, two ways out."""
    p.shadow(0, 12, 60)
    p.slab(-30, -30, -14, 60, 60, 12, 8)
    p.line("mark-thick", "z", -2, (-15, 15), (-1, 1), (3, -17))
    p.line("mark-thick", "z", -2, (-1, 1), (17, -3))
    for x, y in ((-15, 15), (3, -17), (17, -3)):
        p.dot("mark", "z", -2, x, y, 4.4)


def array(p: Part) -> None:
    """An antenna panel that looks to the right, where its beams go."""
    p.shadow(-4, 45, 30)
    p.cylinder(-10, 6, -50, 4, 58, wall="metal")
    p.extrude(rounded(-30, -26, 30, 48, 6), -6, 5, "front", "x")
    for column in range(4):
        for row in range(5):
            y, z = -23.4 + column * 12.6, -20.5 + row * 13.2
            p.rect("mark" if column in (1, 2) and 1 <= row <= 3 else "patch", "x", 5, y, z, y + 9.4, z + 9.4, 2)


def layer(p: Part) -> None:
    """One sheet of the exploded stack."""
    p.slab(-32, -32, 0, 64, 64, 6, 7)
    p.rect("groove", "z", 6, -26, -26, 26, 26, 4)
    for column in range(4):
        p.line("groove", "z", 6, *((-18 + column * 12, y) for y in (-18, 18)))
        for row in range(4):
            p.dot("mark", "z", 6, -18 + column * 12, -18 + row * 12, 3.6)


PARTS: tuple[Callable[[Part], None], ...] = (
    antenna, battery, car, chip, clock, cloud, code, data, drone, gauge, gpu, laptop, lock, memory, model, phone, pin,
    robot, router, satellite, sensor, server, spectrum, storage, tower, user,
    # Fixed roles inside a drawing; the news file cannot name these.
    array, check, layer, switch,
)


# --- sprite -------------------------------------------------------------------


def gradient(name: str, stops: Iterable[tuple[float, str]], direction: str = 'x2="1" y2="1"') -> str:
    marks = "".join(f'<stop offset="{number(at * 100)}%" {colour}/>' for at, colour in stops)
    return f'<linearGradient id="nf-{name}" {direction}>{marks}</linearGradient>'


def solid(*stops: tuple[float, str]) -> list[tuple[float, str]]:
    return [(at, f'stop-color="{colour}"') for at, colour in stops]


def wall(name: str, colours: tuple[str, str, str, str]) -> list[str]:
    lit, near, far, dark = colours
    out = [gradient(f"{name}-round", solid((0, near), (0.28, lit), (0.62, far), (1, dark)), "")]
    for turn in TURNS:
        out.append(gradient(f"{name}-{turn}", solid((0, lit), (turn / 10 - 0.04, near), (turn / 10 + 0.05, far), (1, dark)), ""))
    return out


def sprite() -> str:
    defs = [
        gradient("top", solid((0, "#fff"), (0.6, "#fafaf9"), (1, "#eceef0"))),
        gradient("front", solid((0, "#fff"), (0.5, "#f6f7f7"), (1, "#dfe3e6")), 'x2=".8" y2="1"'),
        gradient("clay", solid((0, "#fff"), (0.5, "#f4f4f3"), (1, "#b9c0c5")), 'x2=".9" y2="1"'),
        gradient("metal", solid((0, "#fcfbf8"), (0.42, "#ede5d4"), (0.5, "#fff"), (0.56, "#c2c6c9"), (1, "#e6e8ea")), 'x2=".7" y2="1"'),
        gradient("glass", [(0, 'stop-color="#f9fcff" stop-opacity=".92"'), (1, 'stop-color="#cbdeeb" stop-opacity=".88"')]),
        gradient("screen", solid((0, "#f6fafd"), (0.5, "#dfeaf3"), (1, "#bfd3e2")), 'x2=".7" y2="1"'),
        gradient("lens", solid((0, "#86a6c8"), (1, "#1c2f52"))),
        *wall("wall", ("#f2f3f4", "#e2e5e8", "#cbd0d4", "#aeb5bb")),
        *wall("metal", ("#f8f6f0", "#d3d6d8", "#aab0b5", "#8d959c")),
        *wall("board", ("#cfdbe1", "#bccad2", "#a3b2bb", "#8f9fa9")),
        *wall("glass", ("#d9e8f2", "#bdd3e1", "#9dbacd", "#8ea9bd")),
    ]
    dim = 'stop-color="#0b1430" stop-opacity="{}"'
    defs.append(gradient("dim-round", [(at, dim.format(alpha)) for at, alpha in ((0, 0.08), (0.28, 0), (0.62, 0.2), (1, 0.42))], ""))
    for turn in TURNS:
        stops = ((0, 0), (turn / 10 - 0.04, 0.06), (turn / 10 + 0.05, 0.3), (1, 0.42))
        defs.append(gradient(f"dim-{turn}", [(at, dim.format(alpha)) for at, alpha in stops], ""))
    defs.append(
        '<radialGradient id="nf-ball" cx=".36" cy=".3" r=".75"><stop stop-color="#fff"/>'
        '<stop offset=".5" stop-color="#f3f3f2"/><stop offset="1" stop-color="#b4bbc0"/></radialGradient>'
    )
    defs.append(
        '<radialGradient id="nf-floor"><stop stop-color="#0f121a" stop-opacity=".34"/><stop offset=".55" stop-color="#0f121a" '
        'stop-opacity=".16"/><stop offset="1" stop-color="#0f121a" stop-opacity="0"/></radialGradient>'
    )
    for name, extra in (("arrow", ""), ("arrow-quiet", " nf-quiet")):
        size = 8 if extra else 6
        defs.append(
            f'<marker id="nf-{name}" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="{size}" markerHeight="{size}" orient="auto">'
            f'<path class="nf-arrow{extra}" d="M1 1L8 5L1 9"/></marker>'
        )
    symbols = []
    for draw in PARTS:
        sketch = Part()
        draw(sketch)
        part = sketch.fitted()
        draw(part)
        symbols.append(f'<symbol id="nf-{draw.__name__}" viewBox="-56 -56 112 112" overflow="visible">{part.markup()}</symbol>')
    text = "\n".join([*defs, *symbols])
    # A gradient that no part ends up using is dead weight.
    lines = [line for line in text.split("\n") if "Gradient id=" not in line or f"url(#{line.split('id=\"')[1].split('\"')[0]})" in text]
    return "\n".join([
        "<!-- Drawn by scripts/news-figures/build.py. Edit that file, not this one. -->",
        '<svg class="nf-sprite" width="0" height="0" aria-hidden="true" focusable="false"><defs>', *lines, "</defs></svg>", "",
    ])


def main() -> int:
    text = sprite()
    if "--check" in sys.argv[1:]:
        if OUTPUT.read_text(encoding="utf-8") != text:
            print(f"{OUTPUT.name} is out of date; run scripts/news-figures/build.py", file=sys.stderr)
            return 1
        return 0
    OUTPUT.write_text(text, encoding="utf-8")
    print(f"{len(PARTS)} parts, {len(text) / 1000:.0f} kB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
