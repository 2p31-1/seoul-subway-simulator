"""Build a local visual review page. Requires Pillow, a release build and npm run dev.

  python3 native/metal/scripts/check-photo-web-metal.py
  python3 native/metal/scripts/check-photo-web-metal.py --photo seongsu-west ~/IMG_6826.JPG

PORT and CHROME pass through to scripts/seoul/readme-web.mjs. Open index.html
locally: optional photos are linked, never copied, uploaded or downloaded.
"""
import argparse
import os
import subprocess
import tempfile
from html import escape
from pathlib import Path

from PIL import Image


METAL = Path(__file__).resolve().parents[1]
ROOT = METAL.parents[1]
BIN = METAL / "target/release/seoul-metal"
WEB = ROOT / "scripts/seoul/readme-web.mjs"

# Positive offsets are from the current stop, not the next one. Keep the
# original README viewport; front has a vertical FOV of 67 in scene/world.ts.
FRONT = {
    "cheongdam": ("K7", "자양", 1, 440, (1280, 760)),
    "dangsan": ("K2", "당산", 1, 625, (1920, 1080)),
    "noryangjin": ("K1", "용산", 1, 2440, (1360, 800)),
}

# Estimated world-space poses, not surveyed camera positions or web presets.
# Station, eye, target, vertical FOV, reference and feature to inspect.
FIXED = {
    "konkuk-platform": (
        "212", "8014,27.45,2825", "8063,27,2842", 49,
        "https://commons.wikimedia.org/wiki/File:212_KonUniv_Platform_Clockwise.JPG",
        "건대입구 · 승강장 지붕과 노출 철골"),
    "konkuk-street": (
        "212", "7989,15,2820", "8025,17,2824", 49,
        "https://data.si.re.kr/photo/06f00510dc30000",
        "서울연구원 · 아차산로 교통섬과 줄무늬 교각"),
    "seongsu-west": (
        "211", "6448,106,2140", "6515,26,2234", 49,
        "https://m.blog.naver.com/overroad89/90188195104",
        "overroad89 · IMG_6826 · 성수 서쪽 상부 본선과 하부 지선"),
}


def check(path, fmt, size):
    with Image.open(path) as image:
        if image.format != fmt or image.size != size:
            raise ValueError(f"{path}: expected {fmt} {size}, got {image.format} {image.size}")
        low, high = image.convert("L").getextrema()
        if low == high:
            raise ValueError(f"Blank capture: {path}")


def capture(out, name, *options):
    path = out / f"{name}.png"
    subprocess.run([BIN, *options, "--time", "12:00", "--hide-hud", "--mute",
                    "--capture", path], cwd=METAL, check=True)
    check(path, "PNG", (1440, 810))
    return path.name


def panel(label, url):
    return (f'<figure><figcaption>{label}</figcaption>'
            f'<a href="{url}"><img src="{url}" alt="{label}"></a></figure>')


def review(out, photos):
    subprocess.run(["node", WEB, *FRONT], cwd=ROOT, check=True,
                   env={**os.environ, "CAPTURE_DIR": str(out)})
    rows = []
    for name, (route, station, direction, offset, size) in FRONT.items():
        web = out / f"{name}.jpg"
        check(web, "JPEG", size)
        metal = capture(out, name, "--route", route, "--station", station,
                        "--direction", str(direction), "--offset", str(offset),
                        "--view", "front", "--fov", "67")
        rows.append(f"<h2>{name} · {route} {station} +{offset} m · 방향 {direction}</h2>"
                    f'<section>{panel("웹", web.name)}{panel("Metal", metal)}</section>')

    for name, (station, eye, target, fov, source, note) in FIXED.items():
        metal = capture(out, name, "--route", "K2", "--station", station,
                        "--direction", "1", "--eye", eye, "--look-at", target,
                        "--fov", str(fov))
        photo = (panel("실사", escape(photos[name].as_uri())) if name in photos
                 else f"<p>로컬 사진 미지정 · --photo {name} 파일</p>")
        rows.append(f'<h2>{name} · K2 {station} · <a href="{source}">{note}</a></h2>'
                    f"<code>{eye} → {target} · {fov}°</code>"
                    f'<section>{photo}{panel("Metal", metal)}</section>')

    index = out / "index.html"
    index.write_text("""<!doctype html><html lang="ko"><meta charset="utf-8">
<title>주간 렌더 대조</title>
<style>
body{background:#161923;color:white;font:16px system-ui;margin:2em}
a{color:#9cf}section{display:grid;grid-template-columns:1fr 1fr;gap:1em}
figure{margin:0}img{width:100%;aspect-ratio:16/9;object-fit:contain;background:black}
</style>
<h1>주간 렌더 대조</h1>
웹·Metal 전방 67° (화면비 차이 유지) / 실사·Metal 고정 시점은 근사값.
당산은 웹 순환선의 출발역, Metal의 중간역이라 같은 +625 m 입력에도
웹 카메라가 약 99 m 앞섭니다. 위치를 보정하지 않았습니다.
이미지를 클릭해 원본 크기로 확인하세요. 구조와 가림 여부는 육안 검토 대상입니다.
""" + "\n".join(rows) + "</html>", encoding="utf-8")
    print(index)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--photo", nargs=2, action="append", default=[], metavar=("VIEW", "FILE"),
                        help="Local photo for " + ", ".join(FIXED))
    parser.add_argument("--output", type=Path, help="New output directory (default: under Metal target)")
    args = parser.parse_args()
    photos = {}
    try:
        for name, file in args.photo:
            if name not in FIXED or name in photos:
                parser.error(f"Unknown or repeated fixed view: {name}")
            path = Path(file).expanduser().resolve()
            if not path.is_file():
                parser.error(f"Expected a local photo: {file}")
            with Image.open(path) as photo:
                photo.verify()
            photos[name] = path
        if not BIN.is_file():
            parser.error("Build first: cd native/metal && cargo build --release --locked")
        if args.output:
            out = args.output.resolve()
            out.mkdir(parents=True)
        else:
            out = Path(tempfile.mkdtemp(prefix="comparison-", dir=METAL / "target"))
        print(f"Captures: {out}", flush=True)
        review(out, photos)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
