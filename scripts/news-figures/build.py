#!/usr/bin/env python3
"""Draw the parts used by the daily news picks and write templates/news_figures.svg.

    python3 scripts/news-figures/build.py           # write the sprite
    python3 scripts/news-figures/build.py --check   # fail when the sprite is out of date

Every part is built from a few solids in one isometric projection, lit from the upper left. x runs
down to the right, y down to the left and z up. A part is measured, then centred and scaled to fill
its symbol. Fixed colours are attributes; `nf-mark` and `nf-mark-line` take the page's mark
colour, `nf-fine` marks detail that the page hides when a part is drawn small, and `nf-grain` is the
brushing of satin metal, shown only on large parts.
"""
import math
import sys
from collections.abc import Callable, Iterable, Iterator
from contextlib import contextmanager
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


CONTOUR = "#8c9298"
CONTOURS = {"polished": "#777b80", "frosted": "#8ea9bd"}
STYLES = {
    # Faces of the materials. The light on them is added by Part.face and Part.enamel.
    "ceramic": fill("url(#nf-ceramic)", CONTOUR),
    "satin": fill("url(#nf-satin)", CONTOUR),
    "polished": fill("url(#nf-polished)", "#777b80"),
    "bezel": fill("url(#nf-bezel)", "#777b80"),
    "frosted": fill("url(#nf-frosted)", "#8ea9bd"),
    "silver": fill("url(#nf-silver)", "#5f7c91"),
    "board": fill("url(#nf-board)", CONTOUR),
    "clay": fill("url(#nf-clay)", CONTOUR),
    "ball": fill("url(#nf-ball)", CONTOUR),
    "lens": fill("url(#nf-lens)"),
    "mark": 'class="nf-mark"',
    # The turned edge of an upright board, seen from above and from the right.
    "ceramic-turn": fill("url(#nf-ceramic-turn)", CONTOUR),
    "polished-turn": fill("url(#nf-polished-turn)", "#777b80"),
    "board-turn": fill("url(#nf-board-turn)", CONTOUR),
    "bezel-turn": fill("url(#nf-polished-turn)", "#777b80"),
    "satin-turn": fill("url(#nf-satin-turn)", CONTOUR),
    # Light and shade laid over a face.
    "pool": fill("url(#nf-pool)"),
    "sweep": fill("url(#nf-sweep)"),
    "sky": fill("url(#nf-sky)"),
    "sides": fill("url(#nf-sides)"),
    "gloss": fill("url(#nf-gloss)"),
    "orb": fill("url(#nf-orb)"),
    "puff": fill("url(#nf-puff)"),
    "veil": fill("url(#nf-veil)"),
    "chamfer": 'class="nf-fine" ' + stroke("url(#nf-chamfer)", 0.9),
    "rim": 'class="nf-fine" ' + stroke("url(#nf-rim)", 0.9),
    "roll": stroke("url(#nf-roll)", 2.6),
    "recess": stroke("url(#nf-recess)", 2.4),
    "horizon": 'class="nf-fine" ' + stroke("url(#nf-horizon)", 0.9),
    "glare": 'class="nf-fine" ' + stroke("url(#nf-glare)", 1.2),
    "bounce": 'class="nf-fine" ' + stroke("url(#nf-bounce)", 1),
    "contact": 'fill="#2b333b" fill-opacity=".09"',
    "foot": 'fill="#2b333b" fill-opacity=".022"',
    "foot-low": 'fill="#2b333b" fill-opacity=".05"',
    "brush-light": 'class="nf-grain" stroke-opacity=".6" ' + stroke("#fff", 0.4),
    "brush-shade": 'class="nf-grain" stroke-opacity=".17" ' + stroke("#747a80", 0.35),
    "glint": fill("#fff"),
    "glare-arc": stroke("#fff", 1.6),
    "caustic": 'class="nf-fine" stroke-opacity=".7" ' + stroke("#b6cedf", 1.4),
    "lip": 'class="nf-fine" ' + fill("#fff"),
    # Flat marks printed on a body.
    "dark": fill("#2f363e"),
    "tyre": fill("#3a4149"),
    "die": fill("#59636d"),
    "gap": fill("#7f878e"),
    "bay": fill("#c4cacf"),
    "patch": fill("#bac1c7"),
    "pale": fill("#cfdae2"),
    "soft": fill("#8fabc0"),
    "window": fill("#4f6780"),
    "eye": fill("#a9c3fb"),
    "code": fill("#aab4be"),
    "comment": fill("#69747f"),
    "contacts": fill("#d9c9a6"),
    "rotor": 'fill="#a9c3d5" fill-opacity=".45"',
    # Lines.
    "hair": 'class="nf-fine" ' + stroke("#868e95", 0.9),
    "key": 'class="nf-fine" ' + fill("#fbfbfa"),
    "key-shade": 'class="nf-fine" ' + fill("#a4abb1"),
    "pin": 'class="nf-fine" ' + fill("#cdbb94"),
    "trace": 'class="nf-fine" ' + stroke("#fff", 1.1),
    "groove": stroke("#b4bbc1", 0.9),
    "ink": stroke("#8f979e", 2),
    "tick": stroke("#868e95", 1.8),
    "fan": stroke("#7f878e", 2.8),
    "fan-light": 'class="nf-fine" ' + stroke("#e3e6e8", 0.7),
    "blade": stroke("#f7f7f6", 3),
    "arm": stroke("#aeb4b9", 6),
    "arm-light": stroke("#f6f5f0", 2.4),
    "leg": stroke("#a6adb3", 3.4),
    "leg-light": 'class="nf-fine" ' + stroke("#fbfaf6", 1.5),
    "brace": stroke("#98a0a6", 1.5),
    "channel": stroke("#c3c9ce", 7),
    "road": stroke("#b9c1c7", 4),
    "road-line": 'class="nf-fine" stroke-dasharray="2.4 2.4" ' + stroke("#f3f4f4", 0.7),
    "hand": stroke("#2f363e", 3.2),
    "shackle-edge": stroke("#777b80", 9.6),
    "shackle": stroke("#b4b7ba", 8.6),
    "shackle-warm": stroke("#ede3cf", 5),
    "shackle-light": stroke("#fffefb", 2.4),
    "mark-line": mark_line(3.4),
    "mark-thick": mark_line(5),
}
# Strokes reach past their path by half their width.
REACH = {"arm": 3, "shackle-edge": 4.8}

# Stops across a wall, left to right: the lit side up to the turn, then the shaded side. A place is a
# fraction of its own side, so the corner stays where the solid turns.
WALLS = {
    "ceramic": ("0 #f6f6f4, 1 #e8e9e9", "0 #d8dbdd, 1 #bfc5c9", "0 #dfe1e2, .3 #fafaf8, .62 #dadddf, .9 #b7bdc2, 1 #c6cbce"),
    "satin": ("0 #c9cdd0, .5 #f0f1f1, 1 #dcdfe1", "0 #bcc1c6, .6 #ced2d5, 1 #a5abb0", "0 #a9aeb3, .28 #f2f3f3, .6 #b9bec3, .85 #d6d9db, 1 #a0a6ab"),
    "polished": (
        "0 #b4b7ba, .55 #fffcf4, .9 #ede3cf, 1 #fff", "0 #9a9da1, .65 #ccced0, 1 #92959a",
        "0 #a8aaae, .16 #d5d6d7, .3 #fff, .44 #fffcf4, .54 #ede3cf, .58 #9ea1a5, .82 #d9dadb, 1 #96999d",
    ),
    "board": ("0 #d6e1e6, 1 #c2d0d7", "0 #abbac3, 1 #96a6b0", "0 #c2d0d7, 1 #96a6b0"),
    "frosted": ("0 #8ea9bd .75, .3 #f3f8fb .75, 1 #dbe8f0 .7", "0 #b6cedf .7, .7 #c9dbe7 .7, 1 #7c9bb1 .85", "0 #8ea9bd .7, .4 #fff .6, 1 #7c9bb1 .8"),
    "enamel": ("0 #fff .28, .5 #fff .1, 1 #1d2126 .05", "0 #1d2126 .28, 1 #1d2126 .42", "0 #1d2126 .1, .28 #fff .3, .62 #1d2126 .2, 1 #1d2126 .42"),
}


def number(value: float) -> str:
    text = f"{round(value, 6):.1f}".removesuffix(".0")
    return "0" if text == "-0" else text


def project(x: float, y: float, z: float) -> Point:
    # Math libraries differ in the last digit. Without it, ties fall alike on every computer.
    return round((x - y) * COS, 6), round((x + y) * SIN - z, 6)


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
                if (bx - ax) * (py - ay) - (by - ay) * (px - ax) > 1e-3:  # More than rounding noise.
                    break
                out.pop()
            out.append((px, py))
        return out[:-1]

    return half(ordered) + half(ordered[::-1])


def inset(outline: list[Point], distance: float) -> list[Point]:
    """The outline moved inwards, close enough for rounded rectangles and circles."""
    low, high = [min(p[i] for p in outline) for i in (0, 1)], [max(p[i] for p in outline) for i in (0, 1)]
    middle = [(low[i] + high[i]) / 2 for i in (0, 1)]
    shrink = [1 - 2 * distance / (high[i] - low[i]) for i in (0, 1)]
    return [(middle[0] + (x - middle[0]) * shrink[0], middle[1] + (y - middle[1]) * shrink[1]) for x, y in outline]


def extent(outline: list[Point]) -> float:
    """The shorter side of the box around an outline."""
    return min(max(p[i] for p in outline) - min(p[i] for p in outline) for i in (0, 1))


class Part:
    """Collects the shapes of one part, back to front."""

    def __init__(self, scale: float = 1, dx: float = 0, dy: float = 0) -> None:
        self.shapes: list[tuple[str, str]] = []
        self.scale, self.dx, self.dy = scale, dx, dy
        self.left = self.top = math.inf
        self.right = self.bottom = -math.inf
        self.fine = False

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

    @contextmanager
    def detail(self) -> Iterator[None]:
        """Shapes too small to resolve in a small drawing. The page hides them there."""
        self.fine = True
        yield
        self.fine = False

    def raw(self, attributes: str, path: str) -> None:
        if self.fine and "class=" not in attributes:
            attributes = f'class="nf-fine" {attributes}'
        # One element for a run of equal flat marks. A gradient spans its own shape, so those stay apart.
        if self.shapes and self.shapes[-1][0] == attributes and "url(" not in attributes and "opacity" not in attributes:
            path = self.shapes.pop()[1] + path
        self.shapes.append((attributes, path))

    # Marks on a plane. "x" faces right, "y" faces left and "z" faces up; `at` is the plane's position.
    def on(self, plane: str, at: float, points: Iterable[Point]) -> list[Point]:
        place = {"x": lambda a, b: (at, a, b), "y": lambda a, b: (a, at, b), "z": lambda a, b: (a, b, at)}[plane]
        return [project(*place(a, b)) for a, b in points]

    def rect(self, style: str, plane: str, at: float, a0: float, b0: float, a1: float, b1: float, radius: float = 0) -> None:
        self.mark(style, plane, at, rounded(a0, b0, a1, b1, radius))

    def dot(self, style: str, plane: str, at: float, a: float, b: float, radius: float) -> None:
        self.mark(style, plane, at, circle(a, b, radius))

    def line(self, style: str, plane: str, at: float, *points: Point) -> None:
        self.add(style, self.on(plane, at, points), closed=False)

    def beam(self, style: str, *points: tuple[float, float, float]) -> None:
        self.add(style, [project(*point) for point in points], closed=False)

    def wells(self, style: str, plane: str, at: float, *outlines: list[Point]) -> None:
        """Shapes sunk into a face: the far lip catches light and the near wall throws shade."""
        right, down = {"x": (-0.5, -0.8), "y": (0.5, -0.8), "z": (0.5, 0.8)}[plane]
        for outline in outlines:
            self.add("lip", self.on(plane, at, [(x + right, y + down) for x, y in outline]))
        for outline in outlines:
            self.mark(style, plane, at, outline)
        for outline in outlines:
            if extent(outline) > 12:
                self.add("recess", self.on(plane, at, inset(outline, 1.2)))

    # Materials.
    def mark(self, style: str, plane: str, at: float, outline: list[Point]) -> None:
        """A mark on a face. Large ones are parts of their own and get a finish."""
        size = extent(outline)
        if style in ("ceramic", "satin", "polished", "bezel", "frosted", "silver", "board"):
            self.face(style, plane, at, outline)
            return
        self.add(style, self.on(plane, at, outline))
        if style in ("mark", "die", "window") and size > 5:
            self.enamel(plane, at, outline)

    def enamel(self, plane: str, at: float, outline: list[Point]) -> None:
        """A compact highlight on the lit corner and a warm bounce along the lower contour."""
        self.add("gloss", self.on(plane, at, outline))
        if extent(outline) > 8:
            self.add("bounce", self.on(plane, at, inset(outline, 0.6)))
            self.add("glare", self.on(plane, at, inset(outline, 1.5)))

    def face(self, material: str, plane: str, at: float, outline: list[Point]) -> None:
        size = extent(outline)
        self.add(material, self.on(plane, at, outline))
        if material == "ceramic":
            # One broad pool of light, a cool turn on the far side and a chamfer lit at the near corner.
            self.add("pool", self.on(plane, at, outline))
            if size > 14:
                self.add("roll", self.on(plane, at, inset(outline, 1.5)))
            self.add("chamfer", self.on(plane, at, inset(outline, 0.6)))
        elif material == "satin":
            self.add("sweep", self.on(plane, at, outline))
            if size > 40:
                self.brush(plane, at, inset(outline, 2.5))
            self.add("rim", self.on(plane, at, inset(outline, 0.6)))
        elif material == "polished":
            if size > 9:
                self.horizon(plane, at, outline)
            self.add("rim", self.on(plane, at, inset(outline, 0.5)))
        elif material in ("bezel", "frosted"):
            self.add("rim", self.on(plane, at, inset(outline, 0.6)))
        elif material == "silver":
            # Ice gathers at the sides; the upper and lower rims stay bright.
            self.add("sides", self.on(plane, at, outline))
            self.add("rim", self.on(plane, at, inset(outline, 0.7)))
        elif material == "board":
            self.add("chamfer", self.on(plane, at, inset(outline, 0.6)))

    def horizon(self, plane: str, at: float, outline: list[Point]) -> None:
        """The softbox above a gently bowed horizon, cut from the outline itself."""
        left, right = min(x for x, _ in outline), max(x for x, _ in outline)
        low, high = min(y for _, y in outline), max(y for _, y in outline)
        # On the ground plane y runs towards the viewer; on an upright one it runs up.
        up = -1 if plane == "z" else 1

        def level(x: float) -> float:
            across = (2 * x - left - right) / (right - left)
            return (low + high) / 2 + up * (high - low) * (0.08 - 0.2 * abs(across) ** 3)

        above = [up * (y - level(x)) > 0 for x, y in outline]
        first = next(i for i, inside in enumerate(above) if inside and not above[i - 1])
        lit = [outline[(first + i) % len(outline)] for i in range(sum(above))]

        def crossing(inside: Point, outside: Point) -> float:
            """Where an edge of the outline meets the horizon."""
            for _ in range(12):
                middle = ((inside[0] + outside[0]) / 2, (inside[1] + outside[1]) / 2)
                if up * (middle[1] - level(middle[0])) > 0:
                    inside = middle
                else:
                    outside = middle
            return inside[0]

        start = crossing(lit[-1], outline[(first + len(lit)) % len(outline)])
        end = crossing(lit[0], outline[first - 1])
        curve = [(x, level(x)) for x in (start + (end - start) * i / 12 for i in range(13))]
        self.add("sky", self.on(plane, at, lit + curve))
        self.add("horizon", self.on(plane, at, curve), closed=False)

    def brush(self, plane: str, at: float, outline: list[Point]) -> None:
        """Short, faint strokes along the longer side, the same on every run."""
        low = [min(p[i] for p in outline) for i in (0, 1)]
        span = [max(p[i] for p in outline) - low[i] for i in (0, 1)]
        along = 0 if span[0] >= span[1] else 1
        noise = 11
        strokes: dict[str, list[list[Point]]] = {"brush-light": [], "brush-shade": []}
        for index in range(round(span[1 - along] / 1.5)):
            noise = (noise * 75 + 74) % 65537
            length = 0.14 + noise % 97 / 97 * 0.3
            begin = (noise // 97) % 89 / 89 * (1 - length)
            across = low[1 - along] + (index + 0.5) * 1.5
            ends = [low[along] + span[along] * place for place in (begin, begin + length)]
            strokes["brush-shade" if index % 3 == 1 else "brush-light"].append([(e, across) if along == 0 else (across, e) for e in ends])
        for style, lines in strokes.items():
            self.raw(STYLES[style], "".join(self.path(self.on(plane, at, line), False) for line in lines))

    # Solids.
    def slab(self, x0: float, y0: float, z0: float, width: float, depth: float, height: float, radius: float = 4,
             material: str = "ceramic") -> None:
        """A box with rounded upright edges."""
        plan = rounded(x0, y0, x0 + width, y0 + depth, radius)
        upper = [project(x, y, z0 + height) for x, y in plan]
        left = min(range(len(plan)), key=lambda i: upper[i][0])
        right = max(range(len(plan)), key=lambda i: upper[i][0])
        front = [upper[(right + i) % len(plan)] for i in range((left - right) % len(plan) + 1)]

        def band(top: float, bottom: float) -> str:
            """The part of the wall between two depths below the upper edge."""
            return self.path([(x, y + top) for x, y in front] + [(x, y + bottom) for x, y in reversed(front)])

        turn = "round" if radius * 2 >= min(width, depth) else min(max(round(10 * width / (width + depth)), TURNS[0]), TURNS[-1])
        if material == "mark":
            self.raw(STYLES["mark"], band(0, height))
            self.raw(fill(f"url(#nf-enamel-{turn})"), band(0, height))
        else:
            self.raw(fill(f"url(#nf-{material}-{turn})", CONTOURS.get(material, CONTOUR)), band(0, height))
        if height >= 4 and material in ("ceramic", "satin", "board"):
            # Shade gathers towards the foot of the wall.
            foot = min(height * 0.5, 14)
            steps = 7 if foot > 9 else 3
            for step in range(steps):
                self.raw(STYLES["foot" if steps == 7 else "foot-low"], band(height - foot * (1 - step / steps) ** 1.5, height))
        self.mark(material, "z", z0 + height, plan)
        if material != "mark" and height >= 3:
            self.raw('class="nf-fine" ' + fill("url(#nf-edge)"), band(0, 1.1))

    def cylinder(self, x: float, y: float, z: float, radius: float, height: float, material: str = "ceramic") -> None:
        self.slab(x - radius, y - radius, z, 2 * radius, 2 * radius, height, radius, material)

    def seat(self, x0: float, y0: float, z: float, width: float, depth: float, radius: float = 4,
             within: tuple[float, float, float, float, float] = (-HALF, -HALF, HALF, HALF, 0)) -> None:
        """Contact shade on the face a solid stands on. Call it before the solid.

        `within` is that face: its two corners and the radius of its turns."""
        left, back, right, front, turn = within

        def held(x: float, y: float) -> Point:
            near = min(max(x, left + turn), right - turn), min(max(y, back + turn), front - turn)
            away = math.dist((x, y), near)
            pull = min(1, turn / away) if away else 0
            return near[0] + (x - near[0]) * pull, near[1] + (y - near[1]) * pull

        for reach in (3, 1.6):
            outline = rounded(x0 - reach * 0.4, y0 - reach * 0.4, x0 + width + reach, y0 + depth + reach, radius + reach)
            self.add("contact", self.on("z", z, [held(x, y) for x, y in outline]))

    def panel(self, x0: float, y0: float, z0: float, width: float, depth: float, height: float, radius: float = 4,
              material: str = "ceramic") -> None:
        """An upright board whose broad face looks to the left. Its corners are rounded in the face."""
        self.extrude(rounded(x0, z0, x0 + width, z0 + height, radius), y0, y0 + depth, material)

    def extrude(self, outline: list[Point], back: float, front: float, material: str = "ceramic", plane: str = "y") -> None:
        turn = hull(self.on(plane, front, outline) + self.on(plane, back, outline))
        self.add(f"{material}-turn", turn)
        self.face(material, plane, front, outline)

    def sphere(self, x: float, y: float, radius: float, style: str = "ball") -> None:
        self.add(style, circle(x, y, radius, 32))
        if style == "mark":
            self.add("orb", circle(x, y, radius, 32))
            self.add("glint", [(x - radius * 0.38 + a, y - radius * 0.46 + b * 0.62) for a, b in circle(0, 0, radius * 0.2, 12)])

    def lens(self, plane: str, at: float, a: float, b: float, radius: float) -> None:
        """Glass in a polished ring: dark barrel, clear centre, a short glint and the caustic opposite."""
        self.dot("polished", plane, at, a, b, radius)
        self.dot("dark", plane, at, a, b, radius * 0.8)
        self.dot("lens", plane, at, a, b, radius * 0.62)
        self.add("recess", self.on(plane, at, circle(a, b, radius * 0.74)))
        for style, reach, start, stop in (("glare-arc", 0.46, 105, 165), ("caustic", 0.5, 285, 345)):
            arc = [math.radians(start + (stop - start) * i / 6) for i in range(7)]
            self.line(style, plane, at, *((a + radius * reach * math.cos(t), b + radius * reach * math.sin(t)) for t in arc))

    def shadow(self, x: float, y: float, radius: float, floating: bool = False) -> None:
        """Shade on the ground: a wide soft field and, where the part stands, a darker one. Call it first."""
        x, y = x * self.scale + self.dx, y * self.scale + self.dy
        fields = (("floor", radius * self.scale), ("under", radius * self.scale * 0.72))
        for paint, reach in fields[:1] if floating else fields:
            across, down = number(reach), number(reach / 2)
            self.raw(fill(f"url(#nf-{paint})"), (
                f"M{number(x - reach)} {number(y)}a{across} {down} 0 1 0 {number(2 * reach)} 0a{across} {down} 0 1 0 {number(-2 * reach)} 0"
            ))

    def markup(self) -> str:
        return "".join(f'<path {attributes} d="{path}"/>' for attributes, path in self.shapes)


# --- radio and devices --------------------------------------------------------


def patches(p: Part, plane: str, at: float) -> None:
    """The radiating elements of an antenna panel. The ones that form the beam are marked."""
    grid = [(column, row, -24 + column * 12.6, -20.5 + row * 13.2) for column in range(4) for row in range(5)]
    active = [column in (1, 2) and 1 <= row <= 3 for column, row, _, _ in grid]
    p.wells("patch", plane, at, *(rounded(x, z, x + 9.4, z + 9.4, 2) for (_, _, x, z), on in zip(grid, active) if not on))
    for (_, _, x, z), on in zip(grid, active):
        if on:
            p.rect("mark", plane, at, x, z, x + 9.4, z + 9.4, 2)


def antenna(p: Part) -> None:
    p.shadow(4, 45, 30)
    p.cylinder(6, -10, -50, 4, 58, "polished")
    p.panel(-30, -6, -26, 60, 11, 74, 6)
    patches(p, "y", 5)


def array(p: Part) -> None:
    """An antenna panel that looks to the right, where its beams go."""
    p.shadow(-4, 45, 30)
    p.cylinder(-10, 6, -50, 4, 58, "polished")
    p.extrude(rounded(-30, -26, 30, 48, 6), -6, 5, plane="x")
    patches(p, "x", 5)


def tower(p: Part) -> None:
    p.shadow(0, 47, 46)
    p.slab(-21, -21, -53, 42, 42, 6, 5)
    levels = (-47, -23, -3, 13, 26)
    corners = ((-14, 14), (14, 14), (14, -14))

    def taper(z: float) -> float:
        return 1 - (z + 47) / 100 * 0.85

    for x, y in corners:
        p.seat(x - 3, y - 3, -47, 6, 6, 3)
    for (ax, ay), (bx, by) in zip(corners, corners[1:]):
        for low, high in zip(levels, levels[1:]):
            k, m = taper(low), taper(high)
            p.beam("brace", (ax * k, ay * k, low), (bx * m, by * m, high))
            p.beam("brace", (bx * k, by * k, low), (ax * m, ay * m, high))
            p.beam("brace", (ax * m, ay * m, high), (bx * m, by * m, high))
    for style in ("leg", "leg-light"):
        for x, y in corners:
            p.beam(style, (x, y, -47), (x * taper(30), y * taper(30), 30))
    p.cylinder(0, 0, 24, 12, 4, "satin")
    p.cylinder(0, 0, 28, 2.4, 25, "polished")
    for x in (-20, 7):
        p.panel(x, 4, 26, 12, 5, 26, 2.5)
        p.rect("mark", "y", 9, x + 3, 30, x + 9, 48, 1.5)


def satellite(p: Part) -> None:
    p.shadow(0, 46, 34, floating=True)
    for x0, x1 in ((-50, -16), (16, 50)):
        if x0 > 0:
            p.slab(-12, -12, -10, 24, 24, 24, 4, "satin")
            p.lens("y", 12, 0, 1, 7.8)
            p.dot("mark", "x", 12, 0, 1, 3)
            p.seat(-8, -8, 14, 16, 16, 8)
            p.cylinder(0, 0, 14, 8, 3, "polished")
        joint = ((x0 - 4 if x0 > 0 else x1, 0, 3), (x0 if x0 > 0 else x1 + 4, 0, 3))
        p.beam("arm", *joint)
        p.beam("arm-light", *joint)
        p.slab(x0, -13, 2, x1 - x0, 26, 2, 1, "mark")
        for step in range(1, 4):
            x = x0 + (x1 - x0) * step / 4
            p.line("trace", "z", 4, (x, -12.4), (x, 12.4))
        p.line("trace", "z", 4, (x0 + 0.6, 0), (x1 - 0.6, 0))


def router(p: Part) -> None:
    p.shadow(0, 26, 58)
    for x in (-24, 0, 24):
        p.panel(x - 3, -24, -12, 6, 4, 48, 2.6)
        p.dot("mark", "y", -20, x, 31, 1.8)
    p.slab(-38, -24, -26, 76, 46, 15, 9)
    p.wells("bay", "z", -11, *(rounded(-20 + index * 8, -10, -16.6 + index * 8, 9, 1.7) for index in range(6)))
    for index in range(5):
        p.dot("mark" if index < 3 else "patch", "y", 22, -21 + index * 9, -18.5, 2.3)
    with p.detail():
        p.wells("gap", "x", 38, *(rounded(-14 + index * 8, -22, -8.6 + index * 8, -16, 0.8) for index in range(4)))


def phone(p: Part) -> None:
    p.shadow(3, 46, 32)
    p.panel(-23, -4, -44, 46, 7, 92, 9, "bezel")
    for z0, z1 in ((14, 24), (28, 33)):
        p.rect("gap", "x", 23, -2, z0, 1, z1, 1)
    p.rect("silver", "y", 3, -20.4, -41.4, 20.4, 45.4, 6.6)
    p.rect("dark", "y", 3, -6, 38, 6, 41, 1.4)
    p.rect("mark", "y", 3, -14, -34, 14, -10, 4)
    p.rect("soft", "y", 3, -14, -2.5, 14, 1.8, 2)
    p.rect("soft", "y", 3, -14, 7.5, 6, 11.8, 2)
    p.rect("pale", "y", 3, -14, 18, 9, 31, 3)


def laptop(p: Part) -> None:
    p.shadow(-2, 26, 58)
    p.panel(-36, -30, -14, 72, 5, 54, 5, "satin")
    p.rect("silver", "y", -25, -32.8, -8, 32.8, 36.8, 2.4)
    p.rect("mark", "y", -25, -28, 22, -6, 32, 2)
    p.rect("pale", "y", -25, 0, 22, 28, 32, 2)
    for z, width in ((15, 40), (8, 50), (1, 30)):
        p.rect("soft", "y", -25, -28, z, -28 + width, z + 3.2, 1.4)
    p.slab(-36, -25, -22, 72, 48, 6, 5, "satin")
    keys = [(-30.5 + column * 6.9, -20 + row * 5.8) for row in range(4) for column in range(9)]
    for style, down in (("key-shade", 0.9), ("key", 0)):
        for x, y in keys:
            p.rect(style, "z", -16, x + down / 2, y + down, x + 5.4 + down / 2, y + 4.3 + down, 0.8)
    p.wells("pale", "z", -16, rounded(-11, 7, 11, 18, 2))


def car(p: Part) -> None:
    p.shadow(2, 26, 60)
    p.slab(-43, -18, -20, 86, 36, 17, 11)
    p.seat(-25, -15, -3, 49, 30, 9)
    p.slab(-25, -15, -3, 49, 30, 15, 9)
    p.rect("window", "y", 15, -18, -1, -1.5, 9, 2)
    p.rect("window", "y", 15, 1.5, -1, 16.5, 9, 2)
    p.rect("window", "x", 24, -9, -1, 9, 9, 2)
    with p.detail():
        p.line("hair", "y", 18, (0, -5), (0, -17))
        p.line("hair", "y", 18, (-13, -5), (-13, -17))
        p.rect("gap", "y", 18, 3, -9, 8, -7.4, 0.8)
    for x in (-24, 25):
        p.dot("contact", "y", 18, x, -18.4, 11.4)
        p.dot("tyre", "y", 18.2, x, -19, 9.5)
        p.dot("polished", "y", 18.4, x, -19, 5.4)
        p.dot("tyre", "y", 18.5, x, -19, 1.4)
    for y in (-12, 5):
        p.rect("mark", "x", 43, y, -12, y + 7, -7.5, 1.5)
    p.rect("gap", "x", 43, -4, -17, 4, -14.6, 1)
    p.seat(-6, -5, 12, 10, 10, 4)
    p.slab(-6, -5, 12, 10, 10, 5, 4)
    p.dot("mark", "z", 17, -1, 0, 2.6)


def drone(p: Part) -> None:
    p.shadow(0, 40, 40, floating=True)
    spots = ((-25, -25), (25, -25), (-25, 25), (25, 25))
    for x, y in spots[:3]:
        for style in ("arm", "arm-light"):
            p.beam(style, (x * 0.4, y * 0.4, 4), (x, y, 4))
    p.slab(-15, -15, -5, 30, 30, 15, 9)
    for style in ("arm", "arm-light"):
        p.beam(style, (14, 14, 4), (25, 25, 4))
    for x, y in spots:
        p.cylinder(x, y, 1, 3.6, 9, "polished")
        p.dot("rotor", "z", 12, x, y, 14.5)
        p.beam("blade", (x - 10, y + 8, 12), (x + 10, y - 8, 12))
        p.dot("mark", "z", 13, x, y, 2.6)
    p.lens("y", 15, -4, 2, 6)


def robot(p: Part) -> None:
    p.shadow(0, 50, 40)
    p.slab(-18, -14, -55, 36, 28, 21, 9, "satin")
    p.slab(-28, -22, -32, 56, 44, 50, 11)
    p.wells("dark", "y", 22, rounded(-20, -18, 20, 10, 8))
    for x in (-12.5, 5.5):
        p.rect("eye", "y", 22, x, -9, x + 7, 3, 3.4)
        p.dot("glint", "y", 22, x + 2.4, 0, 1)
    p.dot("polished", "x", 28, 0, -7, 7.6)
    p.dot("mark", "x", 28, 0, -7, 4)
    p.seat(-3.4, -3.4, 18, 6.8, 6.8, 3.4)
    p.cylinder(0, 0, 18, 2.4, 14, "polished")
    p.sphere(0, -36, 5.8, "mark")


def sensor(p: Part) -> None:
    p.shadow(4, 34, 48)
    p.slab(-31, -19, -30, 62, 38, 48, 7)
    p.seat(-14, -11, 18, 22, 22, 3)
    p.slab(-14, -11, 18, 22, 22, 7, 3, "satin")
    p.dot("contact", "y", 19, -3, -6.4, 20)
    p.lens("y", 19, -4, -5, 18.5)
    p.dot("mark", "y", 19, 21, 10, 2.8)
    with p.detail():
        p.wells("gap", "x", 31, *(rounded(-9 + index * 6, -14, -6.4 + index * 6, 4, 1.3) for index in range(4)))


def pin(p: Part) -> None:
    p.shadow(0, 32, 56)
    p.slab(-31, -31, -30, 62, 62, 6, 7)
    roads = (((-31, 8), (31, 8)), ((-10, -31), (-10, 31)), ((13, 8), (31, -18)))
    for style in ("road", "road-line"):
        for road in roads:
            p.line(style, "z", -24, *road)
    p.rect("pale", "z", -24, -26, -25, -15, 2, 2)
    p.rect("pale", "z", -24, -4, 14, 26, 26, 2)
    for radius in (10, 6):
        p.add("contact", [(x + 1.5, 25 + y / 2) for x, y in circle(0, 0, radius, 16)])
    drop = [(0, 25)] + [(24 * math.sin(a), -26 - 24 * math.cos(a)) for a in (math.radians(t) for t in range(115, -116, -10))]
    p.add("clay", drop)
    p.add("contact", circle(0.8, -25, 12.2, 32))
    p.sphere(0, -26, 10.5, "mark")


# --- computing ----------------------------------------------------------------


def chip(p: Part) -> None:
    p.shadow(0, 10, 64)
    p.slab(-31, -31, -15, 62, 62, 5, 5, "board")
    for index in range(6):
        a = -22.5 + index * 9
        p.rect("pin", "y", 31, a - 2, -14.4, a + 2, -11)
        p.rect("pin", "x", 31, a - 2, -14.4, a + 2, -11)
    with p.detail():
        for x, y in ((-26, -8), (-26, 2), (-8, -26), (2, -26)):
            p.rect("die", "z", -10, x - 2, y - 2.6, x + 2, y + 2.6, 0.8)
        for x, y in ((-25.4, 25.4), (25.4, 25.4), (25.4, -25.4)):
            p.dot("contacts", "z", -10, x, y, 1.8)
    p.seat(-20, -20, -10, 40, 40, 4)
    p.slab(-20, -20, -10, 40, 40, 11, 4, "polished")
    p.rect("mark", "z", 1, -12.5, -12.5, 12.5, 12.5, 3)
    for a in (-6.5, 0, 6.5):
        p.line("trace", "z", 1, (a, -7.4), (a, 7.4))


def gpu(p: Part) -> None:
    p.shadow(4, 24, 62)
    p.rect("contacts", "y", 17, -28, -24, 18, -17)
    for index in range(11):
        p.line("hair", "y", 17, (-24 + index * 4, -23.4), (-24 + index * 4, -18))
    p.slab(-46, -17, -18, 92, 34, 17, 5, "satin")
    p.rect("mark", "y", 17, -39, -12.5, -8, -6, 2)
    with p.detail():
        p.wells("gap", "y", 17, *(rounded(-2 + index * 4.4, -13.5, 0.2 + index * 4.4, -5.5, 1.1) for index in range(9)))
    for x in (-22, 21):
        p.wells("bay", "z", -1, circle(x, 0, 15.4, 30))
        blades = []
        for blade in range(7):
            angle = blade * 2 * math.pi / 7
            curve = [(5 + step * 1.7, (step / 5) ** 1.4 * 0.85) for step in range(6)]
            blades.append([(x + r * math.cos(angle + t), r * math.sin(angle + t)) for r, t in curve])
        for style in ("fan", "fan-light"):
            for blade in blades:
                p.line(style, "z", -1, *blade)
        p.dot("contact", "z", -1, x + 0.6, 0.8, 6.6)
        p.dot("mark", "z", -1, x, 0, 5)


def memory(p: Part) -> None:
    p.shadow(4, 32, 56)
    for y, active in ((-16, False), (10, True)):
        p.panel(-44, y - 2, -26, 88, 4, 42, 2.5, "board")
        chips = [-39 + index * 20.4 for index in range(4)]
        for x in chips:
            p.rect("contact", "y", y + 2, x + 0.4, -12.6, x + 17.8, 9.4, 1.8)
        for index, x in enumerate(chips):
            p.rect("mark" if active and index < 2 else "die", "y", y + 2, x, -11, x + 16.4, 10, 1.6)
        for index in range(14):
            if index != 8:
                p.rect("contacts", "y", y + 2, -40 + index * 5.8, -25, -36.4 + index * 5.8, -17.5)


def storage(p: Part) -> None:
    p.shadow(0, 34, 48)

    def around(radius: float, start: int, stop: int, step: int, z: float) -> list[Point]:
        turns = [math.radians(a) for a in range(start, stop, step)]
        return [project(radius * math.cos(a), radius * math.sin(a), z) for a in turns]

    for level in range(3):
        z = -35 + level * 21
        if level:
            p.cylinder(0, 0, z - 4, 30, 4, "polished")
        p.cylinder(0, 0, z, 33, 17)
        p.add("mark-line", around(33, 72, 112, 5, z + 7), closed=False)
        p.add("hair", around(33, 4, 28, 6, z + 7), closed=False)
    p.wells("bay", "z", 24, circle(0, 0, 25, 32))
    p.dot("ceramic", "z", 24, 0, 0, 23.4)


def server(p: Part) -> None:
    p.shadow(0, 38, 56)
    for unit in range(4):
        z = -40 + unit * 17
        if unit:
            p.slab(-24, -26, z - 2, 48, 52, 2, 2, "polished")
        p.slab(-26, -28, z, 52, 56, 15, 3, "satin" if unit == 3 else "ceramic")
        p.wells("bay", "y", 28, rounded(-21.5, z + 3, 8, z + 12, 1.5))
        with p.detail():
            for line in range(4):
                p.rect("ceramic", "y", 28, -20.4 + line * 7, z + 4, -14.6 + line * 7, z + 11, 0.8)
        p.dot("mark", "y", 28, 15.5, z + 7.5, 2.8)
        with p.detail():
            p.wells("gap", "x", 26, *(rounded(-20 + index * 8.6, z + 4, -15 + index * 8.6, z + 10.6, 1) for index in range(5)))


def cloud(p: Part) -> None:
    p.shadow(4, 38, 50)
    puffs = [circle(-22, -8, 16.5, 28), circle(25, -7, 17, 28), circle(2, 5, 24, 28)]
    lobes = [rounded(-38.5, -24.5, 42, -4, 10), *puffs]
    # Contours first, so that none shows inside the joined shape.
    solids = [hull(p.on("y", 11, lobe) + p.on("y", -11, lobe)) for lobe in lobes]
    outline = "".join(p.path(solid) for solid in solids)
    p.raw(fill("none", CONTOUR), outline)
    p.raw(fill("url(#nf-ceramic-turn)"), outline)
    faces = [hull(p.on("y", 11, lobe)) for lobe in lobes]
    p.raw(fill("none", CONTOUR), "".join(p.path(face) for face in faces))
    p.raw(fill("url(#nf-clay)"), "".join(p.path(face) for face in faces))
    p.add("puff", faces[1])
    p.add("puff", faces[3])
    p.rect("mark", "y", 11, -22, -17.5, -11, -10, 2.4)
    p.wells("patch", "y", 11, *(rounded(-7 + index * 14, -17.5, 3 + index * 14, -10, 2.4) for index in range(2)))


def battery(p: Part) -> None:
    p.shadow(0, 44, 40)
    p.slab(-22, -18, -45, 44, 36, 76, 9)
    p.seat(-9, -8, 31, 18, 16, 5)
    p.slab(-9, -8, 31, 18, 16, 7, 5, "polished")
    p.wells("silver", "y", 18, rounded(-13.5, -38, 13.5, 24, 5))
    for level in range(4):
        p.rect("mark" if level < 2 else "pale", "y", 18, -10, -34.5 + level * 14, 10, -23.5 + level * 14, 2.4)


# --- ideas --------------------------------------------------------------------


def model(p: Part) -> None:
    p.shadow(0, 30, 60)
    nodes = [(-16 + column * 16, -16 + row * 16) for column in range(3) for row in range(3)]
    for level in range(3):
        z = -28 + level * 22
        glass = level == 1
        if glass:
            p.seat(-28, -28, z - 17, 56, 56, 6, (-30, -30, 30, 30, 6))
        p.slab(-30, -30, z, 60, 60, 5, 6, "frosted" if glass else "ceramic")
        if glass:
            # Nodes of the sheet below show through, diffused, where the eye meets them.
            for x, y in nodes:
                if max(x, y) + 22 < 26:
                    p.dot("veil", "z", z + 5, x + 22, y + 22, 7)
        if level:
            links = ((0, 4), (4, 6), (2, 4), (4, 8), (1, 5), (3, 7)) if glass else ((0, 4), (4, 2), (3, 7))
            for start, end in links:
                p.line("groove", "z", z + 5, nodes[start], nodes[end])
        for index, (x, y) in enumerate(nodes):
            on = glass or (index // 3 + index % 3 + level) % 3 == 0
            p.dot("contact", "z", z + 5, x + 0.8, y + 0.8, 5)
            p.dot("mark" if on else "patch", "z", z + 5, x, y, 4)


def data(p: Part) -> None:
    p.shadow(0, 18, 62)
    sheets = ((3, -3), (-2, 2), (0, 0))
    for level, (dx, dy) in enumerate(sheets):
        if level:
            under, over = sheets[level - 1]
            p.seat(-26 + dx, -34 + dy, -29 + level * 9, 52, 68, 3, (-26 + under, -34 + over, 26 + under, 34 + over, 3))
        p.slab(-26 + dx, -34 + dy, -24 + level * 9, 52, 68, 4, 3)
    for row, width in enumerate((30, 38, 34)):
        p.line("ink", "z", -2, (-18, -26 + row * 7), (-18 + width, -26 + row * 7))
    for column, height in enumerate((10, 20, 14, 28, 22)):
        x = -18 + column * 8
        p.rect("mark" if column == 3 else "patch", "z", -2, x, 28 - height, x + 5.8, 28, 1.4)
    p.line("groove", "z", -2, (-19, 30), (21, 30))


def code(p: Part) -> None:
    p.shadow(4, 40, 52)
    p.panel(-42, -4, -34, 84, 8, 68, 7)
    p.wells("dark", "y", 4, rounded(-37, -29, 37, 17, 4))
    p.dot("mark", "y", 4, -33, 25.5, 2.6)
    p.wells("patch", "y", 4, circle(-25, 25.5, 2.6), circle(-17, 25.5, 2.6))
    p.wells("pale", "y", 4, rounded(-6, 23, 34, 28, 2.4))
    lines = (
        ("mark", 10, -31, 17), ("code", 10, -11, 28), ("code", 1, -24, 24), ("comment", 1, 3, 15),
        ("comment", -8, -24, 13), ("code", -8, -8, 28), ("mark", -17, -31, 21), ("code", -25, -31, 10),
    )
    for style, z, x, width in lines:
        p.rect(style, "y", 4, x, z, x + width, z + 4.2, 1.8)


def dial(p: Part) -> None:
    p.shadow(5, 45, 40)
    p.extrude(circle(0, 0, 42, 40), -7, 7, "bezel")
    p.wells("ceramic", "y", 7, circle(0, 0, 36.5, 36))


def crystal(p: Part) -> None:
    """A trace of the cover glass, on the lit side and opposite it."""
    for style, start, stop in (("glare-arc", 112, 148), ("caustic", 296, 336)):
        turns = [math.radians(start + (stop - start) * i / 6) for i in range(7)]
        p.line(style, "y", 7, *((34.4 * math.cos(t), 34.4 * math.sin(t)) for t in turns))


def hub(p: Part) -> None:
    p.dot("contact", "y", 7, 0.8, -1.2, 6.4)
    p.dot("polished", "y", 7, 0, 0, 5.2)
    p.dot("mark", "y", 7, 0, 0, 3.2)


def gauge(p: Part) -> None:
    dial(p)
    for index in range(17):
        angle = math.radians(215 - index * 15.625)
        major = index % 2 == 0
        style = "mark-line" if major and index > 10 else "tick" if major else "hair"
        p.line(style, "y", 7, *((r * math.cos(angle), r * math.sin(angle)) for r in (25 if major else 28, 31)))
    p.line("hand", "y", 7, (-5, -5), (18, 16))
    hub(p)
    p.wells("patch", "y", 7, rounded(-10, -25, 10, -17, 2))
    crystal(p)


def clock(p: Part) -> None:
    dial(p)
    for hour in range(12):
        angle = math.radians(hour * 30)
        inner = 28 if hour % 3 else 25
        p.line("tick", "y", 7, *((r * math.cos(angle), r * math.sin(angle)) for r in (inner, 31.4)))
    p.line("hand", "y", 7, (0, 0), (0, 23))
    p.line("mark-line", "y", 7, (0, 0), (15, -9))
    hub(p)
    crystal(p)


def check(p: Part) -> None:
    dial(p)
    p.line("mark-thick", "y", 7, (-15, 0), (-4, -13), (17, 13))
    crystal(p)


def lock(p: Part) -> None:
    p.shadow(0, 40, 46)
    arch = [(16 * math.cos(math.radians(a)), 20 + 16 * math.sin(math.radians(a))) for a in range(0, 181, 12)]
    for style, shift in (("shackle-edge", 0), ("shackle", 0), ("shackle-warm", 0.7), ("shackle-light", 1.2)):
        p.line(style, "y", 0, *((x - shift, z + shift) for x, z in ((16, 0), *arch, (-16, 0))))
    p.slab(-28, -15, -42, 56, 30, 46, 8)
    p.dot("polished", "y", 15, 0, -18, 13)
    p.dot("mark", "y", 15, 0, -14.5, 5.6)
    p.rect("mark", "y", 15, -2.4, -27, 2.4, -15, 1.6)


def user(p: Part) -> None:
    p.shadow(3, 40, 46)
    shoulders = [(36 * math.cos(math.radians(a)), 38 + 9 * math.sin(math.radians(a))) for a in range(0, 181, 12)]
    arch = [(-36, 30)] + [(36 * math.cos(math.radians(a)), 24 - 25 * math.sin(math.radians(a))) for a in range(180, -1, -12)] + [(36, 30)]
    p.add("ball", shoulders + arch)
    for reach in (15, 11, 7):
        p.add("contact", [(x + 1, 6.5 + y * 0.32) for x, y in circle(0, 0, reach, 24)])
    p.add("mark", [(-11, 1), (0, 19), (11, 1), (6, 3.6), (0, 4.4), (-6, 3.6)])
    p.sphere(0, -22, 20)


def spectrum(p: Part) -> None:
    p.shadow(0, 26, 60)
    p.slab(-44, -17, -30, 88, 34, 6, 5)
    for index, height in enumerate((8, 15, 40, 54, 34, 13, 22, 9)):
        p.seat(-39 + index * 10, -9, -24, 6.4, 18, 1.6)
        p.slab(-39 + index * 10, -9, -24, 6.4, 18, height, 1.6, "mark" if index in (2, 3, 4) else "ceramic")


def switch(p: Part) -> None:
    """The chooser: one way in, two ways out."""
    p.shadow(0, 12, 60)
    p.slab(-30, -30, -14, 60, 60, 12, 8)
    ways = (((-15, 15), (-1, 1), (3, -17)), ((-1, 1), (17, -3)))
    for way in ways:
        p.line("channel", "z", -2, *way)
    for way in ways:
        p.line("mark-line", "z", -2, *way)
    for x, y in ((-15, 15), (3, -17), (17, -3)):
        p.dot("polished", "z", -2, x, y, 6)
        p.dot("mark", "z", -2, x, y, 3.8)


def layer(p: Part) -> None:
    """One sheet of the exploded stack."""
    p.slab(-32, -32, 0, 64, 64, 6, 7)
    p.wells("silver", "z", 6, rounded(-26, -26, 26, 26, 4))
    for column in range(4):
        p.line("groove", "z", 6, *((-18 + column * 12, y) for y in (-18, 18)))
        p.line("groove", "z", 6, *((x, -18 + column * 12) for x in (-18, 18)))
    for column in range(4):
        for row in range(4):
            p.dot("mark", "z", 6, -18 + column * 12, -18 + row * 12, 3.8)


PARTS: tuple[Callable[[Part], None], ...] = (
    antenna, battery, car, chip, clock, cloud, code, data, drone, gauge, gpu, laptop, lock, memory, model, phone, pin,
    robot, router, satellite, sensor, server, spectrum, storage, tower, user,
    # Fixed roles inside a drawing; the news file cannot name these.
    array, check, layer, switch,
)


# --- sprite -------------------------------------------------------------------


def stops(text: str) -> str:
    """Stops written as "place colour opacity", separated by commas."""
    out = []
    for stop in text.split(", "):
        place, colour, *alpha = stop.split()
        out.append(f'<stop offset="{place}" stop-color="{colour}"' + (f' stop-opacity="{alpha[0]}"' if alpha else "") + "/>")
    return "".join(out)


def linear(name: str, text: str, direction: str = 'x2="1" y2="1"') -> str:
    return f'<linearGradient id="nf-{name}"{" " * bool(direction)}{direction}>{stops(text)}</linearGradient>'


def radial(name: str, text: str, place: str = "") -> str:
    return f'<radialGradient id="nf-{name}"{" " * bool(place)}{place}>{stops(text)}</radialGradient>'


def walls() -> list[str]:
    out = []
    for name, (lit, shaded, turned) in WALLS.items():
        out.append(linear(f"{name}-round", turned, ""))
        for turn in TURNS:
            sides = []
            for text, start, end in ((lit, 0, turn / 10 - 0.02), (shaded, turn / 10 + 0.03, 1)):
                for stop in text.split(", "):
                    place, rest = stop.split(" ", 1)
                    sides.append(f"{start + (end - start) * float(place):.2f}".removesuffix("0") + f" {rest}")
            out.append(linear(f"{name}-{turn}", ", ".join(sides), ""))
    return out


def sprite() -> str:
    down = 'x2=".65" y2="1"'
    defs = [
        # Bodies.
        linear("ceramic", "0 #fdfdfc, .5 #f7f7f5, 1 #e2e4e6", down),
        linear("satin", "0 #c9cdd0, .2 #e9ebec, .46 #f1f2f2, .74 #c3c8cc, .92 #dfe1e3, 1 #c6cace"),
        linear("polished", "0 #c4c6c8, .47 #8e9297, .6 #a8aaae, .8 #cfd1d3, 1 #f2f3f4", 'x2=".25" y2="1"'),
        linear("bezel", "0 #fffefb, .16 #fffcf4, .27 #ede3cf, .34 #b4b7ba, .5 #c4c6c8, .68 #9da1a5, .84 #f2f3f4, 1 #d5d6d7"),
        linear("frosted", "0 #fdfeff .82, .55 #eef4f8 .7, 1 #cfe0ec .78"),
        linear("silver", "0 #f9fcff, .5 #edf4f9, 1 #d9e6ef", 'x2=".3" y2="1"'),
        linear("board", "0 #eef3f5, .6 #dfe8ec, 1 #cddade"),
        linear("clay", "0 #fff, .34 #fafaf8, .68 #e3e5e6, .9 #bec4c8, 1 #d3d7da", 'x2=".9" y2="1"'),
        radial("ball", "0 #fff, .34 #fbfbf9, .66 #e3e5e6, .9 #b9bfc4, 1 #d2d6d9", 'cx=".42" cy=".4" r=".62" fx=".32" fy=".26"'),
        radial("lens", "0 #0f1c33, .5 #1f3559, .82 #4d7198, 1 #a9c6dc", 'cx=".46" cy=".44" r=".58"'),
        linear("ceramic-turn", "0 #f4f5f5, .35 #dfe2e4, .7 #c3c9cd, 1 #b1b8bd", 'x2=".8" y2="1"'),
        linear("polished-turn", "0 #a8aaae, .3 #fffcf4, .42 #ede3cf, .5 #a0a3a7, .8 #cfd1d3, 1 #8e9297", 'x2=".9" y2="1"'),
        linear("satin-turn", "0 #dfe2e4, .3 #f3f4f4, .6 #b9bec3, 1 #a5abb0", 'x2=".9" y2="1"'),
        linear("board-turn", "0 #cddade, 1 #96a6b0", 'x2=".9" y2="1"'),
        # Light over a face.
        radial("pool", "0 #fff, .45 #fff .6, 1 #fff 0", 'cx=".3" cy=".26" r=".62"'),
        linear("sweep", "0 #fff 0, .24 #fff .5, .4 #fff .9, .58 #fff .06, .76 #858a90 .16, .94 #fff .3, 1 #fff 0", 'x1=".1" x2=".75" y2=".6"'),
        linear("sky", "0 #adb1b6, .2 #d6d8da, .55 #fff, .74 #fffcf4, .92 #ede3cf, 1 #e0d5bd", 'x1=".3" x2=".55" y2="1"'),
        linear("sides", "0 #7c9bb1 .55, .12 #b6cedf .22, .3 #fff 0, .72 #fff 0, .9 #b6cedf .28, 1 #7c9bb1 .62", ""),
        linear("gloss", "0 #fff .26, .3 #fff .08, .5 #fff 0, .62 #1d2126 0, 1 #1d2126 .26", down),
        radial("orb", "0 #fff .5, .4 #fff .06, .62 #1d2126 .08, .9 #1d2126 .42, 1 #ede3cf .3", 'cx=".44" cy=".42" r=".6" fx=".32" fy=".26"'),
        radial("puff", "0 #fff .9, .5 #fff .45, 1 #fff 0", 'cx=".34" cy=".28" r=".56"'),
        radial("veil", "0 #7c9bb1 .5, .5 #7c9bb1 .3, 1 #7c9bb1 0"),
        linear("chamfer", "0 #fff, .32 #fff .92, .46 #fff 0, .66 #fff 0, 1 #fff .85", down),
        linear("rim", "0 #fff, .3 #fff .6, .5 #fff .05, .8 #fffcf4 .3, 1 #fffcf4 .85"),
        linear("roll", "0 #a9aeb3 0, .5 #a9aeb3 .05, .82 #979ca1 .34, 1 #a9aeb3 .16"),
        linear("recess", "0 #2b333b .42, .4 #2b333b .1, .6 #2b333b 0"),
        linear("horizon", "0 #fff 0, .18 #fff, .66 #fff .96, 1 #fff 0", ""),
        linear("glare", "0 #fff .8, .2 #fff .5, .38 #fff 0", down),
        linear("bounce", "0 #ede3cf 0, .62 #ede3cf 0, .86 #ede3cf .7, 1 #fffcf4 .4", down),
        linear("edge", "0 #fff .5, .3 #fff .95, .56 #fff .9, .8 #fff .2, 1 #fff .05", ""),
        *walls(),
        radial("floor", "0 #0f121a .24, .5 #0f121a .12, 1 #0f121a 0"),
        radial("under", "0 #0f121a .26, .6 #0f121a .12, 1 #0f121a 0"),
    ]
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
