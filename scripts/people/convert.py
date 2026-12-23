"""Offline conversion of four explicitly approved MakeHuman garments.

Read text OBJ coordinates and polygons only. Never decode images or run upstream
tools. --inspect reports extents and provenance without producing a game asset.
"""
import argparse
import hashlib
import json
import math
import re
import struct
from pathlib import Path

# Source paths are fixed. Refuse pack-wide statements and check both headers.
SOURCES = {
    "bob": ("hair01/hair/toigo_blunt_bob", "bob_blunt.obj", 2),
    "knit": ("shirts01/clothes/toigo_fisherman_sweater", "sweater_fisherman.obj", 3),
    "wool": ("pants01/clothes/toigo_wool_pants", "pants_wool.obj", 5),
    "boots": ("shoes01/clothes/toigo_ankle_boots_male", "boots_ankle_male.obj", 6),
}
# CCG1, paint zone, vertex count, triangle count. See cc0.rs.
HEADER = struct.Struct("<4sBHH")
VERTEX = struct.Struct("<3h3bB3B2B")
TRI = struct.Struct("<3H")


def check(condition, reason):
    if not condition:
        raise ValueError(reason)


def text(folder, name):
    path = folder / name
    check(path.resolve().parent == folder and not path.is_symlink(), name)
    check(0 < path.stat().st_size <= 1024**2, "unexpected size for " + name)
    data = path.read_bytes()
    lines = data.decode("utf-8-sig").splitlines()
    licenses = [s.strip().casefold() for s in lines if re.match(r"^#\s*licen[cs]e\b", s, re.I)]
    check(licenses == ["# license cc0"], "not explicitly CC0: " + name)
    check("# author MRT" in lines[:6], "unrecognised author: " + name)
    return lines, hashlib.sha256(data).hexdigest()


def read(root, key):
    label, filename, zone = SOURCES[key]
    relative = "packs/" + label
    approved = (root / "ALLOWED.txt").read_text(encoding="utf-8").splitlines()
    check(relative + "\tCC0 in file" in approved, "unapproved " + relative)
    directory = root / relative
    check(directory.resolve() == directory, "unexpected path for " + relative)
    proxy, proxy_hash = text(directory, directory.name + ".mhclo")
    check("obj_file " + filename in proxy, "unexpected OBJ reference in " + relative)
    lines, obj_hash = text(directory, filename)
    points, tris = [], []
    for line in lines:
        cols = line.split()
        if not cols:
            continue
        if cols[0] == "v":
            p = tuple(map(float, cols[1:]))
            check(len(p) == 3 and all(abs(n) < 30 for n in p), "bad point")
            points.append(p)
        elif cols[0] == "f":
            face = [int(v.split("/", 1)[0]) - 1 for v in cols[1:]]
            check(3 <= len(face) <= 4 and all(0 <= i < len(points) for i in face), "bad face")
            tris.append(tuple(face[:3]))
            if len(face) == 4:
                tris.append((face[2], face[3], face[0]))
    check(100 < len(points) < 5000 and 100 < len(tris) < 10000, "unexpected garment size")
    return points, tris, zone, dict(asset=relative + "/" + filename, author="MRT", license="CC0",
                                    obj_sha256=obj_hash, mhclo_sha256=proxy_hash)


def bounds(points):
    return [(min(x), max(x)) for x in zip(*points)]


def mix(a, b, t):
    return a + (b - a) * t


def ramp(a, b, x):
    return max(0., min(1., (x - a) / (b - a)))


def smooth(a, b, x):
    u = ramp(a, b, x)
    return u * u * (3. - 2. * u)


def sub(a, b):
    return tuple(x - y for x, y in zip(a, b))


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def unit(a):
    scale = math.sqrt(dot(a, a))
    check(scale > 1e-10, "collapsed vector")
    return tuple(x / scale for x in a)


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0])


def leg(x, y):
    # Blend left/right thighs under the crotch before transferring to the pelvis.
    thigh = 15 if x >= 0 else 19
    if y < 0.77:
        shin = smooth(0.55, 0.43, y)
        return {thigh: 1 - shin, thigh + 1: shin}
    pelvis = smooth(0.817, 0.966, y)
    left = smooth(-0.054, 0.054, x)
    return {0: pelvis, 15: (1 - pelvis) * left, 19: (1 - pelvis) * (1 - left)}


def fit_bob(p, box):
    x, y, z = [ramp(a, b, t) for (a, b), t in zip(box, p)]
    x = (x - 0.5) * 0.207
    y = mix(1.461, 1.718, y)
    z = mix(-0.106, 0.128, z)
    # Let the central part clear the brows in front of the generic face.
    central = smooth(0.065, 0.034, abs(x)) * smooth(0.058, 0.092, z)
    y += central * max(0., 1.616 - y)
    return (x, y, z), {4: 1.}


def fit_wool(p, box):
    x, y, z = p
    y = mix(0.085, 1.027, ramp(*box[1], y))
    # The source has a much wider stance. Blend away the side-dependent
    # shift above the crotch, leaving a single continuous waist.
    sign = 1. if x >= 0 else -1.
    lower = smooth(0.87, 0.73, y)
    centre = mix(1.93, 0.93, ramp(0.085, 0.80, y))
    leg_x = sign * max(0.0, 0.094 + (abs(x) - centre) * 0.093)
    x = mix(x * 0.091, leg_x, lower)
    z = z * 0.095 - mix(0.030, 0.015, smooth(0.13, 0.43, y))
    return (x, y, z), leg(x, y)


def fit_boot(p, box):
    x, y, z = p
    # Each foot has its own lateral bounds. Toe crease at z=125 mm.
    side = 0 if x > 0 else 1
    bone = 17 + 4 * side
    x = (1 - side * 2) * (0.097 + 0.009 * smooth(-7.63, -7.02, y) + 0.121 * (ramp(*box[0], abs(x)) - 0.5))
    y = 0.187 * ramp(*box[1], y)
    z = mix(-0.079, 0.196, ramp(*box[2], z)) + 0.013 * smooth(0.035, 0.125, y)
    toe = smooth(0.108, 0.145, z) * smooth(0.114, 0.065, y)
    return (x, y, z), {bone: 1. - toe, bone + 1: toe}


def frame(start, end):
    axis = unit(sub(end, start))
    across = unit(cross((0., 0., 1.), axis))
    return across, unit(cross(axis, across))


def sleeve(p, start, end, target_a, target_b):
    offset = sub(p, start)
    axis = sub(end, start)
    t = dot(offset, axis) / dot(axis, axis)
    x, z = [dot(offset, basis) * 0.093 for basis in frame(start, end)]
    right, front = frame(target_a, target_b)
    return tuple(mix(a, b, t) + x * u + z * v for a, b, u, v in zip(target_a, target_b, right, front))


def fit_knit(p, box):
    # Source control points are garment landmarks, not a transferred body.
    # Rig elbows bend with the mesh. Keep the palm and fingers procedural.
    x, y, z = p
    side = 0 if x >= 0 else 1
    x = abs(x)
    sign = 1 - side * 2
    shoulder, elbow, wrist = (1.72, 5.92, 0.21), (3.44, 4.04, 0.30), (4.84, 2.70, 1.98)
    top, mid, hand = (0.16, 1.355, -0.005), (0.2178, 1.083, -0.01), (0.2687, 0.8434, 0.)
    blend = smooth(2.98, 3.81, x)
    upper = sleeve((x, y, z), shoulder, elbow, top, mid)
    lower = sleeve((x, y, z), elbow, wrist, mid, hand)
    arm = [mix(a, b, blend) for a, b in zip(upper, lower)]
    room = 1. + 0.115 * smooth(2.75, 1.65, y)
    chest = (x * 0.098 * room, mix(0.855, 1.44, ramp(*box[1], y)), (z * 0.095 - 0.026) * room)
    arm_share = smooth(1.66, 2.33, x)
    x, y, z = (mix(a, b, arm_share) for a, b in zip(chest, arm))
    base = 5 + 5 * side
    if arm_share > 0:
        fore = smooth(1.135, 1.036, y)
        weights = {2: 1. - arm_share, base + 1: arm_share * (1. - fore), base + 2: arm_share * fore}
    else:
        hip, upper = smooth(1.1, 0.97, y), smooth(1.1, 1.22, y)
        weights = {0: hip, 1: 1 - hip - upper, 2: upper}
    return (x * sign, y, z), weights


def collar(points, faces):
    # Close the narrow front seam and turn the neck opening inwards to meet
    # the existing procedural neck. Keep the cloth separate from the face.
    edges = {(a, b) for tri in faces for a, b in zip(tri, tri[1:] + tri[:1])}
    rim = {a: b for a, b in edges if (b, a) not in edges and points[a][1] > 5}
    while rim:
        loop = []
        v = min(rim)
        while v in rim:
            loop.append(v)
            v = rim.pop(v)
        check(v == loop[0], "unfinished neckline")
        if len(loop) == 4 and max(abs(points[i][0]) for i in loop) < 0.01:
            a, b, c, d = loop
            faces.extend([(b, a, d), (d, c, b)])
            continue
        check(len(loop) == 26 and min(points[i][1] for i in loop) > 6.4, "unrecognised collar")
        start = len(points)
        for i in loop:
            x, y, z = points[i]
            points.append((x * 0.60, y + 0.018, 0.17 + (z - 0.17) * 0.62))
        for i, a in enumerate(loop):
            j = (i + 1) % len(loop)
            faces.extend([(loop[j], a, start + i), (start + i, start + j, loop[j])])


def weights(table):
    pairs = sorted(table.items(), key=lambda t: (-t[1], t[0]))
    check(len(pairs) <= 3 and all(0 <= i < 23 and 0 <= w <= 1 for i, w in pairs), "invalid weight")
    check(abs(sum(w for _, w in pairs) - 1.) < 1.e-6, "weight sum")
    pairs += [(0, 0.)] * (3 - len(pairs))
    q = [w * 255. for _, w in pairs]
    result = [int(w) for w in q]
    for i in sorted(range(3), key=lambda i: result[i] - q[i])[:255 - sum(result)]:
        result[i] += 1
    check(sum(result) == 255, "weight quantization")
    return [i for i, _ in pairs] + result[:2]


def pack(key, points, faces, zone):
    frame_box = bounds(points)
    if key == "knit":
        collar(points, faces)
    if key == "boots":
        frame_box[0] = bounds([(abs(x),) for x, _, _ in points])[0]
    fitter = {"bob": fit_bob, "wool": fit_wool, "boots": fit_boot, "knit": fit_knit}[key]
    pose, skin = zip(*(fitter(p, frame_box) for p in points))
    coords = [tuple(round(v * 10000) for v in p) for p in pose]
    normals = [[0., 0., 0.] for _ in pose]
    triangles = []
    for i, j, k in faces:
        n = cross(sub(coords[j], coords[i]), sub(coords[k], coords[i]))
        if dot(n, n) == 0:
            continue
        for t in (i, j, k):
            for axis in range(3):
                normals[t][axis] += n[axis]
        triangles.append((i, j, k))
    used = sorted({v for tri in triangles for v in tri})
    remap = {old: new for new, old in enumerate(used)}
    result = bytearray(HEADER.pack(b"CCG1", zone, len(used), len(triangles)))
    for i in used:
        x, y, z = pose[i]
        check(abs(x) < 0.39 and 0 <= y <= 1.76 and abs(z) < 0.27, "body envelope")
        n = unit(normals[i])
        k = 0.9 + 0.11 * n[1]
        if key == "bob":
            k *= 0.91 + 0.10 * math.sin(27. * math.atan2(x, z) + y * 13.)
        if key == "boots" and y < 0.023:
            k *= 0.49
        result.extend(VERTEX.pack(*coords[i], *(round(t * 127) for t in n), round(k * 200), *weights(skin[i])))
    for tri in triangles:
        result.extend(TRI.pack(*(remap[i] for i in tri)))
    return bytes(result), bounds(pose)


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("root", type=Path, help="Offline asset directory containing ALLOWED.txt")
    cli.add_argument("pieces", nargs="+", choices=list(SOURCES))
    mode = cli.add_mutually_exclusive_group(required=True)
    mode.add_argument("--inspect", action="store_true")
    mode.add_argument("--out", type=Path, help="New directory for inspection before staging")
    opt = cli.parse_args()
    outputs, manifest = {}, {}
    for key in opt.pieces:
        pts, faces, zone, record = read(opt.root.resolve(), key)
        if opt.inspect:
            print(key, len(pts), len(faces), bounds(pts), record)
            lo, hi = bounds(pts)[1]
            for i in range(12):
                band = [(x, z) for x, y, z in pts if x >= 0 and int(min(11, 12 * ramp(lo, hi, y))) == i]
                print("row", i, len(band), bounds(band))
            continue
        data, extents = pack(key, pts, faces, zone)
        outputs[key + ".bin"] = data
        record.update(zone=zone, size=len(data), sha256=hashlib.sha256(data).hexdigest())
        manifest[key] = record
        print(key, extents, len(data))
    if opt.out:
        opt.out.mkdir(parents=True, exist_ok=False)
        for name, data in outputs.items():
            (opt.out / name).write_bytes(data)
        (opt.out / "sources.json").write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
