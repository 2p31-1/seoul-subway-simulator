#!/bin/bash
# Run after a release build. Optional arguments are case-sensitive route keys.
set -eu
cd "$(dirname "$0")/.."
exec python3 - "$@" <<'PY'
import json
import math
import struct
import subprocess
import sys
from itertools import groupby
from pathlib import Path

release = Path("target/release")
binary = release / "seoul-metal"
catalogs = [p for p in release.glob("build/seoul-metal-*/out/routes.json")
            if p.with_name("tracks.bin").is_file()]
if not binary.is_file() or not catalogs:
    sys.exit("Expected target/release/seoul-metal and compiled routes.json + tracks.bin")
catalog = max(catalogs, key=lambda p: p.stat().st_mtime_ns)
routes = {r["key"]: r for r in json.loads(catalog.read_bytes()) if r["dir"] == 1}
keys = sys.argv[1:] or ["K1", "K2", "K9", "Ke", "Ko", "Kl"]
for key in keys:
    if key not in routes:
        sys.exit(f"Unknown route {key}; choose from: {' '.join(routes)}")

out = Path("target/check/fleet")
out.mkdir(parents=True, exist_ok=True)
tracks = catalog.with_name("tracks.bin").read_bytes()
row = struct.Struct("<12f")  # scripts/routes.mjs: every 4 m starting at -240 m


def location(route):
    def sample(i):
        return row.unpack_from(tracks, route["offset"] + i * row.size)

    # Keep the entire consist and camera clear of platforms (even skipped
    # stops) and portals. Prefer the longest open-air stretch. Ko and Kl
    # have no surface track, so use a continuous tunnel there instead.
    length = route["car_length"]
    lead_shift = (route["cars"] - 1) * length / 2
    margin = route["cars"] * length / 2 + 24
    spans = []
    stops = route["stops"]
    for left, right in zip(stops, stops[1:]):
        first = math.ceil((left["d"] + left["length"] / 2 + 240) / 4)
        last = math.floor((right["d"] - right["length"] / 2 + 240) / 4)
        for tunnel, indices in groupby(range(first, last + 1), lambda i: sample(i)[9]):
            start = next(indices)
            end = max(indices, default=start)
            if (end - start) * 4 >= 2 * margin + 4:
                spans.append((not tunnel, end - start, start))
    if not spans:
        sys.exit(f"{route['key']}: no clear stretch between stations")
    surface, size, start = max(spans)
    # Snap the lead car centre to a sample so the camera needs no interpolation.
    i = round(start + size / 2 + lead_shift / 4)
    lead = i * 4 - 240
    centre = lead - lead_shift
    stop = next(s for s in stops if s["serve"])
    return stop["code"], centre - stop["d"], sample(i), surface


for key in keys:
    route = routes[key]
    station, offset, frame, surface = location(route)
    x, y, z, dx, dz, pitch, roll, gap, _, _, side, _ = frame
    length = route["car_length"]
    print(key, station, f"+{offset:.2f} m", "surface" if surface else "tunnel", flush=True)
    common = [binary, "--route", key, "--direction", "1", "--station", station,
              "--offset", str(offset), "--time", "12:00", "--hide-hud", "--mute"]

    def capture(name, *args):
        file = out / f"{key}-{name}.png"
        if file.exists():
            file.unlink()
        subprocess.run([*common, "--capture", file, *args], check=True)
        if not file.is_file() or not file.stat().st_size:
            sys.exit(f"Missing capture: {file}")
        print(file, flush=True)

    def point(across, height, along):
        # Route::sample: bank around forward, then account for grade.
        lateral = side * across
        right = lateral * math.cos(roll) - height * math.sin(roll)
        up = lateral * math.sin(roll) + height * math.cos(roll)
        forward = along * math.cos(pitch) - up * math.sin(pitch)
        world = (x - dz * right + dx * forward,
                 y + up * math.cos(pitch) + along * math.sin(pitch),
                 z + dx * right + dz * forward)
        return ",".join(f"{v:.4f}" for v in world)

    # Look down the flank from the adjacent track, inside any tunnel wall.
    across = min(gap + 1.5, 6 if surface else 4.2) if gap >= 2 else 2.5
    capture("flank", "--eye", point(across, 2.12, length * .18),
            "--look-at", point(1.5, 2.0, length * .07), "--fov", "54")
    capture("underfloor", "--eye", point(min(across, 4.), .54, length * .285),
            "--look-at", point(1, .59, length * .335), "--fov", "41")
    capture("saloon", "--view", "saloon")
PY
