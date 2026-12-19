"""`perf-native frame --passes`의 출력에서 프레임마다 더한 CPU 벽시계와 GPU 시간을 낸다.

python3 scripts/perf/wall.py 출력...
"""
import json
import pathlib
import sys


def quantiles(values):
    v = sorted(values)
    at = lambda q: v[min(len(v) - 1, round((len(v) - 1) * q))]
    return f"{at(.5):6.2f} /{at(.95):6.2f} /{v[-1]:6.2f}"


for path in map(pathlib.Path, sys.argv[1:]):
    lines = [json.loads(line) for line in path.read_text().splitlines() if line.startswith("{")]
    for name in ("정지", "주행"):
        frames = [f for f in lines if f.get("frame") == name]
        if not frames:
            continue
        # 'cpu'는 장면 갱신과 기록의 벽시계를 더한 값이다.
        print(f"{path.stem:12} {name} {len(frames)}프레임  중앙값 / 95% / 최대 ms")
        print("   CPU 벽시계    ", quantiles([f["cpu"] for f in frames]), "  8 ms 초과", sum(f["cpu"] > 8 for f in frames))
        print("   GPU           ", quantiles([f["gpu"]["전체"] for f in frames if "전체" in f["gpu"]]))
        for l in lines:
            if l.get("series", "").startswith(name) and not l["series"].endswith(" 합"):
                print(f"   {l['series'][3:]:12} 벽시계 " + " / ".join(f"{l['wall'][k]:.2f}" for k in ("p50", "p95", "max"))
                      + "  스레드 CPU " + " / ".join(f"{l['cpu'][k]:.2f}" for k in ("p50", "p95", "max")))
            if l.get("state") == name:
                print("   부하", l["load"], "늦은 화면", l.get("late_screens", "재지 않음"), "새 파이프라인", l["new_pipelines"])
