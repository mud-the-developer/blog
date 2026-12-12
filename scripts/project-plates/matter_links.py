"""Bake the transparent artwork for the Matter Design plate. No browser runtime."""
from math import ceil, cos, radians, sin, tau
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

# Radius of the circular sweep is one. Work at twice the final resolution.
WIDTH, HEIGHT = 2560, 1440
STEP = 5.81 / WIDTH
TUBE = 0.318
X = (np.arange(WIDTH, dtype=np.float32) + 0.5 - WIDTH / 2) * STEP
Y = (HEIGHT / 2 - 0.5 - np.arange(HEIGHT, dtype=np.float32)) * STEP


def link(index):
    """Centre and two unit axes. Adjacent links lie in perpendicular planes."""
    roll, yaw, tilt = map(radians, (12, 26, -56 if index == 1 else 34))
    along = np.array([cos(roll) * cos(yaw), sin(roll) * cos(yaw), sin(yaw)], np.float32)
    up = np.array([-sin(roll), cos(roll), 0], np.float32)
    across = up * cos(tilt) + np.cross(along, up) * sin(tilt)
    return (index - 1) * 1.327 * along, along, across


def front(pose):
    # Sweep a ball round the link. Keep the nearest depth, including at crossings.
    centre, u, v = pose
    depth = np.full((HEIGHT, WIDTH), -np.inf, np.float32)
    radius = ceil(TUBE / STEP) + 1
    for angle in np.linspace(0, tau, ceil(tau / (2 * STEP)), endpoint=False):
        x, y, z = centre + u * cos(angle) + v * sin(angle)
        col, row = round((x - X[0]) / STEP), round((Y[0] - y) / STEP)
        rows = slice(row - radius, row + radius + 1)
        cols = slice(col - radius, col + radius + 1)
        face = depth[rows, cols]
        height = TUBE**2 - (X[cols] - x)**2 - (Y[rows, None] - y)**2
        inside = height >= 0
        np.sqrt(height, where=inside, out=height)
        np.maximum(face, z + height, where=inside, out=face)
    return depth


def section(points, pose):
    """Vector from the nearest point on the circular axis to each sample."""
    centre, u, v = pose
    p = points - centre
    a, b = p @ u, p @ v
    return p - (a[:, None] * u + b[:, None] * v) / np.hypot(a, b)[:, None]


def gradient(position, stops):
    axis, *channels = zip(*stops)
    return np.stack([np.interp(position, axis, c) for c in channels], axis=1).astype(np.float32)


def smooth(x):
    t = np.clip(x, 0, 1)
    return t * t * (3 - 2 * t)


def blend(base, colour, fraction):
    return base + (np.asarray(colour, np.float32) - base) * fraction[:, None]


def porcelain(nx, ny, nz):
    light = -0.46 * nx + 0.76 * ny + 0.45 * nz
    body = gradient(light, [(-1, 157, 162, 168), (-0.35, 202, 204, 209),
                            (0.22, 221, 222, 222), (0.57, 246, 246, 242), (1, 255, 255, 255)])
    body = blend(body, [251, 251, 249], 0.36 * (1 - nz)**3)
    return blend(body, [150, 154, 162], 0.73 * (1 - nz)**9)


def studio(nx, ny, nz):
    # Reflection of the orthographic viewing direction in the curved surface.
    rx, ry, rz = 2 * nx * nz, 2 * ny * nz, 2 * nz**2 - 1
    return rx, ry, 0.86 * ry - 0.42 * rx + 0.28 * rz


def silver(nx, ny, nz):
    rx, ry, horizon = studio(nx, ny, nz)
    # Silver floor, a narrow white glint and a warm falloff on the lit side only.
    metal = gradient(horizon, [
        (-1.05, 243, 244, 246), (-0.88, 215, 217, 221), (-0.59, 178, 179, 181),
        (-0.28, 168, 170, 174), (-0.127, 140, 145, 154), (-0.074, 156, 159, 164),
        (-0.022, 255, 254, 249), (-0.004, 255, 255, 255), (0.025, 225, 204, 167),
        (0.2, 237, 222, 192), (0.47, 255, 253, 246), (0.55, 255, 255, 255),
        (0.76, 210, 213, 215), (0.94, 158, 161, 166), (1.08, 184, 187, 192),
    ])
    metal = blend(metal, [255, 255, 255], 0.68 * np.exp(-((rx + 0.85) / 0.04)**2) * smooth(ry + 0.37))
    metal = blend(metal, [211, 212, 213], 0.23 * smooth((rx - 0.34) / 0.63))
    metal = blend(metal, [255, 255, 255], smooth((0.22 - nz) / 0.16) * (0.48 + 0.42 * ny))
    return blend(metal, [114, 118, 132], 0.92 * (1 - nz)**7)


def glass(image, rows, cols, nx, ny, nz):
    # Displace the actual ruling and the silver behind the glass, never the highlights.
    shift = TUBE * (0.22 + 0.93 * (1 - nz)**0.71) / STEP
    u = np.clip(np.rint(cols + nx * shift).astype(int), 0, WIDTH - 1)
    v = np.clip(np.rint(rows - ny * shift).astype(int), 0, HEIGHT - 1)
    behind = image[v, u]
    rx, _, horizon = studio(nx, ny, nz)
    ice = gradient(nz, [
        (0, 63, 91, 121), (0.12, 94, 122, 151), (0.21, 198, 221, 239),
        (0.33, 114, 149, 183), (0.47, 175, 205, 228), (0.63, 194, 217, 234),
        (0.83, 229, 240, 250), (1, 227, 239, 248),
    ])
    ice = blend(ice, [75, 116, 159], (0.46 + 0.19 * nx) * smooth((0.74 - nz) / 0.4))
    ice = blend(ice, [113, 149, 180], 0.56 * np.exp(-((horizon - 0.79) / 0.085)**2))
    light = 0.65 * smooth((horizon - 0.5) / 0.125) * (1 - smooth((horizon - 0.73) / 0.038))
    light += 0.96 * np.exp(-((horizon + 0.018) / 0.038)**2) * smooth((1.2 - rx) * 0.76)
    light += 0.8 * np.exp(-((nz - 0.38 - 0.065 * ny) / 0.038)**2) * (0.55 + 0.45 * ny)
    light += 0.94 * np.exp(-((nz - 0.17) / 0.068)**2) * (0.65 - 0.33 * nx)
    light = np.minimum(1, light)
    density = 0.19 + 0.79 * smooth((1 - nz) * 1.53)
    density += light * (1 - density)
    ice = blend(ice, [255, 255, 255], light / density)
    alpha = density + (1 - density) * behind[:, 3] / 255
    image[rows, cols, :3] = blend(behind[:, :3], ice, density / alpha)
    image[rows, cols, 3] = 255 * alpha


def penumbra(mask, radius):
    matte = Image.fromarray(mask.astype(np.uint8) * 255)
    return np.asarray(matte.filter(ImageFilter.GaussianBlur(radius / STEP)))


def paint():
    links = [link(i) for i in range(3)]
    depths = [front(pose) for pose in links]
    image = np.zeros((HEIGHT, WIDTH, 4), np.float32)
    image[:, :, :3] = [31, 36, 49]
    for index, depth in enumerate(depths):
        dx = round((0.03 + 0.02 * index) / STEP)
        dy = round((0.06 + 0.025 * index) / STEP)
        shadow = penumbra(np.isfinite(depth), 0.07 + 0.045 * index)
        image[dy:, dx:, 3] += shadow[:-dy, :-dx] * (0.15, 0.12, 0.075)[index]
    for line in (-0.125, 0, 0.125):
        image[np.abs(Y - line) < 0.016] = [73, 111, 188, 255]

    # The glass needs a complete view of the two opaque surfaces underneath it.
    for index, depth in enumerate(depths):
        visible = np.isfinite(depth)
        for other in range(2):
            if other != index:
                visible &= depth > depths[other]
        rows, cols = np.where(visible)
        points = np.stack([X[cols], Y[rows], depth[rows, cols]], axis=1)
        normal = section(points, links[index])
        normal /= np.linalg.norm(normal, axis=1, keepdims=True)
        if index == 2:
            glass(image, rows, cols, *normal.T)
            continue
        colour = (porcelain if index == 0 else silver)(*normal.T)
        neighbour = links[1 - index]
        gap = np.linalg.norm(section(points, neighbour), axis=1) - TUBE
        toward_light = points + np.array([-0.16, 0.25, 0.2], np.float32)
        clearance = np.linalg.norm(section(toward_light, neighbour), axis=1) - TUBE
        shade = 0.23 * np.exp(-5 * gap) + 0.15 * np.exp(-6 * np.maximum(clearance, 0))
        for other, layer in enumerate(depths):
            if other != index:
                shade += penumbra(layer > depth, 0.134)[rows, cols] * (0.28 if other == 2 else 0.53) / 255
        image[rows, cols, :3] = colour * (1 - shade[:, None])
        image[rows, cols, 3] = 255
    return Image.fromarray(np.clip(image, 0, 255).astype(np.uint8)).resize((1280, 720), Image.Resampling.LANCZOS)


if __name__ == '__main__':
    paint().save(Path(__file__).with_name('matter-links.png'))
