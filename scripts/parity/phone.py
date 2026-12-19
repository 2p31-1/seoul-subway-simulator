#!/usr/bin/env python3
"""휴대폰 크기의 웹 화면과 iOS 시뮬레이터 화면을 비교한다.

    python3 scripts/parity/phone.py <웹 폴더> <앱 폴더> <결과 폴더>

두 폴더에 같은 이름의 PNG가 있어야 한다. 웹 | 앱 | 차이(4배) 그림과 구역별 평균 차이를 남긴다.
"""
import io, pathlib, sys
from PIL import Image, ImageChops, ImageCms, ImageOps

web, app, out = map(pathlib.Path, sys.argv[1:])
out.mkdir(parents=True, exist_ok=True)

def load(path):
    picture = Image.open(path)
    profile = picture.info.get("icc_profile")
    # 옆으로 눕힌 기기의 그림은 세로로 저장되고 방향이 따로 적힌다.
    picture = ImageOps.exif_transpose(picture)
    rgb = picture.convert("RGB")
    if profile:
        # 시뮬레이터의 화면은 Display P3일 수 있다.
        rgb = ImageCms.profileToProfile(rgb, ImageCms.ImageCmsProfile(io.BytesIO(profile)), ImageCms.createProfile("sRGB"))
    return rgb

for path in sorted(web.glob("*.png")):
    if not (app / path.name).exists():
        continue
    a, b = load(path), load(app / path.name)
    if a.size != b.size:
        print(f"{path.stem}: 크기가 다르다 {a.size} {b.size}")
        continue
    diff = ImageChops.difference(a, b)
    worst = ImageChops.lighter(ImageChops.lighter(*diff.split()[:2]), diff.split()[2])
    def spread(box):
        n = worst.crop(box).histogram()
        return f"{sum(i * c for i, c in enumerate(n)) / sum(n):.2f}/{sum(n[9:]) / sum(n):.1%}"
    w, h = a.size
    parts = [spread((0, h * k // 8, w, h * (k + 1) // 8)) for k in range(8)]
    print(f"{path.stem}: 평균 차이/8단계 넘게 다른 화소 {spread((0, 0, w, h))}, 위에서 아래로 {' '.join(parts)}")
    sheet = Image.new("RGB", (w * 3, h))
    for i, picture in enumerate((a, b, diff.point(lambda v: min(255, v * 4)))):
        sheet.paste(picture, (w * i, 0))
    sheet.resize((w * 3 // 2, h // 2), Image.LANCZOS).save(out / f"{path.stem}.jpg", quality=90)
