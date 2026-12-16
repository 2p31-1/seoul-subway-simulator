r"""Compare a local station photo with a Metal capture (requires Pillow).

Example from the repository root:
  images=docs/images/seoul/metal
  python3 native/metal/scripts/compare-stations.py 한양대역 \
    "$images/lerk-hanyang-2018.jpg" "$images/hanyang-platform.jpg" \
    --photographer LERK --date 2018-09-16 --license "CC BY-SA 4.0 (축소·재인코딩)" \
    --source-url https://commons.wikimedia.org/wiki/File:Seoul-metro-209-Hanyang-university-station-platform-20180916-095226.jpg \
    -o /tmp/hanyang.png
"""
import argparse
from pathlib import Path
from urllib.parse import urlsplit

from PIL import Image, ImageDraw, ImageFont, ImageOps


PANEL = (960, 540)
GAP = 24
WIDTH = 2 * PANEL[0] + 3 * GAP


def wrap(text, font, width):
    """Wrap by rendered width, including unbroken URLs and Korean text."""
    line = ""
    for char in text:
        if char == "\n" or font.getlength(line + char) > width:
            yield line
            line = ""
        if char != "\n":
            line += char
    yield line


def compare(args):
    font = ImageFont.truetype(str(args.font), 24)
    heading = font.font_variant(size=32)
    credit = f"촬영: {args.photographer}     촬영일: {args.date}"
    if args.license:
        credit += f"     라이선스: {args.license}"
    footer = []
    for text in (credit, f"출처: {args.source_url}", f"근사 재현: {args.note}"):
        footer.extend(wrap(text, font, WIDTH - 2 * GAP))

    top = 80
    y = top + PANEL[1] + GAP
    sheet = Image.new("RGB", (WIDTH, y + 36 * len(footer) + GAP), "#161923")
    draw = ImageDraw.Draw(sheet)
    panels = ((args.photo, "실제 사진"), (args.capture, "Metal 렌더링"))
    for index, (path, label) in enumerate(panels):
        x = GAP + index * (PANEL[0] + GAP)
        title = f"{args.station}  ·  {label}"
        if heading.getlength(title) > PANEL[0]:
            raise ValueError("Station name too long for panel heading")
        draw.text((x, top // 2), title, "white", font=heading, anchor="lm")
        with Image.open(path) as image:
            oriented = ImageOps.exif_transpose(image).convert("RGB")
            tile = ImageOps.contain(oriented, PANEL, Image.Resampling.LANCZOS)
        sheet.paste(tile, (x + (PANEL[0] - tile.width) // 2,
                           top + (PANEL[1] - tile.height) // 2))
    for line in footer:
        draw.text((GAP, y), line, "#dae4f2", font=font, anchor="lt")
        y += 36
    sheet.save(args.output, quality=95)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("station", help="Station name for both headings")
    parser.add_argument("photo", type=Path, help="Local reference photo")
    parser.add_argument("capture", type=Path, help="Local Metal capture")
    parser.add_argument("--photographer", required=True)
    parser.add_argument("--date", required=True, help="Photo date")
    parser.add_argument("--source-url", required=True, help="Attribution only; never fetched")
    parser.add_argument("--license", help="Photo license and modification credit")
    parser.add_argument("--note", default="카메라 위치와 화각, 마감재, 조명 및 시설물 치수는 추정값입니다.")
    parser.add_argument("--font", type=Path, default=Path("/System/Library/Fonts/AppleSDGothicNeo.ttc"),
                        help="Local Korean font file (default: Apple SD Gothic Neo)")
    parser.add_argument("-o", "--output", type=Path, required=True, help="Output PNG or JPEG")
    args = parser.parse_args()
    try:
        url = urlsplit(args.source_url)
        if url.scheme not in ("http", "https") or not url.hostname:
            parser.error("Expected an HTTP(S) source URL")
        if args.output.suffix.lower() not in (".png", ".jpg", ".jpeg"):
            parser.error("Output must be a PNG or JPEG")
        for path in (args.photo, args.capture):
            if not path.is_file():
                parser.error(f"Expected a local image file: {path}")
            if args.output.exists() and args.output.samefile(path):
                parser.error("Output must not overwrite an input image")
        compare(args)
    except (OSError, ValueError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
