"""Make labelled contact sheets from metal_station_audit output (Pillow)."""
import json
from html import escape
from itertools import groupby
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont, ImageStat


root = Path(__file__).resolve().parents[1] / "target/check/stations"
font = ImageFont.truetype("/System/Library/Fonts/AppleSDGothicNeo.ttc", 13)
out = root / "sheets"
out.mkdir(exist_ok=True)
rows = json.loads((root / "index.json").read_text())
seen = set()
gallery = [
    '<!doctype html><html lang="ko"><meta charset="utf-8"><title>전 역 Metal 검토</title>',
    '<style>body{background:#161923;color:white;font:14px system-ui;margin:1rem}'
    'input{padding:.7rem;width:18rem}main{display:grid;gap:8px;'
    'grid-template-columns:repeat(auto-fill,minmax(240px,1fr))}'
    'a{color:inherit;text-decoration:none}img{width:100%;display:block}</style>',
    '<h1>전 역 Metal 주간 캡처</h1><input placeholder="역명, 역번호, 계통 검색">',
    '<p></p><main>',
]
for (route, direction), group in groupby(rows, lambda r: (r["route"], r["dir"])):
    entries = list(group)
    stem = f"{route}-{direction}"
    for index, row in enumerate(entries):
        name = row["file"]
        if name in seen or name != f"{stem}-{index:03}.png" or row["index"] != index:
            raise ValueError(f"Unexpected frame: {name}")
        seen.add(name)
        page, slot = divmod(index, 24)
        if slot == 0:
            sheet = Image.new("RGB", (4 * 242, 6 * 158), "#161923")
            draw = ImageDraw.Draw(sheet)
        x, y = slot % 4 * 242, slot // 4 * 158
        with Image.open(root / name) as frame:
            if frame.size != (512, 288):
                raise ValueError(name)
            tile = frame.convert("RGB").resize((240, 135), Image.Resampling.LANCZOS)
        sheet.paste(tile, (x, y))
        stats = ImageStat.Stat(tile.convert("L"))
        row["mean"] = round(stats.mean[0], 1)
        row["contrast"] = round(stats.stddev[0], 1)
        label = f'{stem} #{row["index"]:02} {row["code"]} {row["name"]}'
        draw.text((x + 3, y + 136), label, font=font,
                  fill="white" if row["serve"] else "#ffce77")
        gallery.append(
            f'<a href="../{name}"><img loading="lazy" src="../{name}" alt="">'
            f'{escape(label)} · {escape(row["view"])}</a>'
        )
        if slot == 23 or index + 1 == len(entries):
            sheet.save(out / f"{stem}-{page}.jpg", quality=90)
gallery.append("""</main><script>
const search = document.querySelector('input'), cards = document.querySelectorAll('a');
function filter() {
  let count = 0;
  for (const card of cards) {
    card.hidden = !card.textContent.includes(search.value.trim());
    if (!card.hidden) count++;
  }
  document.querySelector('p').textContent = `${count} / ${cards.length}건`;
}
search.oninput = filter;
filter();
</script></html>""")
(out / "index.html").write_text("\n".join(gallery), encoding="utf-8")
(out / "index.json").write_text(json.dumps(rows, ensure_ascii=False), encoding="utf-8")
print(f"{len(seen)} frames: {out / 'index.html'}")
