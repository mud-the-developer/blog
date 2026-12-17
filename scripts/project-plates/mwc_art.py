"""Build the hardware layers. Beam geometry, movement and labels live in the SVGs."""
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

from matter_links import blend, gradient, porcelain, silver, smooth

SCALE = 4
WHITE = (255, 255, 255)
STEEL = (54, 64, 80)


def grid(width, height, cx, cy):
    x = (np.arange(width * SCALE, dtype=np.float32) + 0.5) / SCALE - cx
    y = (np.arange(height * SCALE, dtype=np.float32)[:, None] + 0.5) / SCALE - cy
    return np.zeros((y.size, x.size, 4), np.uint8), x, y


def paint(image, mask, colour):
    image[mask, :3] = np.clip(colour, 0, 255)
    image[mask, 3] = 255


def box(x, y, w, h, radius):
    a, b = abs(x) - (w - radius), abs(y) - (h - radius)
    return np.hypot(a.clip(0), b.clip(0)) + np.minimum(np.maximum(a, b), 0) - radius


def with_shadow(image, footprint):
    shade = Image.fromarray(footprint.astype(np.uint8) * 90)
    shade = shade.filter(ImageFilter.GaussianBlur(4 * SCALE))
    result = Image.new('RGBA', shade.size, (20, 30, 48, 0))
    result.putalpha(shade)
    result.alpha_composite(Image.fromarray(image))
    return result


def mast():
    """The origin is the antenna head, not the foot of the mast."""
    image, x, y = grid(136, 196, 68, 49)
    base = np.hypot(x / 46, (y - 114) / 14)
    side = (np.hypot(x / 46, (y - 122) / 14) <= 1) | ((abs(x) <= 46) & (abs(y - 118) < 4))
    columns = np.nonzero(side)[1]
    paint(image, side, gradient(x[columns], [
        (-46, 56, 63, 76), (-36, 219, 215, 204), (-27, 255, 255, 255),
        (-14, 142, 147, 155), (19, 76, 85, 99), (42, 183, 189, 197), (46, 61, 67, 76)]))
    face = base <= 1
    rim = smooth((base[face] - 0.8) * 7)
    paint(image, face, blend(np.array([182, 190, 202], np.float32), WHITE, rim))

    def tube(a, b, c, d, radius):
        # Project the painted studio onto the round steel struts.
        t = np.clip(((x - a) * (c - a) + (y - b) * (d - b)) / ((c - a)**2 + (d - b)**2), 0, 1)
        u, v = (x - a - t * (c - a)) / radius, (b - y + t * (d - b)) / radius
        depth = 1 - u*u - v*v
        mask = depth >= 0
        metal = silver(u[mask], v[mask], np.sqrt(depth[mask]))
        # The antenna panels shade the top of the lattice.
        shade = 0.36 + 0.52 * (1 - smooth(depth[mask] * 2))
        shade += 0.12 * smooth((60 - y[np.nonzero(mask)[0], 0]) / 24)
        paint(image, mask, blend(metal, STEEL, shade))

    tube(0, 22, 0, 113, 6)
    for sign in (-1, 1):
        tube(10 * sign, 42, -18 * sign, 80, 4.5)
        tube(18 * sign, 80, -29 * sign, 115, 4.5)
        tube(6 * sign, 16, 29 * sign, 115, 6)
    tube(-18, 80, 18, 80, 4)
    tube(-41, 1, 41, 1, 6)

    # Ceramic antenna faces, turned slightly outwards on the two sides.
    for sign in (-1, 1, 0):
        u = x - sign * (34 + 0.14 * y)
        v = y - 9 * abs(sign)
        w = 14 if not sign else 11
        h = 37 if not sign else 30
        edge = box(u, v, w, h, 6)
        paint(image, box(u - 1, v - 2, w + 2, h + 2, 8) <= 0, STEEL)
        mask = edge <= 0
        row = np.nonzero(mask)[0]
        a, b = u[mask] / w, v[row, 0] / h
        nx, ny = 0.44 * a + 0.59 * a**7 + 0.31 * sign, -0.45 * b - 0.65 * b**9
        nz = 1 / np.sqrt(1 + nx*nx + ny*ny)
        ceramic = porcelain(nx * nz, ny * nz, nz)
        paint(image, mask, blend(ceramic, STEEL, 0.43 * smooth(1 + edge[mask] / 2.5)))
    return with_shadow(image, np.hypot((x - 3) / 46, (y - 127) / 13) < 1)


def phone():
    image, x, y = grid(96, 160, 48, 74)
    edge = box(x, y, 35, 65, 12)
    paint(image, box(x + 1, y - 2, 36, 66, 13) <= 0, STEEL)
    mask = edge <= 0
    row, col = np.nonzero(mask)
    light = 0.5 - x[col] / 135 - y[row, 0] / 220
    bezel = gradient(light, [(0, 147, 157, 169), (0.22, 243, 245, 249), (0.4, 138, 144, 150),
                              (0.57, 252, 244, 225), (0.83, 241, 245, 248), (1, 161, 167, 179)])
    display = gradient(light, [(0, 32, 43, 57), (0.6, 9, 18, 31), (0.61, 40, 52, 67), (1, 84, 96, 112)])
    paint(image, mask, blend(bezel, display, smooth(-edge[mask] - 3)))
    paint(image, box(x, y + 52, 9, 2.7, 2.7) <= 0, (9, 12, 19))
    paint(image, box(x, y - 52, 13, 2, 2) <= 0, WHITE)
    return with_shadow(image, np.hypot((x - 3) / 36, (y - 142) / 8) < 1)


def scenes():
    tower, handset = mast(), phone()
    canvas = Image.new('RGBA', (640 * SCALE, 360 * SCALE))

    def place(part, x, y, size):
        anchor = 49 if part is tower else 74
        position = round(x * SCALE - part.width * size / 2), round((y - anchor * size) * SCALE)
        scaled = part.resize((round(part.width * size), round(part.height * size)), Image.Resampling.LANCZOS)
        canvas.alpha_composite(scaled, position)

    def save(name):
        plate = canvas.resize((1280, 720), Image.Resampling.LANCZOS)
        plate.save(Path(__file__).with_name(name))

    # Keep every position fixed between the two policies. Only the beams change.
    for x in (56, 264):
        place(tower, x, 102, 0.68)
    for x in (49, 267):
        place(handset, x, 235, 0.44)
    place(handset, 170, 246, 0.57)
    half = 320 * SCALE
    canvas.paste(canvas.crop((0, 0, half, canvas.height)), (half, 0))
    save('handover.png')

    canvas = Image.new('RGBA', canvas.size)
    place(tower, 320, 198, 1.09)
    place(handset, 121, 140, 0.8)
    # A forecast gets an outline in the SVG, never another observed phone.
    save('forecast.png')


if __name__ == '__main__':
    scenes()
