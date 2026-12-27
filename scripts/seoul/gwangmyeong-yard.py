#!/usr/bin/env python3
"""광명역 구내의 여덟 선로를 지도에 넣는다.

    gwangmyeong-yard.py <osm.json>

osm.json은 Overpass에서 받은 railway=rail way와 그 좌표(out geom)다.
금천구청 남쪽에서 온 셔틀의 두 선로(scripts/seoul/rail-map-base.json)를 이어받아
native/metal/src/port/data/rail-map.json을 쓴다. 선로는 [x, z, 레일 높이]이고
북에서 남으로 적는다. 평면은 OSM, 높이는 추정이다. docs/rail-map.md를 본다.
"""
import json
import math
import sys
from pathlib import Path

import numpy as np
from scipy.linalg import solveh_banded

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "scripts/seoul/rail-map-base.json"
TARGET = ROOT / "native/metal/src/port/data/rail-map.json"
WAYS = {
    w["id"]: [((p["lon"] - 126.978) * 88400, (37.566 - p["lat"]) * 110990) for p in w["geometry"]]
    for w in json.load(open(sys.argv[1]))["elements"]
    if w["tags"].get("railway") == "rail"
}
# 역 가운데와 축. 통과선 way 27528141의 방향이고 남쪽이 +다.
HEART = (-8240.838, 16602.095)
AXIS = (-0.398451, 0.917190)
STEP = 2.0
# 승강장이 있는 곧은 구간(역 가운데에서 잰 거리)과 그곳의 좌우 자리.
STRAIGHT = 226.0
PLACES = {"5": 29.77, "2": 26.03, "4": 8.31, "main-down": 2.67, "main-up": -2.64, "3": -9.8, "1": -28.44, "6": -31.45}


def local(p):
    x, z = p[0] - HEART[0], p[1] - HEART[1]
    return x * AXIS[0] + z * AXIS[1], x * AXIS[1] - z * AXIS[0]


def world(t, u):
    return HEART[0] + t * AXIS[0] + u * AXIS[1], HEART[1] + t * AXIS[1] - u * AXIS[0]


def chain(*ids):
    """끝이 맞닿은 way를 북에서 남으로 잇는다."""
    out = WAYS[ids[0]]
    if local(out[0])[0] > local(out[-1])[0]:
        out = out[::-1]
    for i in ids[1:]:
        way = WAYS[i] if math.dist(WAYS[i][0], out[-1]) < 0.02 else WAYS[i][::-1]
        assert math.dist(way[0], out[-1]) < 0.02, i
        out = out + way[1:]
    return np.array([local(p) for p in out])


def sample(path, t):
    return np.interp(t, path[:, 0], path[:, 1], left=np.nan, right=np.nan)


def fair(t, raw, fixed, stiff, trust=1.0):
    """fixed는 그대로 지나고 나머지는 raw 가까이를 부드럽게 지나는 선. trust는 raw를 믿는 정도다.

    굽은 정도의 변화(3차 차분)를 줄인다. raw가 없는 곳(NaN)은 양쪽만 따른다.
    """
    n = len(t)
    weight = np.where(np.isfinite(raw), trust, 0.0)
    target = np.where(np.isfinite(raw), raw, 0.0)
    held = np.isfinite(fixed)
    weight[held], target[held] = 1e7, fixed[held]
    bands = np.zeros((4, n))
    kernel = np.array([-1.0, 3.0, -3.0, 1.0])
    for i in range(n - 3):
        for a in range(4):
            for b in range(a, 4):
                bands[3 - (b - a), i + b] += stiff * kernel[a] * kernel[b]
    bands[3] += weight
    return solveh_banded(bands, weight * target)


base = json.load(open(SOURCE))
lead = {name: np.array([local(p) for p in base["roads"][road]]) for name, road in (("5", "gwangmyeong-down"), ("6", "gwangmyeong-up"))}
level = np.array([[local(p)[0], p[2]] for p in base["roads"]["gwangmyeong-down"]])

SOUTH = 560.0
OSM = {
    "main-down": chain(876389706, 625513361, 816500832, 1035593120, 309900373, 637012983, 1035593114, 585621313, 816500834),
    "main-up": chain(876389705, 816500833, 625513362, 1035593123, 637012982, 27528141, 1035593115, 816500835, 30022188),
    "5": chain(1035593119, 664258654, 783570014, 1035593111, 309898237, 827349291),
    "6": chain(1035593126, 783570013, 664258639, 1035593118, 827349292, 309899193),
    "4": chain(347708172, 1035593113, 664258650),
    "3": chain(309898236, 1035593116, 664258646),
    "2": chain(347708179, 1035593112, 664258656),
    "1": chain(310013690, 1035593117, 664258643),
}
NORTH = {
    "4": chain(309898235, 1035593121),
    "3": chain(347708176, 1035593124),
    "2": chain(625513357, 1035593122),
    "1": chain(625513359, 1035593125),
}
LEADS = {"5": chain(310013689, 625513358, 1035593119), "6": chain(347708183, 625513360, 1035593126)}
# 갈라지는 자리: (끝 거리, 붙는 선로). 북쪽 본선은 셔틀 선로에서 갈라진다.
JOIN = {
    "main-down": (-800, "5", None, None),
    "main-up": (-812, "6", None, None),
    "4": (-352, "main-down", 354, "main-down"),
    "3": (-352, "main-up", 354, "main-up"),
    "2": (-346, "5", 470, "5"),
    "1": (-346, "6", 470, "6"),
}
grid = np.arange(-1000.0, SOUTH + 1, STEP)
roads = {}


def straight(name):
    return np.where(np.abs(grid) <= STRAIGHT, PLACES[name], np.nan)


for name in ("5", "6"):
    own, osm = sample(lead[name], grid), sample(OSM[name], grid)
    raw = np.where(grid < -260, own, np.where(grid > STRAIGHT, osm, np.nan))
    # 금천구청 쪽은 셔틀이 달리는 선로 그대로다.
    fixed = np.where(grid <= -400, own, straight(name))
    # 남쪽 터널의 OSM 선로는 꼭짓점 셋으로 꺾여 있다.
    roads[name] = fair(grid, raw, fixed, 3e4, np.where(grid > STRAIGHT, 0.2, 0.02))
for name in ("main-down", "main-up", "4", "3", "2", "1"):
    first, north, last, south = JOIN[name]
    raw = sample(OSM[name], grid)
    trust = np.ones(len(grid))
    if name in NORTH:
        raw = np.where(np.isfinite(raw), raw, sample(NORTH[name], grid))
        # 셔틀 선로를 OSM에서 옮긴 만큼 거기서 갈라지는 선로도 옮긴다.
        if north in LEADS:
            raw = np.where(grid < -230, raw + roads[north] - sample(LEADS[north], grid), raw)
        # OSM의 분기는 꺾인 직선이다. 날 가까이에서는 덜 따른다.
        trust = np.clip(np.minimum(grid - first, last - grid) / 100, 0.01, 1.0) ** 2
        # 승강장 바로 앞의 짧은 굽이도 편다.
        trust = np.where(np.abs(grid) < 262, 0.02, trust)
    fixed = straight(name)
    fixed = np.where(grid <= first, roads[north], fixed)
    if south:
        fixed = np.where(grid >= last, roads[south], fixed)
    # 본선의 OSM 꼭짓점은 수백 m에 하나씩이라 더 뻣뻣하게 편다.
    roads[name] = fair(grid, raw, fixed, 3e4, trust)

out = {k: dict(v) for k, v in base.items()}
for name, road in (("5", "gwangmyeong-down"), ("6", "gwangmyeong-up")):
    path = out["roads"][road]
    moved = []
    for p in path:
        t, _ = local(p)
        x, z = world(t, np.interp(t, grid, roads[name])) if t > -400 else p[:2]
        moved.append([round(x, 3), round(z, 3), p[2]])
    out["roads"][road] = moved
for name, u in roads.items():
    first, _, last, _ = JOIN.get(name, (-920, None, None, None))
    # 갈라지는 자리보다 40 m 더 적어 날 끝까지 읽을 수 있게 한다.
    keep = [(t, x) for t, x in zip(grid, u) if first - 40 <= t <= (last or SOUTH) + 40 and round(t / STEP) % 2 == 0]
    height = lambda t: round(float(np.interp(t, level[:, 0], level[:, 1])), 3)
    out["roads"]["gwangmyeong-" + name] = [[round(v, 3) for v in world(t, x)] + [height(t)] for t, x in keep]
TARGET.write_text(json.dumps(out, separators=(",", ":"), ensure_ascii=False) + "\n")

for name, u in roads.items():
    slope, bend = np.gradient(u, STEP), np.gradient(np.gradient(u, STEP), STEP)
    osm = sample(OSM[name], grid)
    for side, part in (("북", (grid < 0)), ("남", grid > 0)):
        part &= (grid > (JOIN.get(name, (-404,))[0])) & (grid < 440)
        print(f"  {name} {side}쪽 가장 작은 반지름 {1 / np.max(np.abs(bend[part])):.0f} m")
    span = (grid > (JOIN.get(name, (-404,))[0])) & (grid < 440)
    off = np.nanmax(np.abs(np.where(span, u - osm, np.nan)))
    print(f"{name:10} 가장 작은 반지름 {1 / np.max(np.abs(bend[span])):.0f} m, 가장 큰 각 {np.max(np.abs(slope[span])):.3f}, OSM과 {off:.2f} m")
if "-v" in sys.argv:
    for t in range(-820, 480, 20):
        i = int((t + 1000) / STEP)
        print(t, *(f"{n}:{roads[n][i]:.2f}" for n in PLACES))
