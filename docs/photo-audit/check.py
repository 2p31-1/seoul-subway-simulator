"""Compare station rows, not photo coverage, with the simulator's stop list."""
import json
import re
from collections import Counter
from pathlib import Path

here = Path(__file__).resolve().parent
routes = json.loads((here / "../../native/assets/data/seoul.json").read_text(encoding="utf-8"))
# Same family prefix as network.ts. K9X uses a subset of K9, not a new line.
expected = {(route[:2], code): name for route, data in routes.items()
            for code, name, *_ in data["stops"]}
rows = Counter()
linked = set()
# Supplements may repeat station tables; only the eight primary audits count.
for filename in ("airport.md", "k1.md", "k2.md", "k34.md", "k58.md",
                 "light-rail.md", "northeast.md", "south.md"):
    path = here / filename
    route = None
    count = photos = 0
    for i, text in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if text.startswith("##"):
            heading = re.search(r"\b(K[1-9a-p])[A-Z]?\b", text)
            route = heading[1] if heading else None
        if not route or not text.startswith("|"):
            continue
        cells = [s.strip() for s in text.split("|")[1:-1]]
        code, _, name = cells[0].partition(" ")
        if code in {"번호", "역번", "역", "코드·역", "---"}:
            continue
        # Some tables combine number and name. K9 has an extra express column.
        photo = cells[1 if name else 3 if route == "K9" else 2]
        name = (name or cells[1]).split(" (`")[0]
        key = route, code
        if expected.get(key) != name:
            raise SystemExit(f"{path.name}:{i}: {key} {name} != {expected.get(key)}")
        rows[key] += 1
        count += 1
        if "](https://" in photo:
            linked.add(key)
            photos += 1
    print(path.name, count, photos, count - photos)

duplicates = Counter({("K2", "211"): 1, ("K2", "234"): 1})
duplicates.update(("Kp", code) for code, *_ in routes["Kp"]["stops"])
wanted = Counter(expected.keys()) + duplicates
if rows != wanted:
    raise SystemExit(f"missing: {wanted - rows}; extra: {rows - wanted}")
print(f"{len(rows)} line/station keys: {len(linked)} with photo links, "
      f"{len(rows) - len(linked)} without")
