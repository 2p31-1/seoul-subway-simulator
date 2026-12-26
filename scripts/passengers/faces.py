"""Bakes the heads of `native/metal/src/port/scene/passengers/faces/`.

    python3 -I scripts/passengers/faces.py <CC0 자료 폴더> [미리 볼 그림을 둘 폴더]

Reads only data files that `ALLOWED.txt` of the folder lists as CC0. Pictures
are compressed with TextureConverter of Xcode. See `docs/metal-parity/passengers.md`
for the formats.
"""
from hashlib import sha256
from math import sqrt
from pathlib import Path
import io
import json
import struct
import subprocess
import sys
import tempfile

from PIL import Image, ImageChops, ImageDraw, ImageFilter

OUT = Path(__file__).resolve().parents[2] / 'native/metal/src/port/scene/passengers/faces'
ROOT = Path(sys.argv[1]).resolve()
SEE = Path(sys.argv[2]) if len(sys.argv) > 2 else None
PACK, HAIRS, DATA = 'packs/makehuman_system_assets', 'packs/hair01/hair', 'src/makehuman/data'
SKIN, EYES, LASHES, BROWS, HAIR = range(5)

ALLOWED = {}
for line in (ROOT / 'ALLOWED.txt').read_text().splitlines():
    if '\t' in line:
        name, why = line.split('\t', 1)
        ALLOWED[name] = why
used = {}


def source(name):
    """The bytes of a file, once it is known to be free to use."""
    parts = Path(name).parts
    assert '..' not in parts, name
    why = next((ALLOWED[p] for n in range(len(parts), 0, -1) if (p := '/'.join(parts[:n])) in ALLOWED), None)
    assert why and 'CC0' in why, f'{name}: not in ALLOWED.txt'
    data = (ROOT / name).read_bytes()
    used[name] = {'license': 'CC0-1.0', 'basis': why, 'sha256': sha256(data).hexdigest()}
    return data


def add(a, b, k=1.):
    return [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]


def sub(a, b):
    return [a[0] - b[0], a[1] - b[1], a[2] - b[2]]


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def unit(a):
    n = max(sqrt(sum(v * v for v in a)), 1e-9)
    return [v / n for v in a]


def ease(n):
    q = min(max(n, 0.), 1.)
    return q * q * (3 - 2 * q)


def obj(name, group=None):
    points, uv, faces, on = [], [], [], True
    for line in source(name).decode().splitlines():
        w = line.split()
        if not w:
            continue
        if w[0] == 'v':
            points.append([float(x) for x in w[1:4]])
        elif w[0] == 'vt':
            uv.append([float(x) for x in w[1:3]])
        elif w[0] == 'g':
            on = group is None or w[1] == group
        elif w[0] == 'f' and on:
            faces.append([tuple(int(n) - 1 for n in x.split('/')[:2]) for x in w[1:]])
    return points, uv, faces


def bend(points, name, k):
    for line in source(f'{DATA}/targets/{name}.target').decode().splitlines():
        w = line.split()
        if len(w) == 4 and w[0] != '#':
            i = int(w[0])
            points[i] = add(points[i], [float(x) for x in w[1:]], k)


def worn(name, body):
    """Points of something fitted to the body."""
    size, out, on = [1.] * 3, [], False
    for line in source(name).decode().splitlines():
        w = line.split()
        if w and w[0] in ('x_scale', 'y_scale', 'z_scale'):
            k = 'xyz'.index(w[0][0])
            size[k] = abs(body[int(w[1])][k] - body[int(w[2])][k]) / float(w[3])
        elif w and w[0] == 'verts':
            on = True
        elif on and w and w[0] != 'material':
            try:
                n = [float(x) for x in w]
            except ValueError:
                break
            if len(n) == 1:
                out.append(body[int(n[0])])
            elif len(n) == 9:
                p = [0.] * 3
                for i, k in zip(n[:3], n[3:6]):
                    p = add(p, body[int(i)], k)
                out.append([p[k] + n[6 + k] * size[k] for k in range(3)])
            else:
                break
    return out


def sheet(points, uv, faces, keep=None, to=None, turn=None):
    """Vertices, texture coordinates and triangles on the resting figure."""
    normals = [[0.] * 3 for _ in points]
    at, order, triangles = {}, [], []
    for f in faces:
        p = [points[v[0]] for v in f]
        n = cross(sub(p[2], p[0]), sub(p[3], p[1])) if len(p) > 3 else cross(sub(p[1], p[0]), sub(p[2], p[0]))
        for v in f:
            normals[v[0]] = add(normals[v[0]], n)
        if keep and not keep(p):
            continue
        i = []
        for v in f:
            if v not in at:
                at[v] = len(order)
                order.append(v)
            i.append(at[v])
        triangles += [(i[0], i[k], i[k + 1]) for k in range(1, len(i) - 1)]
    out = []
    for v, t in order:
        p, n = to(points[v]), unit(normals[v])
        out.append((p, turn(p, n) if turn else n, uv[t]))
    return out, triangles


class Front:
    """How far forward the skin is at a place of the face."""

    def __init__(self, vertices, triangles):
        self.triangles = [t for t in ([vertices[i][0] for i in t] for t in triangles) if max(p[2] for p in t) > 0.03]

    def at(self, x, y):
        best = None
        for a, b, c in self.triangles:
            if not (min(a[0], b[0], c[0]) <= x <= max(a[0], b[0], c[0]) and min(a[1], b[1], c[1]) <= y <= max(a[1], b[1], c[1])):
                continue
            d = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
            if not d:
                continue
            u = ((x - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (y - a[1])) / d
            v = ((b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1])) / d
            if u >= -1e-9 and v >= -1e-9 and u + v <= 1 + 1e-9:
                z = a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2])
                best = z if best is None else max(best, z)
        return best


def level(vertices, front, brow):
    """Turns each eyebrow about its middle and makes it taller, on the skin."""
    turn, tall, lift = brow
    out = list(vertices)
    for side in (1, -1):
        mine = [i for i, v in enumerate(vertices) if v[0][0] * side > 0]
        xs, ys = ([vertices[i][0][k] for i in mine] for k in (0, 1))
        x0, y0 = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
        for i in mine:
            (x, y, z), n, uv = vertices[i]
            # The inner end goes up as the outer one comes down.
            to = y0 + (y - y0) * tall - turn * (x - x0) * side + lift
            was, now = front.at(x, y), front.at(x, to)
            if was is not None and now is not None:
                z += now - was
            out[i] = ([x, to, z], n, uv)
    return out


# Pictures -------------------------------------------------------------------
names, chains, seen = [], [], {}


class Atlas:
    """Where the parts of the skin that show go in a picture of their own.

    The skins cover a whole body, of which nothing but the head and neck is to
    be in the game. Their parts are moved together without any scaling.
    """

    def __init__(self, points, uv, faces, size=2048, margin=10):
        top = max(p[1] for p in points[:13380])
        # A little more than any head shows.
        faces = [f for f in faces if all(points[v][1] > top - 3.7 and abs(points[v][0]) < 1.1 for v, _ in f)]
        up = {}

        def root(a):
            while up.setdefault(a, a) != a:
                a = up[a]
            return a

        for f in faces:
            for _, t in f[1:]:
                up[root(t)] = root(f[0][1])
        parts = {}
        for f in faces:
            parts.setdefault(root(f[0][1]), []).append([(uv[t][0] * size, (1 - uv[t][1]) * size) for _, t in f])
        # The large one on the left, the others below each other beside it.
        boxes = []
        for key, shapes in parts.items():
            spots = [p for s in shapes for p in s]
            low = [int(min(p[k] for p in spots)) - margin for k in (0, 1)]
            high = [int(max(p[k] for p in spots)) + margin + 1 for k in (0, 1)]
            boxes.append((high[1] - low[1], key, low, high))
        boxes.sort(reverse=True)
        self.parts, down = [], 0
        for i, (tall, key, low, high) in enumerate(boxes):
            at = (0, 0) if i == 0 else (boxes[0][3][0] - boxes[0][2][0], down)
            down += tall if i else 0
            self.parts.append((low, high, at, parts[key]))
        self.side = -(-max(max(at[0] + h[0] - l[0], at[1] + h[1] - l[1]) for l, h, at, _ in self.parts) // 64) * 64
        self.size = size
        self.move = {t: next(((l, at) for (_, k, l, _), (_, _, at, _) in zip(boxes, self.parts) if k == root(t))) for t in up}

    def uv(self, t, uv):
        low, at = self.move[t]
        return [(uv[0] * self.size - low[0] + at[0]) / self.side, 1 - ((1 - uv[1]) * self.size - low[1] + at[1]) / self.side]

    def cut(self, img):
        assert img.size == (self.size, self.size)
        img = img.convert('RGB')
        out, mask = Image.new('RGB', (self.side, self.side)), Image.new('L', (self.side, self.side))
        draw = ImageDraw.Draw(mask)
        for low, high, at, shapes in self.parts:
            for s in shapes:
                draw.polygon([(x - low[0] + at[0], y - low[1] + at[1]) for x, y in s], fill=255, outline=255)
        for low, high, at, _ in self.parts:
            box = (*at, at[0] + high[0] - low[0], at[1] + high[1] - low[1])
            out.paste(img.crop((*low, *high)), at, mask.crop(box))
        # Beyond the edges the colours next to them go on.
        share, base, cover = mask, out, mask
        for r in (2, 6, 18):
            near, part = base.filter(ImageFilter.GaussianBlur(r)), cover.filter(ImageFilter.GaussianBlur(r)).tobytes()
            spread = Image.merge('RGB', [Image.frombytes('L', b.size, bytes(min(255, c * 255 // m) if m else 0 for c, m in zip(b.tobytes(), part))) for b in near.split()])
            out = Image.composite(out, spread, share)
            share = ImageChops.lighter(share, Image.frombytes('L', out.size, bytes(255 if v > 60 else 0 for v in part)))
        plain = tuple(sum(b.tobytes()) // (self.side ** 2) for b in out.split())
        return Image.composite(out, Image.new('RGB', out.size, plain), share)


def layers(ktx):
    """The size of a picture and the bytes of its levels."""
    assert ktx[:12] == b'\xabKTX 11\xbb\r\n\x1a\n'
    head = struct.unpack('<13I', ktx[12:64])
    at, rows = 64 + head[12], []
    for _ in range(head[11]):
        size, = struct.unpack_from('<I', ktx, at)
        rows.append(ktx[at + 4:at + 4 + size])
        at += 4 + size
    return head[6], head[7], rows


def opened(ktx):
    """The same without compression, as RGBA."""
    with tempfile.TemporaryDirectory() as folder:
        a, b = Path(folder, 'a.ktx'), Path(folder, 'b.ktx')
        a.write_bytes(ktx)
        subprocess.run(['xcrun', 'TextureConverter', '--mode=decompress', '--decompression_format=RGBA8', f'--output={b}', a], check=True, stdout=subprocess.DEVNULL)
        return b.read_bytes()


def picture(name, atlas=None, block=4):
    """Bakes a picture and returns its number."""
    if name in seen:
        return seen[name]
    img = Image.open(io.BytesIO(source(name)))
    img = (atlas.cut(img) if atlas else img).convert('RGBA')
    # The GPU takes whole blocks alone.
    side = min(img.width, 2048) // block * block
    if img.width != side:
        img = img.resize((side, side), Image.LANCZOS)
    n = seen[name] = len(names)
    names.append({'file': f'picture-{n:02}.bin', 'source': name, 'size': list(img.size), 'block': block})
    print(names[-1])
    if SEE:
        (SEE / f'{n}.rgba').write_bytes(img.tobytes())
        img.save(SEE / f'{n}.png')
    key = SEE and SEE / f'{sha256(img.tobytes()).hexdigest()}-{block}-a.ktx'
    if key and key.exists():
        ktx = key.read_bytes()
    else:
        with tempfile.TemporaryDirectory() as folder:
            a, b = Path(folder, 'a.png'), Path(folder, 'b.ktx')
            # The first row is at v = 0.
            img.transpose(Image.FLIP_TOP_BOTTOM).save(a)
            # Hair keeps its cover at every size.
            cover = ['--alpha_to_coverage', '--alpha_reference=0.5'] if name.startswith((f'{PACK}/hair', HAIRS)) else []
            subprocess.run(['xcrun', 'TextureConverter', f'--compression_format=ASTC{block}x{block}', '--compression_quality=Highest', '--compressor=ARM', '--alpha_mode=Preserve', '--gamma_in=sRGB', '--gamma_out=sRGB', '--srgb_format', *cover, f'--output={b}', a], check=True, stdout=subprocess.DEVNULL)
            ktx = b.read_bytes()
        if key:
            key.write_bytes(ktx)
    wide, high, rows = layers(ktx)
    levels = len(rows)
    for i, row in enumerate(rows):
        assert len(row) == -(-max(1, wide >> i) // block) * -(-max(1, high >> i) // block) * 16
    # What is clear has to stay so, as far as the smaller sizes.
    _, _, plain = layers(opened(ktx))
    clear = img.getchannel('A').tobytes()
    for i in range(3 if max(img.size) > 600 else 1):
        a = plain[i][3::4]
        assert abs(sum(a) / len(a) - sum(clear) / len(clear)) < 12, (name, i, sum(a) / len(a), sum(clear) / len(clear))
    chains.append(struct.pack('<4sBBHH', b'SRP1', block, levels, wide, high) + b''.join(rows))
    return n


# People ---------------------------------------------------------------------
def skin(sex, age, n):
    return f'{PACK}/skins/{age}_asian_{sex}/{age}_lightskinned_{sex}_diffuse{n}.png'


# Who to make: how old, which shapes, which skin and hair, and how the
# eyebrows are turned, stretched in height and lifted. The colours are the
# linear means that `rider.rs` divides by. `mirror` parts the hair on the other
# side, and `full` is how high it stands over the crown.
PEOPLE = [
    dict(sex='female', ages={'young': 1.}, shapes={'head/head-oval': .45, 'chin/chin-width-decr': .25, 'eyes/?-eye-scale-incr': .2},
         skin=(skin('female', 'young', 3), (.839, .509, .347)), hair='toigo_blunt_bob_with_bangs', lash='eyelashes02', brow=('eyebrow001', (.0, 1.1, 0.))),
    dict(sex='male', ages={'young': .62, 'old': .38}, shapes={'head/head-square': .3, 'head/head-fat-incr': .2, 'eyes/?-eye-height2-decr': .25},
         skin=(skin('male', 'middleage', 2), (.723, .407, .250)), hair='short04', lash='eyelashes03', brow=('eyebrow008', (.20, 1.15, .002))),
    dict(sex='female', ages={'young': 1.}, shapes={'head/head-round': .4, 'eyes/?-eye-eyefold-down': .5, 'eyes/?-eye-height2-decr': .15, 'nose/nose-scale-horiz-incr': .2, 'cheek/?-cheek-volume-incr': .25},
         skin=(skin('female', 'young', 3), (.839, .509, .347)), hair='ponytail01', lash='eyelashes03', brow=('eyebrow004', (.30, 1.1, .0015))),
    dict(sex='male', ages={'young': 1.}, shapes={'head/head-rectangular': .35, 'eyes/?-eye-eyefold-down': .4, 'nose/nose-width2-decr': .2, 'chin/chin-height-incr': .15},
         skin=(skin('male', 'young', 3), (.658, .386, .250)), hair='short02', lash='eyelashes03', brow=('eyebrow004', (.37, 1.6, .002))),
    dict(sex='female', ages={'young': .6, 'old': .4}, shapes={'head/head-square': .15, 'cheek/?-cheek-bones-incr': .3, 'mouth/mouth-scale-horiz-incr': .15},
         skin=(skin('female', 'middleage', 2), (.791, .485, .337)), hair='toigo_curled_under_bob', lash='eyelashes03', brow=('eyebrow001', (.0, 1.1, 0.))),
    dict(sex='male', ages={'young': .85, 'old': .15}, shapes={'head/head-diamond': .25, 'chin/chin-triangle': .2, 'eyes/?-eye-scale-incr': .15, 'nose/nose-hump-incr': .15},
         skin=(skin('male', 'young', 3), (.658, .386, .250)), hair='short02', lash='eyelashes03', brow=('eyebrow008', (.20, 1.25, .002))),
    dict(sex='female', senior=True, ages={'old': 1.}, shapes={'head/head-round': .25, 'eyes/?-eye-eyefold-down': .35},
         skin=(skin('female', 'old', 2), (.761, .371, .216)), hair='short02', lash='eyelashes03', brow=('eyebrow001', (.0, 1.1, 0.))),
    dict(sex='male', senior=True, ages={'old': 1.}, shapes={'head/head-rectangular': .2, 'head/head-fat-decr': .2},
         skin=(skin('male', 'old', 2), (.604, .227, .105)), hair='short04', lash='eyelashes03', brow=('eyebrow009', (.03, 1.0, .0015))),
    dict(sex='female', ages={'young': 1.}, shapes={'head/head-invertedtriangular': .3, 'head/head-scale-horiz-decr': .15, 'eyes/?-eye-eyefold-down': .3, 'eyes/?-eye-corner2-up': .3, 'nose/nose-scale-horiz-decr': .15, 'mouth/mouth-scale-horiz-decr': .2, 'chin/chin-height-decr': .2},
         skin=(skin('female', 'young', 3), (.839, .509, .347)), hair='ponytail01', lash='eyelashes02', brow=('eyebrow004', (.22, 1.0, .001))),
    dict(sex='male', ages={'young': .95, 'old': .05}, shapes={'head/head-round': .45, 'head/head-fat-incr': .25, 'eyes/?-eye-eyefold-down': .55, 'eyes/?-eye-height2-decr': .2, 'nose/nose-scale-horiz-incr': .2, 'mouth/mouth-lowerlip-volume-incr': .3},
         skin=(skin('male', 'young', 3), (.658, .386, .250)), hair='short01', lash='eyelashes03', brow=('eyebrow004', (.32, 1.45, .002))),
    dict(sex='female', ages={'young': .75, 'old': .25}, shapes={'head/head-rectangular': .3, 'cheek/?-cheek-volume-decr': .2, 'eyes/?-eye-eyefold-down': .45, 'eyes/?-eye-scale-decr': .15, 'nose/nose-scale-vert-incr': .2, 'mouth/mouth-upperlip-volume-decr': .3},
         skin=(skin('female', 'middleage', 2), (.791, .485, .337)), hair='toigo_curled_under_bob_with_bangs', lash='eyelashes03', brow=('eyebrow001', (-.04, 1.0, .001))),
    dict(sex='male', ages={'young': .72, 'old': .28}, shapes={'head/head-oval': .35, 'cheek/?-cheek-bones-incr': .35, 'eyes/?-eye-corner2-down': .25, 'eyes/?-eye-eyefold-down': .3, 'nose/nose-width3-incr': .25, 'chin/chin-width-decr': .15},
         skin=(skin('male', 'middleage', 2), (.723, .407, .250)), hair='short01', lash='eyelashes03', brow=('eyebrow008', (.16, 1.05, .0015))),
    dict(sex='female', ages={'young': 1.}, shapes={'head/head-diamond': .3, 'cheek/?-cheek-bones-incr': .2, 'eyes/?-eye-trans-out': .15, 'eyes/?-eye-eyefold-down': .6, 'nose/nose-point-up': .2, 'nose/nose-width1-incr': .2, 'mouth/mouth-scale-horiz-incr': .2, 'mouth/mouth-lowerlip-volume-incr': .2},
         skin=(skin('female', 'young', 3), (.839, .509, .347)), hair='long01', lash='eyelashes03', brow=('eyebrow001', (.05, 1.0, .0005))),
    dict(sex='male', ages={'young': 1.}, shapes={'head/head-triangular': .25, 'eyes/?-eye-trans-in': .1, 'eyes/?-eye-scale-decr': .1, 'eyes/?-eye-eyefold-down': .5, 'nose/nose-curve-convex': .2, 'mouth/mouth-scale-horiz-incr': .2, 'chin/chin-bones-incr': .2, 'ears/?-ear-wing-incr': .3},
         skin=(skin('male', 'young', 3), (.658, .386, .250)), hair='short02', lash='eyelashes03', brow=('eyebrow009', (.05, 1.2, .0015))),
    dict(sex='female', senior=True, ages={'old': 1.}, shapes={'head/head-oval': .3, 'cheek/?-cheek-volume-decr': .25, 'eyes/?-eye-eyefold-down': .5, 'eyes/?-eye-corner2-down': .25, 'mouth/mouth-scale-horiz-incr': .2},
         skin=(skin('female', 'old', 2), (.761, .371, .216)), hair='afro01', lash='eyelashes03', brow=('eyebrow009', (.0, .9, 0.))),
    dict(sex='male', senior=True, ages={'old': 1.}, shapes={'head/head-round': .3, 'head/head-fat-incr': .25, 'eyes/?-eye-eyefold-down': .5, 'nose/nose-volume-incr': .25, 'ears/?-ear-scale-incr': .2},
         skin=(skin('male', 'old', 2), (.604, .227, .105)), hair='short02', lash='eyelashes03', brow=('eyebrow004', (.30, 1.1, .001))),
    dict(sex='female', ages={'young': 0.9, 'old': 0.1}, shapes={'head/head-square': 0.25, 'head/head-scale-vert-decr': 0.15, 'cheek/?-cheek-volume-incr': 0.15, 'eyes/?-eye-eyefold-down': 0.4, 'eyes/?-eye-corner2-down': 0.15, 'nose/nose-scale-vert-decr': 0.2, 'mouth/mouth-lowerlip-volume-incr': 0.25},
         skin=(skin('female', 'young', 3), (.839, .509, .347)), hair='toigo_blunt_bob', lash='eyelashes03', brow=('eyebrow001', (0.08, 0.95, 0.001))),
    dict(sex='male', ages={'young': 0.55, 'old': 0.45}, shapes={'head/head-round': 0.25, 'cheek/?-cheek-volume-incr': 0.25, 'eyes/?-eye-eyefold-down': 0.6, 'nose/nose-volume-incr': 0.2, 'mouth/mouth-scale-horiz-decr': 0.1, 'ears/?-ear-scale-incr': 0.15},
         skin=(skin('male', 'middleage', 2), (.723, .407, .250)), hair='short02', lash='eyelashes03', brow=('eyebrow004', (0.26, 1.25, 0.001))),
    dict(sex='female', ages={'young': 0.5, 'old': 0.5}, shapes={'head/head-oval': 0.2, 'head/head-fat-incr': 0.2, 'eyes/?-eye-eyefold-down': 0.35, 'eyes/?-eye-height2-decr': 0.2, 'nose/nose-width2-incr': 0.2, 'mouth/mouth-scale-horiz-decr': 0.1, 'chin/chin-width-incr': 0.15},
         skin=(skin('female', 'middleage', 2), (.791, .485, .337)), hair='toigo_inverted_bob', lash='eyelashes03', brow=('eyebrow009', (0.02, 0.95, 0.0005))),
    dict(sex='male', ages={'young': 1.0}, shapes={'head/head-invertedtriangular': 0.25, 'head/head-scale-horiz-decr': 0.1, 'eyes/?-eye-scale-incr': 0.1, 'eyes/?-eye-eyefold-down': 0.25, 'eyes/?-eye-corner2-up': 0.2, 'nose/nose-point-up': 0.15, 'mouth/mouth-upperlip-volume-incr': 0.2, 'chin/chin-width-decr': 0.2},
         skin=(skin('male', 'young', 3), (.658, .386, .250)), hair='short04', lash='eyelashes03', brow=('eyebrow009', (.05, 1.0, .0010))),
    dict(sex='female', ages={'young': 1.0}, shapes={'head/head-oval': 0.25, 'head/head-fat-incr': 0.15, 'eyes/?-eye-trans-out': 0.1, 'eyes/?-eye-eyefold-down': 0.55, 'eyes/?-eye-scale-decr': 0.1, 'nose/nose-scale-horiz-incr': 0.25, 'mouth/mouth-scale-horiz-decr': 0.15, 'chin/chin-height-decr': 0.15},
         skin=(skin('female', 'young', 3), (.839, .509, .347)), hair='long01', lash='eyelashes02', brow=('eyebrow004', (0.26, 1.05, 0.001))),
    dict(sex='male', ages={'young': 0.8, 'old': 0.2}, shapes={'head/head-rectangular': 0.25, 'head/head-fat-decr': 0.2, 'cheek/?-cheek-volume-decr': 0.2, 'eyes/?-eye-trans-in': 0.1, 'eyes/?-eye-eyefold-down': 0.45, 'nose/nose-scale-vert-incr': 0.2, 'mouth/mouth-scale-horiz-decr': 0.1, 'chin/chin-height-incr': 0.2},
         skin=(skin('male', 'young', 3), (.658, .386, .250)), hair='short04', lash='eyelashes03', brow=('eyebrow008', (0.22, 1.2, 0.002))),
    dict(sex='female', senior=True, ages={'old': 1.0}, shapes={'head/head-square': 0.2, 'head/head-fat-incr': 0.25, 'eyes/?-eye-eyefold-down': 0.45, 'nose/nose-volume-incr': 0.2, 'mouth/mouth-scale-horiz-decr': 0.1, 'chin/chin-width-incr': 0.15},
         skin=(skin('female', 'old', 2), (.761, .371, .216)), hair='toigo_curled_under_bob', lash='eyelashes03', brow=('eyebrow001', (0.02, 1.0, 0.0005))),
    dict(sex='male', senior=True, ages={'old': 1.0}, shapes={'head/head-diamond': 0.25, 'cheek/?-cheek-bones-incr': 0.25, 'eyes/?-eye-corner2-down': 0.25, 'eyes/?-eye-eyefold-down': 0.45, 'nose/nose-width3-incr': 0.15, 'mouth/mouth-scale-horiz-incr': 0.15, 'ears/?-ear-wing-incr': 0.15},
         skin=(skin('male', 'old', 2), (.604, .227, .105)), hair='short04', lash='eyelashes03', brow=('eyebrow008', (0.12, 1.05, 0.001))),
    dict(sex='female', ages={'young': 1.0}, shapes={'head/head-round': 0.3, 'head/head-scale-vert-decr': 0.15, 'cheek/?-cheek-volume-incr': 0.3, 'eyes/?-eye-scale-incr': 0.1, 'eyes/?-eye-eyefold-down': 0.45, 'nose/nose-point-up': 0.25, 'nose/nose-scale-vert-decr': 0.15, 'mouth/mouth-lowerlip-volume-incr': 0.15, 'chin/chin-height-decr': 0.1},
         skin=(skin('female', 'young', 3), (.839, .509, .347)), hair='toigo_inverted_bob_with_bangs', lash='eyelashes02', brow=('eyebrow001', (0.03, 1.05, 0.0005))),
    dict(sex='male', ages={'young': 1.0}, shapes={'head/head-oval': 0.3, 'eyes/?-eye-eyefold-down': 0.5, 'eyes/?-eye-corner2-up': 0.1, 'nose/nose-scale-vert-incr': 0.1, 'nose/nose-width1-incr': 0.15, 'mouth/mouth-lowerlip-volume-incr': 0.2, 'chin/chin-width-incr': 0.1},
         skin=(skin('male', 'young', 3), (.658, .386, .250)), hair='short02', mirror=True, full=1.02, lash='eyelashes03', brow=('eyebrow008', (0.18, 1.35, 0.0015))),
    dict(sex='female', ages={'young': 0.8, 'old': 0.2}, shapes={'head/head-invertedtriangular': 0.2, 'cheek/?-cheek-bones-incr': 0.15, 'eyes/?-eye-eyefold-down': 0.5, 'eyes/?-eye-trans-out': 0.1, 'nose/nose-width2-incr': 0.1, 'mouth/mouth-scale-horiz-incr': 0.1, 'mouth/mouth-upperlip-volume-decr': 0.15, 'chin/chin-width-decr': 0.1},
         skin=(skin('female', 'middleage', 2), (.791, .485, .337)), hair='ponytail01', mirror=True, lash='eyelashes03', brow=('eyebrow009', (0.03, 0.95, 0.001))),
    dict(sex='male', ages={'young': 0.7, 'old': 0.3}, shapes={'head/head-square': 0.2, 'cheek/?-cheek-bones-incr': 0.2, 'eyes/?-eye-eyefold-down': 0.55, 'eyes/?-eye-height2-decr': 0.15, 'nose/nose-scale-horiz-incr': 0.2, 'nose/nose-point-down': 0.1, 'mouth/mouth-scale-horiz-incr': 0.15, 'chin/chin-bones-incr': 0.1},
         skin=(skin('male', 'middleage', 2), (.723, .407, .250)), hair='short04', mirror=True, full=1.015, lash='eyelashes03', brow=('eyebrow004', (0.28, 1.35, 0.0015))),
    dict(sex='female', ages={'young': 1.0}, shapes={'head/head-rectangular': 0.2, 'head/head-scale-horiz-decr': 0.1, 'cheek/?-cheek-volume-decr': 0.1, 'eyes/?-eye-eyefold-down': 0.35, 'eyes/?-eye-corner2-up': 0.15, 'nose/nose-scale-horiz-decr': 0.1, 'nose/nose-scale-vert-incr': 0.1, 'mouth/mouth-scale-horiz-incr': 0.1, 'chin/chin-height-incr': 0.1},
         skin=(skin('female', 'young', 3), (.839, .509, .347)), hair='long01', mirror=True, lash='eyelashes02', brow=('eyebrow008', (0.1, 0.85, 0.001))),
    dict(sex='male', ages={'young': 1.0}, shapes={'head/head-square': 0.15, 'head/head-fat-incr': 0.35, 'cheek/?-cheek-volume-incr': 0.3, 'eyes/?-eye-eyefold-down': 0.6, 'eyes/?-eye-scale-decr': 0.15, 'nose/nose-volume-incr': 0.15, 'mouth/mouth-lowerlip-volume-incr': 0.15, 'chin/chin-width-incr': 0.2},
         skin=(skin('male', 'young', 3), (.658, .386, .250)), hair='short04', lash='eyelashes03', brow=('eyebrow009', (0.04, 1.25, 0.001))),
    dict(sex='female', ages={'young': 0.45, 'old': 0.55}, shapes={'head/head-round': 0.2, 'cheek/?-cheek-volume-incr': 0.2, 'eyes/?-eye-eyefold-down': 0.5, 'eyes/?-eye-corner2-down': 0.15, 'nose/nose-scale-horiz-incr': 0.15, 'mouth/mouth-scale-horiz-incr': 0.1, 'chin/chin-height-decr': 0.1},
         skin=(skin('female', 'middleage', 2), (.791, .485, .337)), hair='toigo_curled_under_bob', mirror=True, lash='eyelashes03', brow=('eyebrow001', (0.02, 0.95, 0.0005))),
    dict(sex='male', ages={'young': 0.5, 'old': 0.5}, shapes={'head/head-rectangular': 0.15, 'head/head-fat-decr': 0.1, 'cheek/?-cheek-bones-incr': 0.25, 'eyes/?-eye-eyefold-down': 0.45, 'eyes/?-eye-corner2-down': 0.15, 'nose/nose-width3-incr': 0.15, 'nose/nose-hump-incr': 0.1, 'mouth/mouth-scale-horiz-decr': 0.1, 'ears/?-ear-scale-incr': 0.1},
         skin=(skin('male', 'middleage', 2), (.723, .407, .250)), hair='short02', mirror=True, full=0.99, lash='eyelashes03', brow=('eyebrow009', (0.05, 1.1, 0.001))),
    dict(sex='female', senior=True, ages={'old': 0.85, 'young': 0.15}, shapes={'head/head-diamond': 0.15, 'cheek/?-cheek-bones-incr': 0.15, 'eyes/?-eye-eyefold-down': 0.45, 'eyes/?-eye-corner2-down': 0.15, 'nose/nose-width1-incr': 0.15, 'mouth/mouth-lowerlip-volume-decr': 0.1},
         skin=(skin('female', 'old', 2), (.761, .371, .216)), hair='short02', mirror=True, full=1.02, lash='eyelashes03', brow=('eyebrow009', (0.02, 0.85, 0.0005))),
    dict(sex='male', senior=True, ages={'old': 0.85, 'young': 0.15}, shapes={'head/head-oval': 0.25, 'cheek/?-cheek-volume-decr': 0.15, 'eyes/?-eye-eyefold-down': 0.5, 'eyes/?-eye-height2-decr': 0.1, 'nose/nose-scale-vert-incr': 0.1, 'mouth/mouth-scale-horiz-incr': 0.1, 'chin/chin-height-incr': 0.1},
         skin=(skin('male', 'old', 2), (.604, .227, .105)), hair='short02', mirror=True, lash='eyelashes03', brow=('eyebrow009', (0.05, 1.05, 0.001))),
    dict(sex='female', senior=True, ages={'old': 1.0}, shapes={'head/head-rectangular': 0.15, 'head/head-fat-decr': 0.15, 'eyes/?-eye-eyefold-down': 0.4, 'nose/nose-scale-vert-incr': 0.1, 'mouth/mouth-scale-horiz-incr': 0.1, 'chin/chin-width-decr': 0.1},
         skin=(skin('female', 'old', 2), (.761, .371, .216)), hair='toigo_inverted_bob', mirror=True, full=0.99, lash='eyelashes03', brow=('eyebrow001', (0.0, 0.9, 0.0))),
    dict(sex='male', senior=True, ages={'old': 1.0}, shapes={'head/head-square': 0.2, 'cheek/?-cheek-volume-incr': 0.15, 'eyes/?-eye-eyefold-down': 0.55, 'eyes/?-eye-corner2-down': 0.15, 'nose/nose-scale-horiz-incr': 0.15, 'mouth/mouth-scale-horiz-decr': 0.05, 'ears/?-ear-scale-incr': 0.25},
         skin=(skin('male', 'old', 2), (.604, .227, .105)), hair='short04', mirror=True, full=1.01, lash='eyelashes03', brow=('eyebrow004', (0.26, 1.1, 0.001))),
]
# What they have in common beyond the shapes above: a low bridge of the nose,
# eyes that lie forward under a smooth lid, a shallow brow.
COMMON = {
    'nose/nose-greek-decr': .30, 'nose/nose-scale-depth-decr': .25, 'nose/nose-hump-decr': .15,
    'eyes/?-eye-epicanthus-in': .30, 'eyes/?-eye-eyefold-convex': .30, 'eyes/?-eye-push1-out': .20,
}
HAIR_MEANS = {
    'toigo_blunt_bob': (.1329, .0404, .0116),
    'toigo_inverted_bob': (.1329, .0404, .0116),
    'toigo_inverted_bob_with_bangs': (.1329, .0404, .0116),
    'long01': (.0433, .0182, .0114),
    'afro01': (.0065, .0025, .0025),
    'short01': (.013, .013, .013),
    'toigo_curled_under_bob_with_bangs': (.1329, .0404, .0116),
    'short02': (.0715, .046, .032),
    'short04': (.0185, .0185, .0185),
    'ponytail01': (.1100, .0503, .0254),
    'toigo_curled_under_bob': (.2932, .1079, .0447),
    'toigo_blunt_bob_with_bangs': (.1329, .0404, .0116),
}
HAIR_FILES = {
    'toigo_blunt_bob': ('bob_blunt.obj', 'toigo_blunt_bob.mhclo', '../toigo_blunt_bob_with_bangs/AuburnHair.png'),
    'toigo_inverted_bob': ('bob_inverted.obj', 'toigo_inverted_bob.mhclo', '../toigo_blunt_bob_with_bangs/AuburnHair.png'),
    'toigo_inverted_bob_with_bangs': ('bob_inverted_bangs.obj', 'toigo_inverted_bob_with_bangs.mhclo', '../toigo_blunt_bob_with_bangs/AuburnHair.png'),
    'afro01': ('afro01.obj', 'afro01.mhclo', 'afro_diffuse.png'),
    'toigo_curled_under_bob_with_bangs': ('bob_curled_under_bangs.obj', 'toigo_curled_under_bob_with_bangs.mhclo', '../toigo_blunt_bob_with_bangs/AuburnHair.png'),
    'toigo_curled_under_bob': ('bob_curled_under.obj', 'toigo_curled_under_bob.mhclo', 'GingerHair.png'),
    'toigo_blunt_bob_with_bangs': ('bob_blunt_bangs.obj', 'toigo_blunt_bob_with_bangs.mhclo', 'AuburnHair.png'),
}


def draped(vertices):
    """Long hair lies on the back of a coat and ends below the shoulder blades."""
    # How far behind the axis the thickest coats reach, by height in metres.
    back = ((1.20, .150), (1.25, .149), (1.30, .141), (1.35, .127), (1.38, .115), (1.41, .098), (1.44, .080), (1.47, .072))
    out = []
    for (x, y, z), n, uv in vertices:
        if y < 1.44:
            y = 1.44 - (1.44 - y) * (.21 / .446)
        down = ease((1.49 - y) / .08)
        at = min(max(y, back[0][0]), back[-1][0])
        (a, near), (b, far) = next((p, q) for p, q in zip(back, back[1:]) if at <= q[0])
        behind = near + (far - near) * (at - a) / (b - a)
        # The innermost of its layers touches the cloth.
        lies = -behind - .004 - .4 * max(-.070 - z, 0.)
        z += down * min(lies - z, 0.)
        # No fold of it stands out behind the rest.
        z = max(z, -.1695)
        # Drawn together where the shoulders begin.
        x *= 1 - .22 * down
        out.append(((x, y, z), n, uv))
    return out


def make(who):
    points, uv, faces = BASE
    body = list(points)
    for age, k in who['ages'].items():
        bend(body, f'macrodetails/asian-{who["sex"]}-{age}', k)
        bend(body, f'macrodetails/universal-{who["sex"]}-{age}-averagemuscle-averageweight', k)
    for name, k in [*COMMON.items(), *who['shapes'].items()]:
        for side in 'lr' if '?' in name else ' ':
            bend(body, name.replace('?', side), k)
    # Awake and at ease rather than blank.
    face = 'expression/units/asian/'
    for side in ('left', 'right'):
        for name, k in ((f'eyebrows-{side}-up', .35), (f'eye-{side}-opened-up', .2)):
            bend(body, face + name, k)
    bend(body, face + 'mouth-corner-puller', .38)

    # Eyes level with those of the resting figure, the crown inside its hair.
    folder = f'{PACK}/eyes/high-poly/high-poly'
    eyes = worn(f'{folder}.mhclo', body)
    left = [p for p in eyes if p[0] > 0]
    eye = [sum(p[k] for p in left) / len(left) for k in range(3)]
    top = max(p[1] for p in body[:13380])

    def to(p):
        return [p[0] * .1, 1.692 + (p[1] - top) * .1, .082 + (p[2] - eye[2]) * .1]

    e = to(eye)
    sheets = []

    def put(layer, mesh, name, mean, atlas=None, block=4):
        sheets.append((layer, picture(name, atlas, block), mean, *mesh))

    # As far as the collar.
    low = top - 3.35
    moved = [ATLAS.uv(t, p) if t in ATLAS.move else p for t, p in enumerate(uv)]
    face = sheet(body, moved, faces, lambda f: all(p[1] > low and abs(p[0]) < .95 for p in f), to)
    put(SKIN, face, *who['skin'], atlas=ATLAS)

    def ball(p, _):
        c = [e[0] if p[0] > 0 else -e[0], e[1], e[2]]
        # The cornea is a smaller sphere in front.
        front = ease((unit(sub(p, c))[2] - .80) / .12)
        return unit(sub(p, [c[0], c[1], c[2] + .0052 * front]))

    _, eye_uv, eye_faces = obj(f'{folder}.obj')
    # The clear shell over the iris has a corner of the picture to itself.
    eye_faces = [f for f in eye_faces if not all(eye_uv[t][0] > .87 and eye_uv[t][1] < .13 for _, t in f)]
    put(EYES, sheet(eyes, eye_uv, eye_faces, None, to, ball), f'{PACK}/eyes/materials/brown_eye.png', (1.,) * 3)

    def thing(folder, file, clothes, turn=None):
        _, uv, faces = obj(f'{folder}/{file}')
        return sheet(worn(f'{folder}/{clothes}', body), uv, faces, None, to, turn)

    lash = who['lash']
    folder = f'{PACK}/eyelashes/{lash}'
    put(LASHES, thing(folder, f'{lash}.obj', f'{lash}.mhclo'), f'{folder}/{lash}.png', (.2,) * 3)
    brow, shape = who['brow']
    folder = f'{PACK}/eyebrows/{brow}'
    vertices, triangles = thing(folder, f'{brow}.obj', f'{brow}.mhclo')
    put(BROWS, (level(vertices, Front(*face), shape), triangles), f'{folder}/{brow}.png', (.03,) * 3)

    def crown(p, n):
        out = unit(sub(p, [0., 1.57, 0.]))
        return unit([.6 * (a + b) for a, b in zip(n, out)])

    hair = who['hair']
    file, clothes, img = HAIR_FILES.get(hair, (f'{hair}.obj', f'{hair}.mhclo', f'{hair}_diffuse.png'))
    folder = f'{HAIRS if hair.startswith("toigo") else PACK + "/hair"}/{hair}'
    where = f'{HAIRS}/{img[3:]}' if img.startswith('../') else f'{folder}/{img}'
    vertices, triangles = thing(folder, file, clothes, crown)
    if who.get('mirror'):
        vertices = [((-x, y, z), [-n[0], n[1], n[2]], t) for (x, y, z), n, t in vertices]
        triangles = [(a, c, b) for a, b, c in triangles]
    full = who.get('full', 1.)
    vertices = [((x, y + (full - 1) * ease((y - 1.60) / .10) * (y - 1.55), z), n, t) for (x, y, z), n, t in vertices]
    if hair == 'long01':
        vertices = draped(vertices)
    if hair == 'short01':
        # The cap alone. The small tufts all over it have hard edges, which
        # look like a net up close.
        cap = [vertices[i][2][0] < .705 and vertices[i][2][1] < .938 for i in range(len(vertices))]
        triangles = [t for t in triangles if all(cap[i] for i in t)]
        used = sorted({i for t in triangles for i in t})
        place = {i: n for n, i in enumerate(used)}
        vertices = [vertices[i] for i in used]
        triangles = [tuple(place[i] for i in t) for t in triangles]
    put(HAIR, (vertices, triangles), where, HAIR_MEANS[hair], block=6)
    return sheets


def pack(who, sheets):
    out = struct.pack('<4sBBB', b'SRF1', who['sex'] == 'female', who.get('senior', False), len(sheets))
    for layer, img, mean, vertices, triangles in sheets:
        out += struct.pack('<BB3fHH', layer, img, *mean, len(vertices), len(triangles))
        for (x, y, z), n, (u, v) in vertices:
            at = [round(q * 1e5) for q in (x, y - 1.5, z)]
            # Some hair passes the edge of its picture by a texel or so.
            assert -.02 <= u <= 1.02 and -.02 <= v <= 1.02, (layer, u, v)
            out += struct.pack('<6h2H', *at, *(round(q * 32767) for q in n), *(round(min(max(q, 0.), 1.) * 65535) for q in (u, v)))
        for t in triangles:
            out += struct.pack('<3H', *t)
    return out


BASE = obj(f'{DATA}/3dobjs/base.obj', 'body')
ATLAS = Atlas(*BASE)
OUT.mkdir(exist_ok=True)
for old in [*OUT.glob('head-*.bin'), *OUT.glob('picture-*.bin')]:
    old.unlink()
files = {}
for i, who in enumerate(PEOPLE):
    sheets = make(who)
    data = pack(who, sheets)
    (OUT / f'head-{i}.bin').write_bytes(data)
    files[f'head-{i}.bin'] = {'bytes': len(data), 'sha256': sha256(data).hexdigest(), 'triangles': sum(len(s[4]) for s in sheets)}
    print(i, [(len(s[3]), len(s[4])) for s in sheets])
for entry, data in zip(names, chains):
    (OUT / entry['file']).write_bytes(data)
    files[entry['file']] = {**{k: v for k, v in entry.items() if k != 'file'}, 'bytes': len(data), 'sha256': sha256(data).hexdigest()}
where = {
    DATA: 'https://github.com/makehumancommunity/makehuman/tree/a8bc2d54ff0ac92e78ff71431b1023eda42bf482/makehuman/data',
    PACK: 'https://files.makehumancommunity.org/asset_packs/makehuman_system_assets/makehuman_system_assets_cc0.zip',
    'packs/hair01': 'https://files.makehumancommunity.org/asset_packs/hair01/hair01_cc0.zip',
}
(OUT / 'sources.json').write_text(json.dumps({'license': 'CC0-1.0', 'from': where, 'files': files, 'sources': dict(sorted(used.items()))}, ensure_ascii=False, indent=2) + '\n')
print('pictures', sum(map(len, chains)), 'heads', sum(f['bytes'] for n, f in files.items() if n.startswith('head')))
