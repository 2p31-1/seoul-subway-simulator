"""malloc_history -allBySize 두 개를 견주어 늘어난 할당을 앱 함수별로 보여 준다.
python3 scripts/mem/stacks.py 전.txt 후.txt [깊이]"""
import re, sys
from collections import defaultdict

line = re.compile(r"^(\d+) calls? for (\d+) bytes: (.*)$")
short = re.compile(r"_R\w+")

def read(path, depth):
    out = defaultdict(lambda: [0, 0])
    for text in open(path, errors="replace"):
        m = line.match(text)
        if not m:
            continue
        frames = [f.split(") ", 1)[-1].strip() for f in m[3].split(" | ")]
        # 표준 라이브러리와 할당 함수는 빼고 부른 쪽만 남긴다.
        own = [f for f in frames if "seoul_metal" in f or "wgpu" in f or "JSC" in f or "Metal" in f]
        key = " < ".join(reversed((own or frames)[-depth:]))
        out[key][0] += int(m[1])
        out[key][1] += int(m[2])
    return out

depth = int(sys.argv[3]) if len(sys.argv) > 3 else 3
a, b = read(sys.argv[1], depth), read(sys.argv[2], depth)
rows = sorted(set(a) | set(b), key=lambda k: a[k][1] - b[k][1])
print("   전 MB    후 MB    차이  개수 전→후  경로")
for k in rows[:25]:
    name = k
    for s in set(short.findall(k)):
        plain = ".".join(p for p in re.findall(r"\d+([a-z_][a-z_0-9]*)", s))
        name = name.replace(s, plain or s)
    print(f"{a[k][1]/2**20:8.1f} {b[k][1]/2**20:8.1f} {(b[k][1]-a[k][1])/2**20:+8.1f}  {a[k][0]}→{b[k][0]}  {name}")
