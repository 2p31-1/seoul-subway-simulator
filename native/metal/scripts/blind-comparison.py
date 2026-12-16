"""Make a blind PNG review sheet from local images (requires Pillow >= 10.1)."""

import argparse
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont, ImageOps


VIEWS = ("Day", "Night", "Reverse")
WIDTH, HEIGHT = 1120, 630
GAP, HEADER = 16, 48


def load(path):
    with Image.open(path) as source:
        frame = ImageOps.exif_transpose(source)
        frame.thumbnail((WIDTH, HEIGHT), Image.Resampling.LANCZOS)
        return frame.convert("RGB")


def make_sheet(reference, candidates):
    sheet = Image.new("RGB", (3 * (WIDTH + GAP) + GAP,
                              3 * (HEIGHT + HEADER + GAP) + GAP), "#191919")
    draw = ImageDraw.Draw(sheet)
    font = ImageFont.load_default(size=26)
    photo = load(reference)
    for row, view in enumerate(VIEWS):
        y = GAP + row * (HEIGHT + HEADER + GAP)
        cells = [("Reference", photo)]
        for label, *paths in candidates:
            cells.append((f"{view} / {label}", load(paths[row])))
        for column, (title, frame) in enumerate(cells):
            x = GAP + column * (WIDTH + GAP)
            draw.text((x, y + HEADER // 2), title, font=font, fill="white", anchor="lm")
            sheet.paste(frame, (x + (WIDTH - frame.width) // 2,
                                y + HEADER + (HEIGHT - frame.height) // 2))
    return sheet


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", required=True, type=Path)
    parser.add_argument("--candidate", action="append", required=True, nargs=4,
                        metavar=("LABEL", "DAY", "NIGHT", "REVERSE"),
                        help="Supply twice, left to right, with distinct anonymous codes.")
    parser.add_argument("-o", "--output", required=True, type=Path)
    args = parser.parse_args()
    if len(args.candidate) != 2:
        parser.error("provide exactly two --candidate groups")
    labels = [group[0] for group in args.candidate]
    if any(not (label.isascii() and label.isalnum() and len(label) <= 16)
           for label in labels) or labels[0].lower() == labels[1].lower():
        parser.error("use distinct anonymous labels of 1–16 ASCII letters or digits")
    if args.output.suffix.lower() != ".png":
        parser.error("output must be a .png file")
    inputs = [args.reference] + [Path(p) for _, *paths in args.candidate for p in paths]
    try:
        if args.output.exists() and any(args.output.samefile(p) for p in inputs):
            parser.error("output must not overwrite an input")
        sheet = make_sheet(args.reference, args.candidate)
        args.output.parent.mkdir(parents=True, exist_ok=True)
        sheet.save(args.output)
    except OSError as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
