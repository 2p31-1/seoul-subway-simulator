"""Rank the poses of a run by what is left after the JPEG noise is blurred away.

    python3 scripts/parity/residual.py outputs/parity/<run> [--count 40] [--crops out.jpg]

The web pictures are JPEG, which keeps SSIM below 0.99 even when both are the
same. After a blur such a pose has no pixel that differs by more than five
levels, while a missing person or a wrong lamp remains. Needs Pillow.

    python3 scripts/parity/residual.py outputs/parity/<run> --web-before outputs/parity/<older run>

compares the web pictures of two runs instead. A mistake which the web and the
app share shows only there.
"""
import argparse
import multiprocessing
import pathlib
from PIL import Image, ImageChops, ImageFilter


def residual(pair):
    first, second = (Image.open(file).convert("RGB") for file in pair)
    if first.size != second.size:
        first = first.resize(second.size)
    blurred = [i.filter(ImageFilter.BoxBlur(2)) for i in (first, second)]
    difference = ImageChops.difference(*blurred).convert("L")
    count = sum(difference.histogram()[6:])
    width, height = difference.size
    small = difference.resize((width // 16, height // 16), Image.BOX)
    blocks = small.tobytes()
    worst = max(range(len(blocks)), key=blocks.__getitem__)
    place = (worst % small.width * 16 + 8, worst // small.width * 16 + 8)
    return count, blocks[worst], pair[0].parent.name, place


def crops(pairs, rows, file):
    """Both pictures (web and Metal, or before and after) and six times the difference around the worst place."""
    sheet = Image.new("RGB", (1440, 360 * len(rows)))
    for k, (_, _, name, (x, y)) in enumerate(rows):
        both = [Image.open(f).convert("RGB") for f in pairs[name]]
        both[0] = both[0].resize(both[1].size)
        x, y = min(max(0, x - 160), both[1].width - 320), min(max(0, y - 120), both[1].height - 240)
        soft = [i.filter(ImageFilter.BoxBlur(1)) for i in both]
        difference = ImageChops.difference(*soft).point(lambda v: min(255, v * 6))
        for column, image in enumerate((*both, difference)):
            sheet.paste(image.crop((x, y, x + 320, y + 240)).resize((480, 360)), (480 * column, 360 * k))
    sheet.save(file, quality=90)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("run", type=pathlib.Path)
    parser.add_argument("--count", type=int, default=40)
    parser.add_argument("--crops", type=pathlib.Path)
    parser.add_argument("--web-before", type=pathlib.Path)
    options = parser.parse_args()
    old = options.web_before
    pairs = {f.name: (old / f.name / "web.jpg", f / "web.jpg") if old else (f / "web.jpg", f / "metal.jpg")
             for f in options.run.iterdir() if f.is_dir()}
    pairs = {name: pair for name, pair in pairs.items() if all(f.exists() for f in pair)}
    with multiprocessing.Pool(4) as pool:
        rows = sorted(pool.map(residual, pairs.values()), reverse=True)
    shown = [r for r in rows if r[0]][: options.count]
    print(f"포즈 {len(rows)}개 가운데 차이가 남은 것 {sum(1 for r in rows if r[0])}개")
    print("화소 수  블록 최대  포즈  자리")
    for count, level, name, place in shown:
        print(f"{count:7}  {level:3}  {name}  {place[0]},{place[1]}")
    if options.crops and shown:
        crops(pairs, shown[:12], options.crops)


if __name__ == "__main__":
    main()
