"""Rank the poses of a run by what is left after the JPEG noise is blurred away.

    python3 scripts/parity/residual.py outputs/parity/<run> [--count 40] [--crops out.jpg]

The web pictures are JPEG, which keeps SSIM below 0.99 even when both are the
same. After a blur such a pose has no pixel that differs by more than five
levels, while a missing person or a wrong lamp remains. Needs Pillow.
"""
import argparse
import pathlib
from PIL import Image, ImageChops, ImageFilter


def residual(folder):
    web, metal = (Image.open(folder / name).convert("RGB") for name in ("web.jpg", "metal.jpg"))
    blurred = [i.filter(ImageFilter.BoxBlur(2)) for i in (web, metal)]
    difference = ImageChops.difference(*blurred).convert("L")
    count = sum(difference.histogram()[6:])
    width, height = difference.size
    small = difference.resize((width // 16, height // 16), Image.BOX)
    blocks = small.tobytes()
    worst = max(range(len(blocks)), key=blocks.__getitem__)
    place = (worst % small.width * 16 + 8, worst // small.width * 16 + 8)
    return count, blocks[worst], folder.name, place


def crops(run, rows, file):
    """Web, Metal and six times the difference around the worst place."""
    sheet = Image.new("RGB", (1440, 360 * len(rows)))
    for k, (_, _, name, (x, y)) in enumerate(rows):
        web, metal = (Image.open(run / name / f).convert("RGB") for f in ("web.jpg", "metal.jpg"))
        x, y = min(max(0, x - 160), web.width - 320), min(max(0, y - 120), web.height - 240)
        soft = [i.filter(ImageFilter.BoxBlur(1)) for i in (web, metal)]
        difference = ImageChops.difference(*soft).point(lambda v: min(255, v * 6))
        for column, image in enumerate((web, metal, difference)):
            sheet.paste(image.crop((x, y, x + 320, y + 240)).resize((480, 360)), (480 * column, 360 * k))
    sheet.save(file, quality=90)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("run", type=pathlib.Path)
    parser.add_argument("--count", type=int, default=40)
    parser.add_argument("--crops", type=pathlib.Path)
    options = parser.parse_args()
    folders = [f for f in options.run.iterdir() if (f / "web.jpg").exists() and (f / "metal.jpg").exists()]
    rows = sorted(map(residual, folders), reverse=True)
    shown = [r for r in rows if r[0]][: options.count]
    print(f"포즈 {len(rows)}개 가운데 차이가 남은 것 {sum(1 for r in rows if r[0])}개")
    print("화소 수  블록 최대  포즈  자리")
    for count, level, name, place in shown:
        print(f"{count:7}  {level:3}  {name}  {place[0]},{place[1]}")
    if options.crops and shown:
        crops(options.run, shown[:12], options.crops)


if __name__ == "__main__":
    main()
