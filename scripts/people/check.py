"""Inspect one converted wardrobe entry without a renderer or source assets."""
import argparse
import hashlib
import json
from math import dist
from pathlib import Path
from convert import HEADER, VERTEX, TRI, SOURCES, bounds, check


def validate(path):
    data = path.read_bytes()
    key = path.stem
    manifest = json.loads((path.parent / "sources.json").read_text(encoding="utf-8"))[key]
    check(manifest["author"] == "MRT" and manifest["license"] == "CC0", "unapproved source")
    folder, filename, zone = SOURCES[key]
    check(manifest["asset"] == f"packs/{folder}/{filename}", "wrong source")
    check(manifest["sha256"] == hashlib.sha256(data).hexdigest(), "asset changed")
    magic, paint, count, n = HEADER.unpack_from(data)
    check(magic == b"CCG1" and zone == paint == manifest["zone"], "bad header")
    end = HEADER.size + count * VERTEX.size
    check(len(data) == manifest["size"] == end + n * TRI.size, "bad length")
    check(100 < count <= 5000 and 100 < n <= 10000, "empty or oversized")
    allowed = {"bob": {4}, "wool": {0, 15, 16, 19, 20}, "boots": {17, 18, 21, 22},
               "knit": {0, 1, 2, 6, 7, 11, 12}}
    pts, bones, luma = [], set(), []
    for record in VERTEX.iter_unpack(data[HEADER.size:end]):
        x, y, z, a, b, c, light, i, j, k, u, v = record
        check(abs(x) <= 3900 and 0 <= y <= 17600 and abs(z) <= 2700, "envelope")
        check(0.98 <= (a * a + b * b + c * c) / (127 * 127) <= 1.02, "normal")
        check(max(i, j, k) < 23 and u + v <= 255, "weight")
        bones.update(ix for ix, w in zip((i, j, k), (u, v, 255 - u - v)) if w > 0)
        pts.append((x * 0.0001, y * 0.0001, z * 0.0001))
        luma.append(light)
    check(min(luma) > 0 and bones == allowed[key], "colour or joint set")
    lengths, referenced = [], set()
    for tri in TRI.iter_unpack(data[end:]):
        check(max(tri) < count and len(set(tri)) == 3, "index")
        referenced.update(tri)
        lengths.extend(dist(pts[i], pts[j]) for i, j in zip(tri, tri[1:] + tri[:1]))
    check(len(referenced) == count and min(lengths) > 0, "unused point or collapsed edge")
    checks = {"bob": [(0., 1.714, 0.014)], "knit": [(0.2687, 0.8434, 0.), (-0.2687, 0.8434, 0.)],
              "wool": [(.094, .09, 0.), (-.094, .09, 0.)], "boots": [(.094, 0., 0.), (-.094, 0., 0.)]}
    gaps = [min(dist(p, q) for q in pts) for p in checks[key]]
    check(max(gaps) < 0.08, "missing landmark")
    if key == "bob":
        check(not any(abs(x) < .041 and 1.562 < y < 1.596 and z > .092 for x, y, z in pts), "hair across eyes")
    print(key, "vertices", count, "triangles", n, "bytes", len(data), "bones", sorted(bones),
          "largest edge mm", round(max(lengths) * 1000, 2), "anchor distances mm", [round(g * 1000, 2) for g in gaps])
    print("box", [[round(a, 4), round(b, 4)] for a, b in bounds(pts)])


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("path", type=Path)
    validate(cli.parse_args().path)
