"""철길 밑을 지나는 지하차도를 뽑는다.

python3 scripts/seoul/road-underpasses.py <under.json>

지도 자료(seoul-streets.bin)는 tunnel 꼬리표가 붙은 길을 빼고 만들어, 도로가 철길 앞에서 끊기고 차가 그
앞에서 사라졌다. under.json은 지상 철길과 엇갈리는 터널 도로의 [[id, tags, [[x, z], ...]], ...]이고 좌표는
roads.py와 같다. 두 끝이 모두 지도의 도로 끝과 만나는 것만 넣는다. 폭과 차로는 이어지는 도로의 것이다.
"""
from collections import Counter, defaultdict
import gzip
import json
import math
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
streets, _ = json.loads(gzip.open(ROOT/'native/assets/data/seoul-streets.bin').read())
ways = json.loads(Path(sys.argv[1]).read_text())
ends = defaultdict(list)
for rows in streets.values():
    for r in rows:
        if r[4] >= 5 and not r[5]:
            ends[round(r[0]), round(r[1])].append((r, 0))
            ends[round(r[2]), round(r[3])].append((r, 1))


def joined(p, toward, flow=0):
    """이 끝에서 곧게 이어지는 도로와 그 끝.

    roads.py는 상하행이 갈라진 길을 옆으로 벌려 놓으므로, 갈라진 길은 같은 쪽으로 달리는 것을 10 m까지 찾는다.
    `flow`는 한쪽으로만 달리는 길에서 차가 굴로 들어가면 1, 나오면 -1이다.
    """
    best = None
    for i in range(-11, 12):
        for j in range(-11, 12):
            for r, end in ends.get((round(p[0]) + i, round(p[1]) + j), ()):
                x, z = r[end*2:end*2 + 2]
                a, b = r[2 - end*2:4 - end*2]
                far, length = math.dist(p, (x, z)), math.dist((x, z), (a, b))
                if length < .5:
                    continue
                run = math.dist(p, toward) or 1
                cos = ((x - a)*(toward[0] - p[0]) + (z - b)*(toward[1] - p[1]))/length/run
                runs = (r[6] if (flow > 0) == (end == 1) else r[7]) > 0
                apart = flow and len(r) > 24 and r[24] and runs and cos > .9
                if far > (10 if apart else 1.6):
                    continue
                score = cos - far*.05
                if cos > .5 and (best is None or score > best[0]):
                    best = (score, r, end)
    return best and best[1:]


out, names, count = [], [], Counter()
for number, (way, tags, line) in enumerate(ways):
    # 자료의 도로 끝은 1 m로 반올림한 값이다.
    line = [list(p) for i, p in enumerate(line) if i == 0 or math.dist(p, line[i - 1]) > .5]
    if len(line) < 2:
        continue
    one = tags.get('oneway') == 'yes'
    first, last = joined(line[0], line[1], one), joined(line[-1], line[-2], -one)
    if not first or not last:
        count['끝이 이어지지 않음'] += 1
        continue
    start, stop = first[0][first[1]*2:first[1]*2 + 2], last[0][last[1]*2:last[1]*2 + 2]
    # 벌려 놓은 만큼 굴도 함께 옮긴다.
    run = [0]
    for a, b in zip(line, line[1:]):
        run.append(run[-1] + math.dist(a, b))
    move = [[e[k] - p[k] for k in (0, 1)] for e, p in ((start, line[0]), (stop, line[-1]))]
    line = [[round(p[k] + move[0][k] + (move[1][k] - move[0][k])*t/run[-1], 1) for k in (0, 1)] for p, t in zip(line, run)]
    line[0], line[-1] = start, stop
    row, end = min((first, last), key=lambda e: e[0][4])
    # `forward`는 이 터널의 차례를 따라 가는 차로다.
    along = (row is first[0]) == (end == 1)
    if row is first[0] and row is last[0]:
        along = end == 1
    forward, back = (row[6], row[7]) if along else (row[7], row[6])
    if tags.get('oneway') == 'yes' and not forward:
        forward, back = back, forward
    nodes = [line[0]]
    for a, b in zip(line, line[1:]):
        n = max(1, math.ceil(math.dist(a, b)/40))
        nodes += [[round(a[0] + (b[0] - a[0])*k/n, 1), round(a[1] + (b[1] - a[1])*k/n, 1)] for k in range(1, n)] + [b]
    heads = [math.atan2(b[0] - a[0], b[1] - a[1]) for a, b in zip(nodes, nodes[1:])]
    turn = [0] + [(a - b + math.pi) % (2*math.pi) - math.pi for a, b in zip(heads, heads[1:])] + [0]
    chain = 0
    speed = row[19] if len(row) > 19 else 0
    for i, (a, b) in enumerate(zip(nodes, nodes[1:])):
        out.append([*a, *b, *line[0], *line[-1], row[4], forward, back, 900000 + number, round(chain*10), round(turn[i]*100), round(turn[i + 1]*100), speed])
        names.append(tags.get('name', ''))
        chain += math.dist(a, b)
    count['넣음'] += 1
    if first[0][4] != last[0][4]:
        count['두 끝의 폭이 다름'] += 1
    if (first[0][6] > 0) != (last[0][6] > 0) and tags.get('oneway') == 'yes':
        count['방향이 어긋남'] += 1
path = ROOT/'native/metal/src/port/data/road-underpasses.json'
path.write_text('[\n' + ',\n'.join(json.dumps([r, name], ensure_ascii=False, separators=(',', ':')) for r, name in zip(out, names)) + '\n]\n')
print(dict(count), len(out), '토막')
