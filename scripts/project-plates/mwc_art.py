"""Bake two close-ups of the MWC control decisions on transparent paper."""
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

from matter_links import blend, gradient, silver, smooth, studio

# Model space is the 640 × 360 plate. Supersample curved silhouettes and glints.
SCALE = 4
X = (np.arange(640 * SCALE, dtype=np.float32) + 0.5) / SCALE
Y = (np.arange(360 * SCALE, dtype=np.float32)[:, None] + 0.5) / SCALE
WHITE = (255, 255, 255)
BLUE = (65, 106, 195)


def canvas():
    return np.zeros((Y.size, X.size, 4), np.uint8)


def ink(image, mask, rgb):
    image[mask, :3] = np.clip(rgb, 0, 255)
    image[mask, 3] = 255


def shadow(image, mask, dx, dy, radius, opacity):
    matte = Image.fromarray(mask.astype(np.uint8) * 255)
    blur = matte.filter(ImageFilter.GaussianBlur(radius * SCALE))
    shade = Image.new('RGBA', matte.size, (16, 27, 47, 0))
    shade.putalpha(blur.point(lambda a: a * opacity))
    result = Image.fromarray(image)
    result.alpha_composite(shade, (dx * SCALE, dy * SCALE))
    image[:] = result


def box(u, v, w, h, radius):
    """Signed distance to a rounded rectangle given its half-extents."""
    a, b = abs(u) - (w - radius), abs(v) - (h - radius)
    return np.hypot(a.clip(0), b.clip(0)) + np.minimum(np.maximum(a, b), 0) - radius


def wave(image, active):
    # Three folds of the same signal. Only the silver end is cut short of the phone.
    if active:
        phase = (X - 454) / 74
        centre = 154 + 64 * np.cos(phase)
        spread = 46 + 19 * np.sin(phase - 0.55)
        stop = 349 - X
    else:
        phase = (X - 84) / 67
        centre = 130 + 58 * np.cos(phase)
        spread = 47 - 13 * np.sin(phase)
        stop = X - 169 + 0.26 * (Y - 168)
    height = (Y - centre) / spread
    fold = np.clip(np.rint(height), -1, 1)
    half = np.where(fold == 0, 0.575, 0.19).astype(np.float32)
    offset = height - fold
    distance = (abs(offset) - half) * spread
    end = np.hypot((distance + 4).clip(0), (stop + 4).clip(0))
    mask = end <= 4
    shadow(image, mask, 0, 12, 9, 0.15)
    cols = np.nonzero(mask)[1]
    cross = offset[mask] / half[mask]
    turn = phase[cols] + fold[mask] * 0.16
    # The softbox travels across, rather than along, the twisting face.
    slope = 0.3 * cross + 0.66 * np.sin(turn - 0.45) + 0.44 * cross**9
    nx = -0.54 * np.sin(turn) + 0.18 * cross
    nz = 1 / np.sqrt(1 + slope**2 + nx**2)
    nx, ny = nx * nz, -slope * nz
    _, _, horizon = studio(nx, ny, nz)
    if active:
        surface = gradient(horizon, [(-1, 29, 161, 142), (-0.57, 0, 77, 73), (-0.2, 3, 99, 90),
                                     (0.18, 0, 152, 127), (0.55, 32, 194, 156), (1, 0, 96, 91)])
        surface = blend(surface, [221, 255, 244], 0.58 * np.exp(-((horizon - 0.63) / 0.09)**2))
    else:
        surface = silver(nx, ny, nz)
        surface = blend(surface, [53, 64, 82], 0.53 * smooth((0.14 - horizon) / 0.35))
    rim = end[mask]
    surface = blend(surface, WHITE, smooth((rim - 1.8) / 1.55) * (0.6 - 0.36 * cross))
    surface = blend(surface, [15, 40, 53], 0.72 * smooth((rim - 3.2) / 0.7))
    ink(image, mask, surface)


def phone_rail(image, u, v, distance):
    # Intersect the viewing ray with the straight rails, then their quarter circles.
    # In the phone's plane the back cover is offset by (13, 17) from the display.
    rows, cols = np.nonzero((distance > 0) & (distance < 22))
    a, b = u[rows, cols], v[rows, cols]
    t = np.maximum((a - 95) / 13, (b - 181) / 17)
    cu = np.sign(a - 13 * t) * 59
    cv = np.sign(b - 17 * t) * 145
    corner = (abs(a - 13 * t) > 59) & (abs(b - 17 * t) > 145)
    x, y = a[corner] - cu[corner], b[corner] - cv[corner]
    delta = 36**2 * (13**2 + 17**2) - (17*x - 13*y)**2
    t[corner] = np.where(delta > 0, (13*x + 17*y - np.sqrt(delta.clip(0))) / (13**2 + 17**2), -1)
    visible = (t >= 0) & (t <= 1)
    t = t[visible]
    x, y = a[visible] - t * 13, b[visible] - t * 17
    turn = np.arctan2(np.sign(y) * (abs(y) - 145).clip(0), np.sign(x) * (abs(x) - 59).clip(0))
    panel = 0.14 * np.cos(y / 68) + 0.11 * np.sin(x / 34) + 0.39 * turn - 0.42
    rail = gradient(panel, [(-1, 92, 99, 109), (-0.74, 251, 251, 247), (-0.62, 189, 189, 189),
                            (-0.35, 141, 150, 153), (-0.18, 82, 89, 99), (0, 255, 255, 255),
                            (0.09, 201, 203, 209), (0.32, 139, 144, 151), (0.65, 245, 238, 219)])
    rail = blend(rail, WHITE, 0.75 * np.exp(-((t - 0.14) / 0.07)**2))
    rail = blend(rail, [34, 37, 45], 0.82 * (smooth((t - 0.76) / 0.22) + smooth((0.09 - t) / 0.08)))
    # Antenna isolators and a recessed side key on the long rail.
    rail[(abs(abs(y) - 134) < 1.7) & (x > 94)] *= 0.49
    button = box(y + 49, (t - 0.51) * 21, 25, 4, 3.9)
    key = (button < 0) & (x > 94)
    rail[key] = gradient(t[key], [(0.35, 38, 44, 49), (0.42, 252, 253, 250),
                                  (0.58, 153, 162, 164), (0.64, 40, 43, 52)])
    port = box(x, (t - 0.52) * 21, 11, 3.7, 3.5)
    grille = np.hypot((abs(x) - 25 + 3) % 6 - 3, (t - 0.52) * 21)
    holes = (abs(x) > 22) & (abs(x) < 52) & (grille < 1.85)
    rail[(y > 180) & ((port < 0) | holes)] = (27, 31, 37)
    image[rows[visible], cols[visible], :3] = rail
    image[rows[visible], cols[visible], 3] = 255


def handover():
    image = canvas()
    wave(image, False)
    wave(image, True)
    # Oblique view of just the handset changing sites. All details share the projection.
    u = (0.65 * (X - 311) + 0.53 * (Y - 169)) / 0.6944
    v = (0.84 * (Y - 169) - 0.28 * (X - 311)) / 0.6944
    face = box(u, v, 95, 181, 36)
    shadow(image, face <= 0, 10, 29, 14, 0.24)
    shadow(image, face <= 0, 4, 20, 5, 0.22)
    phone_rail(image, u, v, face)
    mask = face <= 0
    x, y, edge = u[mask], v[mask], -face[mask]
    light = -0.45 * x / 95 - 0.55 * y / 181
    glass = gradient(light, [(-1, 24, 49, 53), (-0.54, 11, 23, 30), (0.25, 17, 23, 32),
                             (0.66, 34, 45, 57), (1, 53, 63, 75)])
    softbox = smooth((light - 0.27 + 0.08 * (y / 181)**2) / 0.022)
    glass = blend(glass, [166, 180, 200], 0.23 * softbox * (1 - light * 0.57))
    glass[edge < 9] = [10, 13, 18]
    bevel = gradient(edge, [(0, 63, 70, 80), (1.1, 223, 226, 225), (2.7, 249, 246, 237),
                            (3.4, 119, 124, 132), (4.2, 18, 21, 27), (6, 10, 13, 18)])
    glass = blend(glass, bevel, smooth((6 - edge) / 0.5))
    glass = blend(glass, WHITE, 0.6 * np.exp(-((edge - 5.6) / 0.75)**2) * smooth(light + 0.44))
    glass[box(x, y + 157, 21, 5.6, 5.6) <= 0] = (5, 8, 11)
    glass[np.hypot(x - 15, y + 157) < 2.9] = (46, 59, 76)
    glass[box(x, y - 161, 34, 1.9, 1.9) <= 0] = (232, 236, 238)
    # A signal glyph, not a power reading. Keep it above the reflected softbox.
    for i in range(4):
        height = 12 + 11 * i
        bar = box(x - (i - 1.5) * 27, y - 44 + height, 10.6, height, 5.7) <= 0
        glass[bar] = gradient(y[bar], [(-46, 161, 255, 224), (44, 50, 211, 172)])
    ink(image, mask, glass)
    return image


def report(image, cx, cy, radius, *, last=False):
    # Each solid bearing stands for a received position. Leave the gap empty.
    x, y = (X - cx) / radius, (cy - Y) / radius
    distance = x*x + y*y
    mask = distance <= 1
    shadow(image, mask, 5, 13, 9, 0.19)
    shadow(image, distance < 0.53, 3, 16, 5, 0.24)
    if last:
        ink(image, (distance > 1.37) & (distance < 1.68), BLUE)
    rows, cols = np.nonzero(mask)
    nx, ny, nz = x[cols], y[rows, 0], np.sqrt(1 - distance[mask])
    surface = silver(nx, ny, nz)
    rx, _, horizon = studio(nx, ny, nz)
    # The dark studio flag narrows around the shoulder of the silver.
    flag = smooth((-0.045 - horizon) / 0.17) * smooth((horizon + 0.52 + 0.35 * rx) / 0.31)
    surface = blend(surface, [17, 29, 52], 0.62 * flag)
    surface = blend(surface, WHITE, 0.56 * smooth((horizon - 0.4) / 0.52))
    surface = blend(surface, [115, 144, 182], 0.36 * smooth(rx - 0.2))
    surface = blend(surface, [67, 77, 102], 0.45 * smooth((0.42 - nz) / 0.23))
    ink(image, mask, surface)


def lens(image, radius, u, v):
    # Round cross-section swept along the tilted diamond. The glass surrounds an
    # open centre; opposite sides of its lip displace the same clean scene.
    mask = abs(radius - 67) < 21
    rows, cols = np.nonzero(mask)
    t = (radius[mask] - 67) / 21
    a, b = u[mask]**5, v[mask]**5
    gx, gy = 0.95 * a - 0.75 * b, a + b
    k = t / np.hypot(gx, gy)
    nx, ny, nz = gx * k, -gy * k, np.sqrt(1 - t*t)
    shift = 24 * SCALE * nz**2
    sample_x = np.rint(cols + shift * nx).astype(int)
    sample_y = np.rint(rows - shift * ny).astype(int)
    behind = image[sample_y, sample_x].astype(np.float32)
    rx, _, horizon = studio(nx, ny, nz)
    ice = gradient(nz, [
        (0, 46, 75, 122), (0.2, 130, 170, 204), (0.28, 76, 115, 158),
        (0.47, 154, 194, 227), (0.68, 203, 225, 244), (1, 224, 237, 250),
    ])
    ice = blend(ice, [62, 107, 181], 0.46 * smooth((-t - 0.45) / 0.4))
    ice = blend(ice, [80, 116, 161], 0.62 * np.exp(-((horizon - 0.81) / 0.11)**2))
    # Reflected softbox, a narrow glint on the turn and a return on the inner lip.
    light = 0.74 * smooth((horizon - 0.49) / 0.16) * smooth((0.74 - horizon) / 0.07)
    light += 0.98 * np.exp(-((horizon + 0.02) / 0.042)**2) * smooth(0.94 - 0.6 * rx)
    light += 0.9 * np.exp(-((nz - 0.38 - 0.12 * ny) / 0.045)**2) * (0.55 + 0.43 * ny)
    light += 0.94 * np.exp(-((nz - 0.18) / 0.064)**2) * (0.61 - 0.34 * nx)
    light = np.minimum(1, light)
    density = 0.17 + 0.82 * smooth((1 - nz) * 1.57)
    density += light * (1 - density)
    ice = blend(ice, WHITE, light / density)
    alpha = density + (1 - density) * behind[:, 3] / 255
    image[mask, :3] = blend(behind[:, :3], ice, density / alpha)
    image[mask, 3] = 255 * alpha


def forecast():
    image = canvas()
    x, y = X - 454, Y - 165
    # The forecast is not a fourth fix. Both off-frame sites aim at its centre.
    for sx, sy in [(-335, -165), (-219, 195)]:
        distance = abs(x * sy - y * sx) / np.hypot(sx, sy)
        ink(image, (x < 0) & (distance < 4.6 + 0.008 * x), BLUE)

    def track(x):
        return 165 + 132 * (abs(x - 454) / 410)**2.4

    reports = [(46, 26), (117, 35), (215, 45)]
    last = reports[-1][0]
    path = (X >= reports[0][0]) & (X < 454) & ((X <= last) | (X % 24 < 14))
    ink(image, path & (abs(Y - track(X)) < 2.6), [103, 121, 148])
    for cx, size in reports:
        report(image, cx, track(cx), size, last=cx == last)

    # The diamond is a sixth-order superellipse seen at an angle.
    u, v = (0.95 * x + y) / 1.7, (y - 0.75 * x) / 1.7
    radius = np.cbrt(np.hypot(u**3, v**3))
    shadow(image, abs(radius - 67) < 20, 7, 17, 11, 0.18)
    shadow(image, radius < 36, 5, 14, 8, 0.28)
    lens(image, radius, u, v)

    # Set the film's hollow forecast mark on the face, clear of the glass.
    mask = radius <= 36
    r = radius[mask] / 36
    a, b = u[mask] / 36, v[mask] / 36
    light = -0.16 * a - 0.55 * b - 0.22 * a**5 - 0.24 * b**5
    enamel = gradient(light, [(-1, 11, 32, 101), (-0.32, 27, 70, 174), (0.08, 42, 96, 220),
                              (0.45, 82, 144, 254), (1, 173, 214, 250)])
    glint = 0.9 * np.exp(-((r - 0.952) / 0.02)**2) * smooth(light + 0.66)
    enamel = blend(enamel, [186, 231, 255], glint)
    enamel = blend(enamel, [7, 32, 91], smooth((r - 0.965) / 0.04))
    enamel[abs(r - 0.49) < 0.074] = WHITE
    ink(image, mask, enamel)
    return image


def save(name, image):
    plate = Image.fromarray(image).resize((1280, 720), Image.Resampling.LANCZOS)
    plate.save(Path(__file__).with_name(name))


if __name__ == '__main__':
    save('handover.png', handover())
    save('forecast.png', forecast())
