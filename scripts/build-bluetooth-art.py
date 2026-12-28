#!/usr/bin/env python3
"""Draws the Bluetooth card's devices in 3D: Umfa's own shapes, lit and turning.

    python3 scripts/build-bluetooth-art.py [device ...]      writes the sheets into Quick Settings
    python3 scripts/build-bluetooth-art.py --still out.png   one view of each, to look at

Each sheet is 8 pictures wide. headphones, earbuds and neckband: 24 pictures of the
device arriving, then 16 of it turned from one side to the other. keyboard: 4 pictures
of a press for each of the keys 0 to 9 and then Enter, so the card can show whichever
key a pairing code asks for next. Needs numpy and Pillow; nothing else.
"""
import sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

OUT = Path(__file__).resolve().parent.parent / "overlay/usr/share/plasma/plasmoids/org.umfa.quick/contents/images/bluetooth"
WIDTH, HEIGHT = 400, 300          # one picture in the sheet
OVER = 1.5                        # drawn larger, then shrunk, for smooth edges
ARRIVE, SWAY, COLUMNS = 24, 16, 8
FONT = "/usr/share/fonts/opentype/inter/Inter-SemiBold.otf"

# name: colour (linear light), roughness, how metallic
SILVER, WHITE, LEATHER, RUBBER, GLOSS, KEY, ACCENT, PLATE, SILICONE = range(9)
MATERIALS = np.array([
    (0.62, 0.65, 0.70, 0.30, 0.85),
    (0.74, 0.75, 0.78, 0.28, 0.10),
    (0.028, 0.030, 0.038, 0.62, 0.0),
    (0.085, 0.095, 0.115, 0.48, 0.0),
    (0.008, 0.008, 0.010, 0.07, 0.0),
    (0.72, 0.73, 0.76, 0.45, 0.0),
    (1.00, 0.60, 0.00, 0.35, 0.0),
    (0.30, 0.32, 0.36, 0.34, 0.80),
    (0.24, 0.26, 0.30, 0.50, 0.0),
], dtype=np.float32)


def f32(*v):
    return np.array(v, dtype=np.float32)


def length(*parts):
    total = 0
    for part in parts:
        total = total + part * part
    return np.sqrt(total)


def box2(a, b, half_a, half_b, r):
    """Distance to a rounded rectangle."""
    qa, qb = np.abs(a) - half_a + r, np.abs(b) - half_b + r
    return length(np.maximum(qa, 0), np.maximum(qb, 0)) + np.minimum(np.maximum(qa, qb), 0) - r


def extrude(flat, along, half, r):
    """Gives a flat shape a thickness, with rounded edges."""
    qa, qb = flat + r, np.abs(along) - half + r
    return length(np.maximum(qa, 0), np.maximum(qb, 0)) + np.minimum(np.maximum(qa, qb), 0) - r


def capsule(p, a, b, r):
    a, b = f32(*a), f32(*b)
    ab, ap = b - a, p - a
    h = np.clip(ap @ ab / (ab @ ab), 0, 1)
    return np.linalg.norm(ap - h[:, None] * ab, axis=1) - r


def ellipsoid(p, centre, radii):
    q = p - f32(*centre)
    r = f32(*radii)
    k0 = np.linalg.norm(q / r, axis=1)
    k1 = np.linalg.norm(q / (r * r), axis=1)
    return k0 * (k0 - 1) / np.maximum(k1, 1e-6)


def turned(p, centre, axis, angle):
    """The points as seen by a part that has been rotated about `centre`."""
    c, s = np.cos(angle), np.sin(angle)
    i, j = {"x": (1, 2), "y": (2, 0), "z": (0, 1)}[axis]
    q = p - f32(*centre)
    out = q.copy()
    out[:, i] = c * q[:, i] + s * q[:, j]
    out[:, j] = -s * q[:, i] + c * q[:, j]
    return out


class Scene:
    """Keeps the nearest part, and what it is made of, for each point."""

    def __init__(self, n):
        self.d = np.full(n, 1e3, dtype=np.float32)
        self.m = np.zeros(n, dtype=np.int8)

    def add(self, d, material):
        nearer = d < self.d
        self.d = np.where(nearer, d, self.d)
        self.m = np.where(nearer, material, self.m)


def arc(x, y, radius, start, end):
    """Where a point lies next to an arc: how far out from it, and past which end."""
    angle = np.arctan2(y, x)
    kept = np.clip(angle, start, end)
    cx, cy = np.cos(kept), np.sin(kept)
    out = x * cx + y * cy - radius
    past = x * -cy + y * cx
    return out, past


# ---- headphones ----------------------------------------------------------

def headphones(p, spread):
    scene = Scene(len(p))
    x, y, z = p[:, 0], p[:, 1], p[:, 2]
    out, past = arc(x, y - 0.12, 1.0, np.radians(6), np.radians(174))
    scene.add(extrude(box2(out, z, 0.055, 0.15, 0.05), past, 0.03, 0.03), SILVER)
    # The padding under the top of the band
    out, past = arc(x, y - 0.12, 0.90, np.radians(52), np.radians(128))
    scene.add(extrude(box2(out, z, 0.06, 0.14, 0.055), past, 0.05, 0.05), LEATHER)
    for side in (1, -1):
        swing = side * (np.radians(7) + spread * np.radians(30))
        # The arm that carries the cup, sliding out of the band
        scene.add(capsule(p, (side * 0.99, 0.24, 0), (side * (1.04 + 0.2 * spread), -0.06, 0), 0.05), SILVER)
        q = turned(p, (side * (0.99 + 0.2 * spread), -0.02, 0), "z", swing)
        q = q - f32(side * 0.04, -0.46, 0)
        outward = q[:, 0] * side
        # The shell: a rounded pebble, seen edge-on from the front
        flat = box2(q[:, 1], q[:, 2], 0.55, 0.43, 0.40)
        shell = extrude(flat, outward - 0.06, 0.17, 0.15)
        material = np.where((flat < -0.115) & (outward > 0.14), WHITE, SILVER)
        scene.add(shell, material)
        # A groove round the outer face
        groove = length(flat + 0.105, outward - 0.228) - 0.012
        scene.d = np.maximum(scene.d, -groove)
        # The cushion that goes over the ear
        ring = np.abs(box2(q[:, 1], q[:, 2], 0.50, 0.39, 0.37) + 0.14) - 0.14
        scene.add(extrude(ring, outward + 0.19, 0.11, 0.10), LEATHER)
        # The cloth inside the cushion
        scene.add(extrude(box2(q[:, 1], q[:, 2], 0.30, 0.20, 0.19), outward + 0.13, 0.04, 0.02), RUBBER)
    return scene.d, scene.m


# ---- earbuds and their case ----------------------------------------------

SPLIT = -0.40       # where the case's lid parts from its base
CASE = (0.98, 0.56, 0.55)


def case_shape(p):
    q = p - f32(0, SPLIT - 0.1, 0)
    flat = box2(q[:, 0], q[:, 1], CASE[0], CASE[1], 0.52)
    return extrude(flat, q[:, 2], CASE[2], 0.36)


def earbuds(p, state):
    lid, lift = state
    scene = Scene(len(p))
    wells = np.minimum(ellipsoid(p, (-0.42, SPLIT, 0.02), (0.30, 0.30, 0.30)),
                       ellipsoid(p, (0.42, SPLIT, 0.02), (0.30, 0.30, 0.30)))
    base = np.maximum(np.maximum(case_shape(p), p[:, 1] - SPLIT), -wells)
    inside = (wells < 0.02) & (p[:, 1] < SPLIT + 0.01)
    scene.add(base, np.where(inside, RUBBER, WHITE))
    # The lid turns about the hinge at the back
    q = turned(p, (0, SPLIT, -CASE[2] + 0.05), "x", -lid) + f32(0, SPLIT, -CASE[2] + 0.05)
    hollow = extrude(box2(q[:, 0], q[:, 2], 0.82, 0.40, 0.36), q[:, 1] - SPLIT, 0.20, 0.12)
    top = np.maximum(np.maximum(case_shape(q), SPLIT + 0.012 - q[:, 1]), -hollow)
    scene.add(top, np.where(hollow < 0.015, RUBBER, WHITE))
    # A small light on the front
    scene.add(ellipsoid(p, (0, SPLIT - 0.2, CASE[2] - 0.012), (0.035, 0.035, 0.025)), ACCENT)
    for side in (1, -1):
        centre = (side * (0.42 + 0.14 * lift), SPLIT - 0.12 + 0.82 * lift, 0.04 + 0.10 * lift)
        q = turned(p, centre, "z", side * 0.38 * lift)
        q = turned(q, (0, 0, 0), "y", -side * 0.55 * lift)
        # A bean-shaped bud, with a long metal inlay where it is tapped
        body = ellipsoid(q, (0, 0.02, 0), (0.22, 0.36, 0.20))
        inlay = length((q[:, 0] - side * 0.03) / 0.55, q[:, 1] - 0.07)
        scene.add(body, np.where((q[:, 2] > 0.10) & (inlay < 0.19), SILVER, WHITE))
        # The neck and the soft tip that sit in the ear, pointing inwards
        scene.add(capsule(q, (-side * 0.08, -0.08, -0.02), (-side * 0.24, -0.14, -0.04), 0.11), WHITE)
        tip = turned(q, (-side * 0.33, -0.175, -0.05), "z", -side * 1.18)
        scene.add(ellipsoid(tip, (0, 0, 0), (0.125, 0.13, 0.135)), SILICONE)
    return scene.d, scene.m


# ---- neckband ------------------------------------------------------------

def bezier(a, b, c, steps=9):
    t = np.linspace(0, 1, steps)[:, None]
    a, b, c = np.array(a), np.array(b), np.array(c)
    return (1 - t) ** 2 * a + 2 * (1 - t) * t * b + t ** 2 * c


def neckband(p, spread):
    scene = Scene(len(p))
    x, y, z = p[:, 0], p[:, 1], p[:, 2]
    out, past = arc(x, -(z + 0.30), 0.92, 0, np.pi)
    lift = y - 0.10 * np.clip(-(z + 0.30), 0, 1)        # the back rises round the neck
    scene.add(length(out, lift, np.maximum(np.abs(past) - 0.02, 0)) - 0.085, RUBBER)
    for side in (1, -1):
        wide = side * (0.92 + 0.25 * spread)
        scene.add(capsule(p * f32(1, 1.25, 1), (side * 0.92, 0, -0.30), (wide, 0, 0.55), 0.145), SILVER)
        scene.add(capsule(p * f32(1, 1.25, 1), (wide, 0, 0.60), (wide * 0.99, 0, 0.66), 0.125), RUBBER)
        bud = (side * (0.17 + 0.5 * spread), -0.14, 1.28)
        points = bezier((wide * 0.99, 0, 0.66), (side * (0.92 + 0.2 * spread), -0.22, 1.42), (bud[0] + side * 0.12, bud[1], bud[2]))
        # A thin wire is nine short pieces: only worked out for points near it
        low, high = f32(*points.min(0)) - 0.2, f32(*points.max(0)) + 0.2
        outside = np.linalg.norm(np.maximum(np.maximum(low - p, p - high), 0), axis=1)
        near = np.nonzero(outside == 0)[0]
        wire = outside + 0.1
        close = p[near]
        wire[near] = np.min([capsule(close, a, b, 0.030) for a, b in zip(points[:-1], points[1:])], axis=0) if len(near) else 0
        scene.add(wire, RUBBER)
        scene.add(ellipsoid(p, bud, (0.17, 0.14, 0.15)), SILVER)
        scene.add(ellipsoid(p, (bud[0] + side * 0.14, bud[1], bud[2]), (0.06, 0.10, 0.10)), WHITE)
        scene.add(ellipsoid(p, (bud[0] - side * 0.145, bud[1] + 0.02, bud[2]), (0.045, 0.09, 0.095)), GLOSS)
    for i, at in enumerate((0.02, 0.18, 0.34)):        # its three buttons
        scene.add(ellipsoid(p, (1.055 + 0.25 * spread * (at + 0.3) / 0.85, 0.02, at), (0.03, 0.045, 0.055 if i != 1 else 0.035)), WHITE)
    return scene.d, scene.m


# ---- keyboard ------------------------------------------------------------

ROWS = [
    [(k, 1) for k in "` 1 2 3 4 5 6 7 8 9 0 - =".split()] + [("⌫", 2)],
    [("tab", 1.5)] + [(k, 1) for k in "Q W E R T Y U I O P [ ]".split()] + [("\\", 1.5)],
    [("caps", 1.75)] + [(k, 1) for k in "A S D F G H J K L ; '".split()] + [("enter", 2.25)],
    [("shift", 2.25)] + [(k, 1) for k in "Z X C V B N M , . /".split()] + [("shift", 2.75)],
    [("ctrl", 1.25), ("super", 1.25), ("alt", 1.25), ("", 6.25), ("alt", 1.25), ("fn", 1.25), ("menu", 1.25), ("ctrl", 1.25)],
]
UNIT = 0.25
TYPED = list("0123456789") + ["enter"]
GRID = 320          # map cells to one unit of the scene
HALF_X, HALF_Z = 7.5 * UNIT, 2.5 * UNIT


class Keys:
    """The layout, drawn once as flat maps: how far to the nearest key, which, and its letter."""

    def __init__(self):
        xs = np.arange(-HALF_X - 0.06, HALF_X + 0.06, 1 / GRID, dtype=np.float32)
        zs = np.arange(-HALF_Z - 0.06, HALF_Z + 0.06, 1 / GRID, dtype=np.float32)
        gx, gz = np.meshgrid(xs, zs)
        self.x0, self.z0 = xs[0], zs[0]
        self.distance = np.full(gx.shape, 1.0, dtype=np.float32)
        self.ident = np.zeros(gx.shape, dtype=np.int16)
        self.labels = []
        letters = Image.new("L", (len(xs) * 2, len(zs) * 2), 0)
        draw = ImageDraw.Draw(letters)
        big, small = ImageFont.truetype(FONT, int(0.11 * GRID * 2)), ImageFont.truetype(FONT, int(0.062 * GRID * 2))
        for row, keys in enumerate(ROWS):
            left = -HALF_X
            cz = -HALF_Z + (row + 0.5) * UNIT
            for label, width in keys:
                cx = left + width * UNIT / 2
                d = box2(gx - cx, gz - cz, width * UNIT / 2 - 0.016, UNIT / 2 - 0.016, 0.04)
                nearer = d < self.distance
                self.distance = np.where(nearer, d, self.distance)
                self.ident = np.where(nearer, len(self.labels), self.ident)
                self.labels.append(label)
                if label:
                    at = ((cx - self.x0) * GRID * 2, (cz - self.z0) * GRID * 2)
                    draw.text(at, label, fill=255, font=big if len(label) == 1 else small, anchor="mm")
                left += width * UNIT
        self.letters = np.asarray(letters.resize((len(xs), len(zs)), Image.LANCZOS), dtype=np.float32) / 255

    def cell(self, x, z):
        i = np.clip(((x - self.x0) * GRID).astype(np.int32), 0, self.distance.shape[1] - 1)
        j = np.clip(((z - self.z0) * GRID).astype(np.int32), 0, self.distance.shape[0] - 1)
        return j, i


KEYS = None
KEY_TOP, TRAVEL = 0.20, 0.065


def keyboard(p, state):
    pressed, depth = state
    x, y, z = p[:, 0], p[:, 1], p[:, 2]
    scene = Scene(len(p))
    plate = extrude(box2(x, z, HALF_X + 0.09, HALF_Z + 0.09, 0.11), y, 0.075, 0.05)
    scene.add(plate, PLATE)
    j, i = KEYS.cell(x, z)
    ident = KEYS.ident[j, i]
    flat = KEYS.distance[j, i] + np.maximum(np.abs(x) - HALF_X - 0.05, 0) + np.maximum(np.abs(z) - HALF_Z - 0.05, 0)
    top = np.where(ident == pressed, KEY_TOP - TRAVEL * depth, KEY_TOP)
    middle = (top + 0.05) / 2
    key = extrude(flat, y - middle, (top - 0.05) / 2, 0.025)
    scene.add(key, np.where((ident == pressed) & (depth > 0.4), ACCENT, KEY))
    return scene.d * 0.85, scene.m


# ---- light and camera ----------------------------------------------------

def unit(*v):
    v = f32(*v)
    return v / np.linalg.norm(v)


KEY_LIGHT = unit(-0.55, 0.75, 0.55)
BOXES = [(unit(-0.65, 0.45, 0.60), 1.7), (unit(0.95, 0.20, -0.10), 1.3), (unit(0.15, 0.98, -0.05), 0.9)]


def surroundings(r, rough):
    """What a shiny surface reflects: a dim room with three soft lamps."""
    sky = np.clip((r[:, 1] + 0.45) / 1.35, 0, 1)
    light = 0.10 + 0.62 * sky * sky * (3 - 2 * sky)
    sharp = 2 / np.maximum(rough * rough, 0.015)
    for direction, strength in BOXES:
        light = light + strength * np.exp((np.clip(r @ direction, -1, 1) - 1) * np.minimum(sharp, 60) * 0.5)
    return light[:, None]


def rotation(yaw, pitch):
    cy, sy, cp, sp = np.cos(yaw), np.sin(yaw), np.cos(pitch), np.sin(pitch)
    ry = f32([cy, 0, sy], [0, 1, 0], [-sy, 0, cy])
    rx = f32([1, 0, 0], [0, cp, -sp], [0, sp, cp])
    return rx @ ry          # turns the object: yaw first, then tipped towards the eye


def march(shape, state, origin, ray, far):
    t = np.zeros(len(ray), dtype=np.float32)
    hit = np.zeros(len(ray), dtype=bool)
    live = np.arange(len(ray))
    for _ in range(110):
        d, _m = shape(origin[live] + ray[live] * t[live, None], state)
        t[live] += d * 0.92
        done = d < 0.0022
        hit[live[done]] = True
        live = live[~done & (t[live] < far[live])]
        if not len(live):
            break
    return t, hit


def picture(shape, state, yaw, pitch, half_width, middle, shadow_at=None):
    """One view of a device, as a transparent picture."""
    w, h = int(WIDTH * OVER), int(HEIGHT * OVER)
    px, py = np.meshgrid((np.arange(w, dtype=np.float32) + 0.5) / w * 2 - 1,
                         1 - (np.arange(h, dtype=np.float32) + 0.5) / h * 2)
    eye = 9.0
    screen = np.stack([px.ravel() * half_width + middle[0], py.ravel() * half_width * h / w + middle[1],
                       np.zeros(w * h, dtype=np.float32)], axis=1)
    origin = f32(0, 0, eye)
    ray = screen - origin
    ray /= np.linalg.norm(ray, axis=1)[:, None]
    # Only rays that come near the device are followed
    along = -(ray @ origin)
    miss = eye * eye - along * along
    reach = 2.6
    near = np.nonzero(miss < reach * reach)[0]
    span = np.sqrt(reach * reach - miss[near])
    start, stop = along[near] - span, along[near] + span

    turn = rotation(yaw, pitch)
    origins = (origin + ray[near] * start[:, None]) @ turn        # into the device's own space
    rays = ray[near] @ turn
    t, hit = march(shape, state, origins, rays, stop - start)

    colour = np.zeros((w * h, 3), dtype=np.float32)
    alpha = np.zeros(w * h, dtype=np.float32)
    point = origins[hit] + rays[hit] * t[hit, None]
    if len(point):
        e = 0.0025
        normal = np.zeros_like(point)
        for k in (f32(1, -1, -1), f32(-1, -1, 1), f32(-1, 1, -1), f32(1, 1, 1)):
            normal += k * shape(point + k * e, state)[0][:, None]
        normal /= np.maximum(np.linalg.norm(normal, axis=1), 1e-9)[:, None]
        _d, material = shape(point, state)
        base = MATERIALS[material, :3].copy()
        rough, metal = MATERIALS[material, 3], MATERIALS[material, 4][:, None]

        if shape is keyboard:
            j, i = KEYS.cell(point[:, 0], point[:, 2])
            ink = np.where((normal[:, 1] > 0.85) & (point[:, 1] > 0.1), KEYS.letters[j, i], 0)[:, None]
            base = base * (1 - ink) + f32(0.05, 0.055, 0.07) * ink

        # Darker in the creases
        ao = np.ones(len(point), dtype=np.float32)
        for step, weight in ((0.035, 4.0), (0.09, 2.2), (0.18, 1.2)):
            ao -= weight * np.maximum(step - shape(point + normal * step, state)[0], 0)
        ao = np.clip(ao, 0.15, 1)

        light = KEY_LIGHT @ turn
        shade = np.ones(len(point), dtype=np.float32)
        s = np.full(len(point), 0.03, dtype=np.float32)
        live = np.nonzero(normal @ light > 0)[0]
        for _ in range(28):
            d = shape(point[live] + normal[live] * 0.006 + light * s[live, None], state)[0]
            shade[live] = np.minimum(shade[live], np.clip(9 * d / s[live], 0, 1))
            s[live] += np.clip(d, 0.025, 0.22)
            live = live[(shade[live] > 0.02) & (s[live] < 2.5)]
            if not len(live):
                break

        towards = -rays[hit]
        facing = np.clip(np.sum(normal * towards, axis=1), 0, 1)
        bounce = 2 * np.sum(normal * towards, axis=1)[:, None] * normal - towards
        world_normal, world_bounce = normal @ turn.T, bounce @ turn.T

        direct = np.clip(normal @ light, 0, 1) * shade
        ambient = 0.26 + 0.20 * world_normal[:, 1]
        diffuse = base * (1 - metal) * (direct * 0.80 + ambient * ao)[:, None]
        f0 = 0.045 * (1 - metal) + base * metal
        fresnel = f0 + (1 - f0) * ((1 - facing) ** 5 * (1 - rough))[:, None]
        mirror = surroundings(world_bounce, rough) * (0.35 + 0.65 * ao[:, None])
        rim = ((1 - facing) ** 3 * 0.16 * np.clip(world_normal[:, 0] + 0.4, 0, 1))[:, None]
        lit = diffuse + mirror * fresnel + metal * base * (direct * 0.20)[:, None] + rim * f32(0.8, 0.86, 1.0)
        lit = lit / (1 + lit * 0.18) * 1.10

        where = near[hit]
        colour[where] = np.clip(lit, 0, 1) ** (1 / 2.2)
        alpha[where] = 1

    # Shrunk with the colour weighted by cover, so that edges do not turn dark
    def shrink(channel):
        flat = Image.fromarray(channel.reshape(h, w).astype(np.float32), "F")
        return np.asarray(flat.resize((WIDTH, HEIGHT), Image.BOX), dtype=np.float32)

    a = shrink(alpha)
    rgb = np.stack([shrink(colour[:, c] * alpha) for c in range(3)], axis=2) / np.maximum(a, 1e-4)[..., None]
    image = Image.fromarray((np.clip(np.dstack([rgb, a]), 0, 1) * 255 + 0.5).astype(np.uint8), "RGBA")

    if shadow_at is None:
        return image
    cx, cy, rx, ry = shadow_at
    soft = Image.new("L", (WIDTH, HEIGHT), 0)
    ImageDraw.Draw(soft).ellipse([cx - rx, cy - ry, cx + rx, cy + ry], fill=75)
    under = Image.new("RGBA", (WIDTH, HEIGHT), (0, 0, 0, 0))
    under.putalpha(soft.filter(ImageFilter.GaussianBlur(9)))
    under.alpha_composite(image)
    return under


# ---- the sheets ----------------------------------------------------------

def smooth(a, b, p, over=0.0):
    p = min(max((p - a) / (b - a), 0), 1) - 1
    return p * p * ((over + 1) * p + over) + 1


def frame(job):
    device, n = job
    global KEYS
    swaying = n >= ARRIVE
    p = 1.0 if swaying else n / (ARRIVE - 1)
    side = (n - ARRIVE) / (SWAY - 1) * 2 - 1 if swaying else 0.0      # -1 to 1
    r = np.radians
    if device == "headphones":
        yaw = r(115) + (r(32) - r(115)) * smooth(0, 1, p, 0.8) + r(12) * side
        return picture(headphones, 1 - smooth(0.15, 0.95, p, 1.2), yaw, r(9), 1.82, (0, -0.02), (200, 270, 95, 8))
    if device == "earbuds":
        yaw = r(-75) + (r(-18) - r(-75)) * smooth(0, 0.55, p) + r(12) * side
        state = (r(112) * smooth(0.30, 0.75, p, 0.8), smooth(0.55, 1.0, p, 1.0))
        return picture(earbuds, state, yaw, r(20), 1.74, (0, -0.10), (200, 262, 100, 9))
    if device == "neckband":
        yaw = r(130) + (r(0) - r(130)) * smooth(0, 1, p, 0.6) + r(14) * side
        return picture(neckband, 1 - smooth(0.2, 0.95, p, 1.0), yaw, r(48), 1.84, (0, -0.14))
    if KEYS is None:
        KEYS = Keys()
    stroke, part = divmod(n, 4)
    label = TYPED[stroke]
    state = (KEYS.labels.index(label), (0.6, 1.0, 0.45, 0.0)[part])
    return picture(keyboard, state, r(-7), r(50), 2.34, (0, 0.02), (200, 222, 165, 14))


DEVICES = {"headphones": ARRIVE + SWAY, "earbuds": ARRIVE + SWAY, "neckband": ARRIVE + SWAY, "keyboard": 4 * len(TYPED)}


def main():
    args = sys.argv[1:]
    if args[:1] == ["--still"]:
        names = args[2:] or list(DEVICES)
        looked = Image.new("RGBA", (WIDTH * len(names), HEIGHT), (32, 33, 38, 255))
        for i, name in enumerate(names):
            looked.alpha_composite(frame((name, 1 if name == "keyboard" else ARRIVE - 1)), (i * WIDTH, 0))
        looked.save(args[1])
        return
    OUT.mkdir(parents=True, exist_ok=True)
    with Pool(2) as pool:          # two at a time: the computer stays usable
        for name in args or DEVICES:
            frames = pool.map(frame, [(name, n) for n in range(DEVICES[name])])
            rows = (len(frames) + COLUMNS - 1) // COLUMNS
            sheet = Image.new("RGBA", (WIDTH * COLUMNS, HEIGHT * rows))
            for n, one in enumerate(frames):
                sheet.paste(one, ((n % COLUMNS) * WIDTH, (n // COLUMNS) * HEIGHT))
            sheet.save(OUT / f"{name}.png", optimize=True)
            print(name, len(frames), "pictures", flush=True)


if __name__ == "__main__":
    main()
