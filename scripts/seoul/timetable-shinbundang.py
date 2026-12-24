"""Build Kg from the operator's 2026-11-06 station tables, with Poppler installed.

python scripts/seoul/timetable-shinbundang.py '역별 열차시각표1.zip'
https://www.shinbundang.co.kr/notice/notice1_view.jsp?viewNo=1358

Only departure minutes and short turns are published. DX numbers, the links
between station departures, seconds and arrival times are simulation estimates.
"""
import gzip
import json
from pathlib import Path
import re
import subprocess
import sys
from zipfile import ZipFile

STATIONS = [stop[1] for stop in json.loads(Path('native/assets/data/seoul.json').read_text())['Kg']['stops']]
JEONGJA = STATIONS.index('정자')
DWELL = 20
# Approximate minimum running seconds, measured with one-stop ATO starts
# in the simulator, indexed by the lower station index in either direction.
RUNTIME = {
    1: [60, 71, 68, 106, 114, 174, 424, 174, 121, 127, 135, 122, 162, 165, 141],
    -1: [60, 71, 68, 106, 120, 171, 426, 180, 121, 128, 137, 124, 166, 165, 137],
}


def station_tables(pdf):
    # The two PDFs have different font spacing. Preserve the centre hour
    # column so that 2-digit minutes stay on the correct side of each page.
    text = subprocess.check_output(['pdftotext', '-fixed', '3', '-', '-'], input=pdf).decode()
    pages = text.rstrip().split('\f')
    tables = {-1: [], 1: []}
    for name, page in zip(STATIONS, pages, strict=True):
        lines = page.splitlines()
        if ''.join(lines[0].split()) != name + '열차시각표' or '2026-11-06' not in page:
            raise ValueError(f'Unexpected page for {name}')
        header = next(i for i, line in enumerate(lines) if '방면' in line)
        centre = lines[header].index('시')
        for direction in tables:
            entries = []
            for row in lines[header + 1:]:
                if not row.strip():
                    continue
                hour = int(row[centre - 3:centre + 4]) or 24
                side = row[:centre - 3] if direction < 0 else row[centre + 4:]
                minutes = side.replace(' ', '')
                if not re.fullmatch(r'(?:[0-5]\d(?:\(정자\))?)*', minutes):
                    raise ValueError(f'Bad minute column at {name}: {row}')
                for minute, short in re.findall(r'(\d\d)(\(정자\))?', minutes):
                    departure = (hour * 60 + int(minute)) * 60
                    if entries and departure <= entries[-1][0]:
                        raise ValueError(f'Unordered departures at {name}')
                    entries.append((departure, bool(short)))
            tables[direction].append(entries)
    return tables


def trips(tables, direction):
    # No overtaking. Match the next departure in order. Extra starts at
    # Jeongja and Pangyo precede the next through train or are too close to
    # its departure from the preceding station to belong to that train.
    path = list(range(len(STATIONS)))[::direction]
    active = []
    for station in path[:-1]:
        waiting = iter(active)
        current = next(waiting, None)
        active = []
        for time, short in tables[station]:
            if current is None or time - current[-1][1] < 60:
                if station not in (path[0], JEONGJA, JEONGJA - 1):
                    raise ValueError(f'Unexpected start at {STATIONS[station]}')
                trip = []
            else:
                trip = current
                current = next(waiting, None)
                if trip[-1][2] != short:
                    raise ValueError('Short turn changed destination')
            trip.append((station, time, short))
            if short and station + direction == JEONGJA:
                yield trip
            else:
                active.append(trip)
        if current is not None:
            raise ValueError(f'Missing departure at {STATIONS[station]}')
    yield from active


def calls(trip, direction):
    rows = []
    for i, (station, minute, _) in enumerate(trip):
        # Allow two seconds beyond the minimum if the published minute permits it.
        departure = minute
        if i:
            runtime = RUNTIME[direction][min(station, station - direction)]
            if abs(minute - trip[i - 1][1] - runtime - DWELL) > 90:
                raise ValueError(f'Check departure at {STATIONS[station]}')
            earliest = rows[-1][2] + runtime + DWELL + 2
            departure = min(minute + 59, max(minute, earliest))
        rows.append([station, departure - DWELL if i else 0, departure])
    # No departure on the terminating platform. Allow ten seconds of slack.
    terminal = rows[-1][0] + direction
    duration = RUNTIME[direction][min(terminal, terminal - direction)] + 10
    rows.append([terminal, rows[-1][2] + duration, 0])
    return rows


def convert(pdf):
    tables = station_tables(pdf)
    runs = []
    for direction in (1, -1):
        for trip in trips(tables[direction], direction):
            runs.append([None, '일반·추정', 'Kg', direction, calls(trip, direction)])
    runs.sort(key=lambda run: run[4][0][2])
    for i, run in enumerate(runs, 1):
        run[0] = f'DX{i:03}'
    return runs


if __name__ == '__main__':
    with ZipFile(sys.argv[1]) as source:
        days = [convert(source.read(next(f for f in source.namelist() if f.endswith(day + '.pdf'))))
                for day in ('평일', '휴일')]
    for day, runs in enumerate(days):
        payload = json.dumps(runs, ensure_ascii=False, separators=(',', ':')).encode()
        Path(f'native/assets/data/service/Kg-{day}.bin').write_bytes(gzip.compress(payload, mtime=0))
        print('Kg', day, len(runs), 'trips', sum(len(run[4]) - 1 for run in runs), 'departures')
