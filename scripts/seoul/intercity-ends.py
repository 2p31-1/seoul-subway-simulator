"""수도권에서 떠나는 간선열차의 종착역을 `intercity-ends.json`에 적는다.

python scripts/seoul/intercity-ends.py <열번별로 옮긴 시각표 폴더>

`intercity-data.json`(2026-11-03)은 수도권 둘레의 역만 담아 종착역이 없다. 2026년 8월의 고속열차(08-03)와
일반열차(08-06) 시각표에서 번호와 차종이 같고 수도권의 시각도 맞는 열차의 종착역만 옮긴다.
"""
import json
from pathlib import Path
import sys

DATA = Path('native/metal/src/port/data')
NAMES = {'서울역': '서울', '판교': '판교(경기)'}
TYPES = {'무궁화': '무궁화호'}
# 역마다 이만큼(s) 안에서 맞아야 같은 열차로 본다. 509와 9509는 한 역만 5분 다르다.
SLACK = 300


def seconds(text):
    h, m, s = map(int, text.split(':'))
    return h * 3600 + m * 60 + s + (86400 if h < 3 else 0)


def same(row, train):
    if TYPES.get(train['trainClass'], train['trainClass']) != row['type']:
        return False
    times = {s['staName']: [seconds(t) for t in (s['arr'], s['dpt']) if t] for s in train['timedata']}
    return all(min((abs(t - at) for t in times.get(NAMES.get(name, name), [])), default=1e9) <= SLACK for name, at in row['stops'])


def main(directory):
    trains = {}
    for path in sorted(directory.glob('*/코레일 *열차 시각표*.json')):
        for train in json.loads(path.read_text(encoding='utf8'))['trains'].values():
            trains.setdefault(train['trainnum'], train)
    ends, missing = {}, []
    for row in json.loads((DATA / 'intercity-data.json').read_text(encoding='utf8')):
        if int(row['number']) % 2 == 0:
            continue  # 서울로 오는 열차는 마지막 역이 종착역이다.
        train = trains.get(row['number'])
        if train and same(row, train):
            ends.setdefault(train['dst'], []).append(int(row['number']))
        else:
            missing.append(row['number'])
    lines = [f'{json.dumps(name, ensure_ascii=False)}:{json.dumps(sorted(list_), separators=(",", ":"))}' for name, list_ in sorted(ends.items())]
    (DATA / 'intercity-ends.json').write_text('{\n' + ',\n'.join(lines) + '\n}\n', encoding='utf8')
    print(sum(map(len, ends.values())), '편, 종착역을 모르는 열차', missing)


if __name__ == '__main__':
    main(Path(sys.argv[1]))
