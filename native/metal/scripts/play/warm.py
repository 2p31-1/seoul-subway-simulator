"""native/warm.txt에서 웹 장면 묶음 경로용 수집 재생 warm.txt를 만든다.

python3 scripts/play/warm.py   (native/metal에서)
"""
import json
import pathlib
import re

here = pathlib.Path(__file__).parent
routes = json.loads((here / "../../../../native/assets/data/seoul.json").read_text())
out = [
    "# 웹 장면 묶음을 그리는 경로의 셰이더 목록을 모은다. warm.py가 native/warm.txt에서 만든다.",
    "# seoul-metal --live --mute --hz 12 --size 640x360 --collect src/render/web/warm-web.json --play scripts/play/warm.txt",
    "js globalThis.s=()=>game.current.sim",
    "js globalThis.go=(line,dir,code)=>{document.querySelector('#pause-layer [data-act=exit]')?.click();"
    "globalThis.last=game.current;game.depart(line,dir,code,'ride')}",
]
first = True
for line in (here / "native/warm.txt").read_text().splitlines():
    word, _, rest = line.strip().partition(" ")
    if word == "#":
        continue
    if word == "prefs":
        if not first:
            out.append("key KeyP")
        first = False
        out.append(f"js Object.assign(game.prefs,{rest})")
    elif word == "depart":
        route, direction, name, _ = rest.split(" ")
        code = next(stop[0] for stop in routes[route]["stops"] if stop[1] == name)
        out.append(f"js go('{route}',{direction},'{code}')")
        out.append(f"until game.current&&game.current!==last&&game.current.stage==='on'&&s().course.line.code==='{route}'")
    elif line.strip() == "until phase = Driving":
        out.append("until s().phase==='driving'")
    elif line.strip() == "until phase = Open":
        out.append("until s().phase==='open'||s().phase==='end'")
    else:
        out.append(line.strip())
out.append("assert !game.errors.length")
(here / "warm.txt").write_text(re.sub(r"\n{3,}", "\n\n", "\n".join(out)) + "\n")
