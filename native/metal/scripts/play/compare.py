#!/usr/bin/env python3
"""웹 코드를 실행하는 창(--live)과 JavaScript 없는 창(--native)에 같은 조작을 넣고 같은 순간의 화면을 비교한다.

    cargo build --release --features web-oracle --target-dir target
    python3 scripts/play/compare.py <결과 폴더> [장면 이름...]

두 쪽 모두 같은 간격으로 진행하므로 운행 상태는 같다. 60 Hz에서는 문과 부저의 끝이 프레임과 정확히
겹쳐 합의 끝자리에 따라 한 프레임 갈린다. 64 Hz는 간격이 이진수로 정확해 두 쪽의 합이 끝자리까지 같다. 장면마다 웹 | 네이티브 | 차이(4배) 그림과
8단계 넘게 다른 화소의 비율, 평균 차이를 남긴다.
"""
import pathlib, subprocess, sys
from PIL import Image, ImageChops

ROOT = pathlib.Path(__file__).resolve().parents[2]
APP = ROOT / "target/release/seoul-metal"
PREFS = '{"muted":true,"quality":"high","shake":false,"time":"%s","weather":"%s"}'
# 이름: (계통, 방향, 역번호, 모드, 시각, 날씨, 조작). 조작의 shot은 그 순간을 찍는다.
SCENES = {
    "oksu": ("K3", 1, "335", "drive", "12:00", "clear",
             "run 1|shot open|key Space|run 5|key KeyW|key KeyW|key KeyW|key KeyW|run 20|shot away|key Digit5|run 1|shot outside"
             "|key Digit3|run 1|shot inside|key KeyP|run 0.5|shot paused"),
    "jayang": ("K7", 1, "729", "ride", "18:30", "cloudy",
               "run 20|shot window|key Digit8|run 1|shot drone|key Digit6|run 10|shot front"),
    "yongsan": ("K1", 1, "135", "drive", "22:00", "rain",
                "run 1|shot night|key Digit5|run 1|shot outside|key Digit7|run 1|shot cab"),
    "gangnam": ("K2", 1, "222", "ride", "09:00", "clear", "run 16|shot hall|key Digit2|run 8|shot tunnel|key KeyH|run 1|shot plain"),
}

STATE = "(s=>[s.position,s.elapsed,s.velocity,s.notch].map(v=>v.toFixed(3)).join(' '))(game.current.sim)"

def states(text):
    """The numbers printed after each step."""
    lines = [l.split(" = ")[-1] for l in text.splitlines() if " = " in l]
    return [float(v) for l in lines for v in l.split()]

def scripts(name, scene, out):
    line, way, station, mode, _, _, steps = scene
    live = [f"js game.depart('{line}',{way},'{station}','{mode}')", "until game.current?.stage==='on'"]
    # The web notices one frame later that the trip has begun.
    native = [f"depart {line} {way} {station} {mode}", "run 0.01"]
    shots = []
    for step in steps.split("|"):
        if step.startswith("shot "):
            shots.append(step[5:])
            live.append(f"shot {out}/{name}-{shots[-1]}-web.png")
            native.append(f"shot {out}/{name}-{shots[-1]}-native.png")
        else:
            live += [step, "print " + STATE]
            native += [step, "print position elapsed speed notch"]
    return live, native, shots

def main():
    out = pathlib.Path(sys.argv[1]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    rows = []
    for name in sys.argv[2:] or SCENES:
        scene = SCENES[name]
        live, native, shots = scripts(name, scene, out)
        prefs = PREFS % scene[4:6]
        found = []
        for kind, lines in (("live", live), ("native", native)):
            script = out / f"{name}-{kind}.txt"
            script.write_text("\n".join(lines) + "\n")
            run = subprocess.run([APP, f"--{kind}", "--mute", "--size", "1440x810", "--hz", "64", "--wall", "1797562800000", "--prefs", prefs,
                                  "--play", script], capture_output=True, text=True, cwd=ROOT)
            (out / f"{name}-{kind}.log").write_text(run.stdout + run.stderr)
            if run.returncode:
                print(f"{name} {kind}: 실패\n{run.stderr[-1500:]}")
            found.append(states(run.stdout))
        apart = [i for i, (a, b) in enumerate(zip(*found)) if abs(a - b) > 1e-3]
        same = len(found[0]) == len(found[1]) and not apart
        rows.append(f"{name}: 운행 상태 " + ("같음" if same else f"다름, 단계 {apart[0] // 4 + 1 if apart else '수'}부터"))
        for shot in shots:
            files = [out / f"{name}-{shot}-{kind}.png" for kind in ("web", "native")]
            if not all(f.exists() for f in files):
                rows.append(f"{name}-{shot}: 그림 없음")
                continue
            a, b = (Image.open(f).convert("RGB") for f in files)
            diff = ImageChops.difference(a, b)
            worst = ImageChops.lighter(ImageChops.lighter(*diff.split()[:2]), diff.split()[2])
            n = worst.histogram()
            total = sum(n)
            rows.append(f"{name}-{shot}: 8단계 넘게 다른 화소 {sum(n[9:]) / total:.3%}, 평균 차이 {sum(i * c for i, c in enumerate(n)) / total:.3f}")
            sheet = Image.new("RGB", (a.width * 3, a.height))
            for i, picture in enumerate((a, b, diff.point(lambda v: min(255, v * 4)))):
                sheet.paste(picture, (a.width * i, 0))
            sheet.save(out / f"{name}-{shot}.jpg", quality=88)
            for f in files:
                f.unlink()
    (out / "summary.txt").write_text("\n".join(rows) + "\n")
    print(*rows, sep="\n")

main()
