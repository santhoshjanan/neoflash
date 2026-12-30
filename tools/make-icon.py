# Draws the NeoFlash icon, a galaxy in the shape of a nautilus, and writes it to assets.
# Run from the repository: python tools/make-icon.py [folder]. It needs numpy and Pillow.
import io
import struct
import sys

import numpy as np
from PIL import Image, ImageDraw

GROWTH = 3.0  # How much wider the shell gets in one turn, as in a real nautilus.
END = 0.13  # Where the shell opens, in turns from the right, anticlockwise.
TURN = 2 * np.pi


def wall(t, far):
    """The radius of the outer wall after `t` turns, where `far` is the last."""
    return GROWTH ** (t - far)


def light(a, power=1.0):
    return np.exp(-np.abs(a) ** 2 * power)


def blur(image, sigma):
    n = image.shape[0]
    f = np.fft.fftfreq(n)[:, None] ** 2 + np.fft.rfftfreq(n)[None, :] ** 2
    keep = np.exp(-2 * np.pi**2 * sigma**2 * f)
    return np.fft.irfft2(np.fft.rfft2(image) * keep, s=image.shape)


def clouds(n, rng, first=3, octaves=6):
    out = np.zeros((n, n))
    for o in range(octaves):
        out += blur(rng.standard_normal((n, n)), n / (first * 2**o) / 4) * n / (first * 2**o) * 0.55**o
    out -= out.min()
    return out / out.max()


# From the core outward.
STOPS = [0.0, 0.30, 0.52, 0.72, 0.88, 1.0]
COLOURS = np.array(
    [[1.0, 0.80, 0.42], [1.0, 0.52, 0.16], [1.0, 0.22, 0.24], [0.74, 0.16, 0.72], [0.26, 0.24, 1.0], [0.12, 0.52, 1.0]]
)


def colour(s):
    return np.stack([np.interp(s, STOPS, COLOURS[:, i]) for i in range(3)], -1)


def draw(size, chambers, line, stars, scale=4):
    """`line` is the weight of the walls. Small icons need fewer chambers and heavier lines."""
    n = max(round(size * scale), 768)
    rng = np.random.default_rng(1868)
    turns = 4.0
    far = turns + END
    # The shell is not round about its core, so place it by its own edges.
    t = np.linspace(far - 1, far, 2000)
    r = wall(t, far)
    x, y = r * np.cos(TURN * t), -r * np.sin(TURN * t)
    fit = 1.62 / max(np.ptp(x), np.ptp(y))
    ox, oy = -fit * (x.max() + x.min()) / 2, -fit * (y.max() + y.min()) / 2
    axis = (np.arange(n) + 0.5) / n * 2 - 1
    px, py = np.meshgrid(axis, axis)
    ux, uy = (px - ox) / fit, (py - oy) / fit
    r = np.hypot(ux, uy) + 1e-6
    angle = (np.arctan2(-uy, ux) / TURN) % 1
    # How many turns the wall next outside this point has made, and how far out to it, 0 to 1.
    k = np.log(r) / np.log(GROWTH) + far - angle
    n_out = np.ceil(k)
    t = angle + n_out
    v = 1 - (n_out - k)
    inside = t <= far
    # The arm goes to stars where the shell opens.
    solid = np.clip((far - t) / 0.16, 0, 1) ** 0.8 * inside
    s = np.clip(1 - (far - t) / (turns - 0.4), 0, 1)
    tint = colour(s)
    mist = clouds(n, rng)
    fine = clouds(n, rng, 9, 5)

    canvas = np.zeros((n, n, 3))
    # Mist fills each turn, thickest by the outer wall.
    lanes = np.clip(1.25 - 1.9 * np.abs(fine - 0.5) / 0.5 * mist, 0.25, 1)
    body = (0.16 + 0.95 * v**2.2) * (0.25 + 1.7 * mist**1.5) * lanes
    canvas += (tint * (body * solid * 0.85)[..., None])
    # The walls: this turn's, and the last turn's seen from inside.
    width = 0.030 * line
    edge = light((1 - v) / width) * solid
    inner = light(v / width) * (t - 1 <= far) * np.where(inside, 1, 0)
    behind = (~inside) & (t - 1 <= far)
    edge = edge + inner + np.where(behind, light(v / width) * np.clip((far - t + 1) / 0.16, 0, 1), 0)
    glow = light((1 - v) / (width * 4.5)) * solid
    canvas += tint * (edge * 1.7 + glow * 0.42)[..., None]
    canvas += (edge**3 * 0.55)[..., None]
    # Chamber walls bow back toward the core. The last and widest chamber is open.
    bow = t * chambers + 1.05 * np.sin(np.pi * np.clip(v, 0, 1)) ** 0.9 - 0.75 * v
    off = np.abs((bow + 0.5) % 1 - 0.5)
    room = np.clip((far - 0.30 - t) / 0.05, 0, 1) * inside
    rib = light(off / (0.052 * line * chambers / 13)) * room
    haze = light(off / 0.24) * room
    canvas += tint * (rib * 1.25 + haze * 0.22)[..., None] * (0.45 + 0.75 * v)[..., None]
    canvas += (rib**3 * 0.16)[..., None]

    # Stars lie along the walls, and spill from the open end.
    if stars:
        for count, spread, size_of, power in ((9000, 0.10, 0.0009, 1.0), (1100, 0.16, 0.0017, 2.2), (120, 0.2, 0.0032, 5.0)):
            count = int(count * stars)
            # One in five goes on past the end, along the turn the shell would take next.
            gone = rng.random(count) < 0.2
            st = far - np.where(gone, -np.abs(rng.normal(0, 0.10, count)), rng.exponential(0.55, count))
            loose = np.clip((st - far + 0.2) / 0.2, 0, 1.8)
            sr = wall(np.minimum(st, far + 0.02), far) * (
                1 - np.abs(rng.normal(0, spread, count)) - 0.05 * loose + loose * rng.normal(0, 0.05, count)
            )
            sx = (sr * np.cos(TURN * st) * fit + ox + 1) / 2 * n
            sy = (-sr * np.sin(TURN * st) * fit + oy + 1) / 2 * n
            ok = (sx > 0) & (sx < n - 1) & (sy > 0) & (sy < n - 1)
            dots = np.zeros((n, n, 3))
            hue = 0.65 * colour(np.clip(1 - (far - st) / (turns - 0.4), 0, 1)) + 0.35
            np.add.at(dots, (sy[ok].astype(int), sx[ok].astype(int)), hue[ok] * rng.uniform(0.3, 1, ok.sum())[:, None])
            sigma = size_of * n
            for i in range(3):
                canvas[..., i] += np.clip(blur(dots[..., i], sigma), 0, None) * TURN * sigma**2 * power * 0.55

    # The core burns.
    for reach, power in ((0.026, 4.0), (0.075, 1.1), (0.20, 0.30)):
        canvas += np.array([1.0, 0.84, 0.55]) * (light(r / (reach * max(1, line**0.5))) * power)[..., None]
    # Bright light bleeds.
    for sigma, power in ((0.012, 0.22), (0.045, 0.20 / line)):
        for i in range(3):
            canvas[..., i] += np.clip(blur(canvas[..., i], sigma * n), 0, None) * power

    # Deep space, a little lighter behind the shell.
    space = np.array([0.012, 0.014, 0.040]) + np.array([0.030, 0.020, 0.085]) * light(np.hypot(px, py) / 0.95)[..., None]
    space = space + np.array([0.05, 0.02, 0.09]) * (mist**3)[..., None]
    if stars:
        dots = np.zeros((n, n))
        at = rng.integers(0, n, (int(260 * stars), 2))
        np.add.at(dots, (at[:, 0], at[:, 1]), rng.uniform(0.1, 1, len(at)) ** 3)
        sigma = 0.0013 * n
        space = space + (np.clip(blur(dots, sigma), 0, None) * TURN * sigma**2 * 0.8)[..., None]
    picture = 1 - np.exp(-1.15 * (space + canvas))
    # Bright light loses its colour, so give some back.
    grey = picture.mean(-1, keepdims=True)
    picture = np.clip(grey + (picture - grey) * 1.22, 0, 1) ** (1 / 1.15)

    mask = Image.new("L", (n, n), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, n - 1, n - 1), radius=n * 0.215, fill=255)
    rgb = Image.fromarray((np.clip(picture, 0, 1) * 255 + 0.5).astype(np.uint8))
    rgb = rgb.resize((size, size), Image.LANCZOS)
    rgb.putalpha(mask.resize((size, size), Image.LANCZOS))
    return rgb


# size: chambers, weight of the lines, stars
LOOKS = {
    256: (16, 1.0, 1.0),
    64: (12, 1.6, 0.4),
    48: (10, 2.0, 0.25),
    40: (9, 2.2, 0),
    32: (8, 2.5, 0),
    24: (7, 3.0, 0),
    20: (6, 3.3, 0),
    16: (6, 3.6, 0),
}


def bitmap(image):
    """An icon picture as Windows keeps it: 32-bit rows from the foot up, then an empty mask."""
    n = image.width
    rows = np.asarray(image)[::-1, :, [2, 1, 0, 3]].tobytes()
    mask = bytes(((n + 31) // 32) * 4 * n)
    return struct.pack("<IiiHHIIiiII", 40, n, n * 2, 1, 32, 0, len(rows) + len(mask), 0, 0, 0, 0) + rows + mask


def mac(folder):
    """The icon for a Mac, where the picture fills 824 of 1024 pixels and the edge is empty."""
    # Painted on as many pixels as icon.png, so that the clouds are the same.
    large = draw(824, *LOOKS[256], scale=2048 / 824)
    looks = {64: LOOKS[48], 32: LOOKS[24]}
    pictures = []
    for size in (1024, 512, 256, 128, 64, 32):
        inside = round(size * 824 / 1024 / 2) * 2
        picture = draw(inside, *looks[size]) if size in looks else large.resize((inside, inside), Image.LANCZOS)
        whole = Image.new("RGBA", (size, size))
        whole.paste(picture, ((size - inside) // 2,) * 2)
        pictures.append(whole)
    pictures[0].save(f"{folder}/icon.icns", append_images=pictures[1:])


def main(folder):
    pictures = {size: draw(size, *look) for size, look in LOOKS.items()}
    draw(512, *LOOKS[256]).save(f"{folder}/icon.png", optimize=True)
    # Linux takes the window's icon as plain pixels.
    with open(f"{folder}/icon-64.rgba", "wb") as out:
        out.write(pictures[64].tobytes())
    parts = []
    for size, image in pictures.items():
        if size == 256:
            packed = io.BytesIO()
            image.save(packed, "PNG", optimize=True)
            parts.append((size, packed.getvalue()))
        else:
            parts.append((size, bitmap(image)))
    head, at = struct.pack("<HHH", 0, 1, len(parts)), 6 + 16 * len(parts)
    for size, data in parts:
        head += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), at)
        at += len(data)
    with open(f"{folder}/icon.ico", "wb") as out:
        out.write(head + b"".join(data for _, data in parts))
    mac(folder)
    return pictures


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "assets")
