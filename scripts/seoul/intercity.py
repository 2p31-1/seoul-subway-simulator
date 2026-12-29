"""Extract Seoul-area stops from KORAIL's 2026-11-03 passenger timetables.

python scripts/seoul/intercity.py "$RAIL_TOOLS/timetable/timetables/latest"
https://info.korail.com/info/contents.do?key=857

The sheets publish a single time at each stop. Do not invent times for
pass-through stations or assign a different stock by train number.
"""
from collections import Counter
from contextlib import closing
from datetime import time
import json
from pathlib import Path
import sys

from openpyxl import load_workbook

REGULAR = {'무궁화': '무궁화호', 'ITX-새마을': 'ITX-새마을', 'ITX-마음': 'ITX-마음'}
# Only these services have been checked for shared paths and coupled train numbers.
MAEUM = {('경부선', '1007'), ('경부선', '1014'), ('전라선', '1506')}
HIGH_SPEED = {'KTX', 'KTX-산천', 'KTX-이음', 'KTX-청룡'}
ALIASES = {'서울': '서울역', '판교(경기)': '판교'}
WEST = set('행신 서울 용산 영등포 안양 수원 오산 서정리 평택 성환 천안 아산 온양온천 신창 광명 수서 동탄 평택지제'.split())
EAST = set('행신 서울 청량리 상봉 덕소 양평 용문 지평'.split())
STATIONS = {'중앙선': EAST, '강릉선': EAST, '중부내륙선': {'판교(경기)', '부발'}}


def service_days(note):
    if note in (None, time(), '매일'):
        return '1234567'
    return ''.join(sorted(str('월화수목금토일'.index(c) + 1) for c in note.strip()))


def run(number, kind, line, note, cells):
    # Blank spreadsheet cells can contain a zero time. An actual next-day
    # time (00:xx or 01:xx) belongs to the previous service day.
    stops = []
    for name, value in cells:
        if value is None or value == time() or isinstance(value, str) and value.endswith('경유'):
            continue
        if not isinstance(value, time):
            raise ValueError((line, number, name, value))
        seconds = (value.hour * 60 + value.minute) * 60 + value.second
        stops.append((name.strip(), seconds + (86400 if value.hour < 3 else 0)))
    area = STATIONS.get(line, WEST)
    indices = [i for i, (name, _) in enumerate(stops) if name in area]
    if not indices:
        return None
    # Retain the nearest stop beyond the shared corridor to anchor trains
    # skipping Gwangmyeong, Yangpyeong or other boundary stations.
    subset = stops[max(0, indices[0] - 1):indices[-1] + 2]
    if len(subset) < 2:
        return None
    if any(a[1] >= b[1] for a, b in zip(subset, subset[1:])):
        raise ValueError((line, number, subset))
    return dict(number=str(number), type=kind, line=line, days=service_days(note),
                stops=[[ALIASES.get(name, name), seconds] for name, seconds in subset])


def regular(book):
    # The Gyeongbu table also lists through services over its shared section.
    for line in ('경부선', '호남선', '전라선', '장항선', '중앙선'):
        rows = list(book[line].values)
        for i, header in enumerate(rows):
            for j, text in enumerate(header):
                if text != '열차번호':
                    continue
                end = next(k for k in range(i + 1, len(rows)) if rows[k][j] == '비 고')
                for col in range(j + 1, len(header)):
                    kind = rows[i - 1][col]
                    if kind == '열차종별':
                        break  # The other direction may be on the same row.
                    if kind == 'ITX-마음' and (line, str(header[col])) not in MAEUM:
                        continue
                    if kind in REGULAR and {rows[i-5][col], rows[end+1][col]} & {'서울', '용산', '청량리'}:
                        cells = ((r[j], r[col]) for r in rows[i + 1:end])
                        yield run(header[col], REGULAR[kind], line, rows[end][col], cells)


def high_speed(book):
    for sheet in book:
        if sheet.title == '동해선(부전-강릉)':
            continue
        line = sheet.title.split('(')[0]
        rows = list(sheet.values)
        for i, header in enumerate(rows):
            for j, text in enumerate(header):
                if text != '열차번호':
                    continue
                end = next(k for k in range(j + 2, len(header)) if str(header[k]).startswith('비고'))
                for row in rows[i + 1:]:
                    kind = row[j + 1]
                    if not kind:
                        continue
                    if kind in ('KTX산천', 'KTX_산천'):
                        kind = 'KTX-산천'
                    if kind not in HIGH_SPEED:
                        raise ValueError((line, kind))
                    cells = zip(header[j + 2:end], row[j + 2:end])
                    yield run(row[j], kind, line, row[end], cells)


def main(directory):
    runs = []
    for label, convert in [('일반', regular), ('고속', high_speed)]:
        path = directory / f'코레일 {label}열차 시각표 (20261103).xlsx'
        with closing(load_workbook(path, read_only=True, data_only=True)) as book:
            runs.extend(r for r in convert(book) if r)
    maeum = Counter((r['line'], r['number']) for r in runs if r['type'] == 'ITX-마음')
    if maeum != Counter(MAEUM):
        raise ValueError(f'Missing or repeated ITX-Maeum services: {maeum}')
    print(len(runs), Counter(r['type'] for r in runs))
    lines = [json.dumps(r, ensure_ascii=False, separators=(',', ':')) for r in runs]
    Path('native/metal/src/port/data/intercity-data.json').write_text('[\n' + ',\n'.join(lines) + '\n]\n', encoding='utf8')


if __name__ == '__main__':
    main(Path(sys.argv[1]))
