"""malloc_history -allBySize의 기록 하나를 앱 함수별로 더한다. 부른 함수마다 그 아래에서 잡은 것을 모두 더하므로
(한 할당이 여러 줄에 든다) 어느 일이 얼마를 쥐는지 위에서부터 읽을 수 있다.
python3 scripts/mem/owners.py 기록.txt [줄 수] [이 말이 든 함수 아래만]
Metal이 만든 것과 파일을 비춘 캐시는 뺀다. 첫 실행은 기록 옆에 .owners를 남기고 다음부터 그것을 읽는다."""
import os, pickle, re, sys
from collections import defaultdict

line = re.compile(r"^(\d+) calls? for (\d+) bytes: (.*)$")
word = re.compile(r"(\d+)_?")

def plain(frame):
    """v0 이름의 길이를 읽어 조각을 뽑는다. 앱의 크레이트가 아니면 비운다."""
    if "_R" not in frame or not re.search(r"seoul_(port|canvas|ui|play|render|metal|math)", frame): return None
    s = frame[frame.index("_R"):].split(" ")[0]
    out, i = [], 2
    while i < len(s):
        m = word.match(s, i)
        if m and int(m[1]) and m.end() + int(m[1]) <= len(s):
            w = s[m.end():m.end() + int(m[1])]
            if re.fullmatch(r"[A-Za-z_][A-Za-z_0-9]*", w):
                out.append(w); i = m.end() + int(m[1]); continue
        i += 1
    skip = {"core", "alloc", "std", "ops", "function", "FnOnce", "call_once", "iter", "traits", "iterator", "Iterator", "adapters", "vec", "Vec", "sync"}
    return ".".join(w for w in out if w not in skip)

def read(path):
    kept = path + ".owners"
    if os.path.exists(kept) and os.path.getmtime(kept) > os.path.getmtime(path):
        return pickle.load(open(kept, "rb"))
    cache, sums = {}, defaultdict(lambda: [0, 0])
    for text in open(path, errors="replace"):
        m = line.match(text)
        if not m or "fscache" in text or "IOGPU" in text: continue
        own = []
        for f in m[3].split(" | "):
            if f not in cache: cache[f] = plain(f)
            if cache[f]: own.append(cache[f])
        row = sums[tuple(own)]
        row[0] += int(m[1]); row[1] += int(m[2])
    sums = dict(sums)
    pickle.dump(sums, open(kept, "wb"))
    return sums

if __name__ == "__main__":
    count = int(sys.argv[2]) if len(sys.argv) > 2 else 40
    want = sys.argv[3] if len(sys.argv) > 3 else ""
    under, total = defaultdict(lambda: [0, 0]), 0
    for frames, (n, b) in read(sys.argv[1]).items():
        at = next((i for i, f in enumerate(frames) if want in f), None) if want else 0
        if at is None: continue
        total += b
        for f in set(frames[at:]) or {"(앱 함수 없음)"}:
            under[f][0] += n; under[f][1] += b
    print(f"모두 {total/2**20:.1f} MB")
    for k, (n, b) in sorted(under.items(), key=lambda r: -r[1][1])[:count]:
        print(f"{b/2**20:8.1f} MB {n:8}  {k[:200]}")
