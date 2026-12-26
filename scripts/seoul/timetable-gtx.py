"""Build Ko from the station tables that a rail enthusiast copied from the platforms.

python scripts/seoul/timetable-gtx.py

Suseo to Dongtan, from 2026-09-01: https://pat.im/1875 (Suseo), /1816 (Seongnam), /1817 (Guseong),
/1801 (Dongtan). Unjeongjungang to Seoul Station, from 2025-03-01 and still in force in December
2026: https://pat.im/1894 (Seoul Station), /1899 (Yeonsinnae), /1904 (Daegok), /1909 (Kintex).

Every train runs through, and every one takes the same whole minutes between two stations, so the
departures from the first station give the rest. The eight tables were compared with each other: all
agree but one, Guseong 06:07 for Suseo, which lies between 06:09 at Dongtan and 06:23 at Seongnam
and is read as 06:16. The 60 and 141 trains a day each way are those of
https://news.jkn.co.kr/post/1195965 (2026-12-25).

Train numbers, seconds, standing times and the times at Unjeongjungang and at the last stations come
from a timetable of 2025-04-13 with every train. It has the same trains on weekdays and holidays, and
its other times agree with the tables above but for three trains: 63 leaves Suseo at 15:33 there, 65
at 15:47 and 60 leaves Dongtan at 14:45.
"""
import gzip
import json
from pathlib import Path

SUSEO = """
05 45
06 04 13 21 44
07 09 29 46
08 09 21 35 49
09 10 27 47
10 04 10 36
11 04 30 50
12 09 32 41
13 14 34 46
14 00 20 45
15 10 25 43
16 02 25 43 59
17 15 34 47
18 10 28 42 51
19 28 46
20 04 19 35 50
21 12 32 50
22 08 30
23 00 25 50
00 15 39
"""
DONGTAN = """
05 30 49
06 09 26 43
07 02 22 36 55
08 14 28 44
09 00 18 30 50
10 14 30 50
11 12 36
12 05 32 55
13 12 22 47
14 09 24 43
15 10 28 38 58
16 10 33 49
17 07 26 44
18 06 19 43
19 00 15 29 46
20 00 35 47
21 00 17 31 44
22 15 37
23 12 39
00 06 27
"""
SEOUL = """
05 30 45
06 00 10 20 30 36 42 48 55
07 01 07 13 20 26 32 38 45 51 57
08 03 10 16 22 28 35 41 47 53
09 00 06 12 18 25 33 41 49 57
10 05 13 21 30 40 50
11 00 10 20 30 40 50
12 00 10 20 30 40 50
13 00 10 20 30 40 50
14 00 10 18 26 34 42 50 58
15 06 14 22 30 38 46 54
16 02 10 18 26 34 42 50 57
17 04 10 16 22 29 35 41 47 54
18 00 06 12 19 25 31 37 44 50 56
19 02 09 15 21 27 34 40 46 52 59
20 07 15 23 31 39 47 55
21 03 11 19 27 35 43 51
22 00 10 20 30 40 55
23 10 25 40 55
00 10 25 38
"""
# For Seoul Station. No table of Unjeongjungang was found.
KINTEX = """
05 34 44 54
06 04 10 16 22 29 35 41 47 54
07 00 06 12 19 25 31 37 44 50 56
08 02 09 15 21 27 34 40 46 52 59
09 07 15 23 31 39 47 55
10 04 14 24 34 44 54
11 04 14 24 34 44 54
12 04 14 24 34 44 54
13 04 14 24 34 44 52
14 00 08 16 24 32 40 48 56
15 04 12 20 28 36 44 52
16 00 08 16 24 31 38 44 50 56
17 03 09 15 21 28 34 40 46 53 59
18 05 11 18 24 30 36 43 49 55
19 01 08 14 20 26 33 41 49 57
20 05 13 21 29 37 45 53
21 01 09 17 25 34 44 54
22 04 14 24 34 49
23 04 19 34 49
00 04 22 42
"""
# Table, minutes before it at which the train leaves its first station, route, direction, number of the
# first train, stations in order, and arrival and departure at each after the first in seconds.
ROUTES = [
    (SUSEO, 0, 'KoS', 1, 1, [0, 1, 2, 3], [(375, 420), (840, 870), (1260, 0)]),
    (DONGTAN, 0, 'KoS', -1, 2, [3, 2, 1, 0], [(390, 420), (840, 885), (1260, 0)]),
    (KINTEX, 4, 'Ko', 1, 1001, [0, 1, 2, 3, 4], [(240, 270), (540, 570), (930, 960), (1290, 0)]),
    (SEOUL, 0, 'Ko', -1, 1002, [4, 3, 2, 1, 0], [(330, 360), (720, 750), (1020, 1050), (1290, 0)]),
]


def departures(table):
    for line in table.split('\n'):
        hour, *minutes = line.split() or [0]
        # The service day ends after midnight.
        for minute in minutes:
            yield ((int(hour) or 24) * 60 + int(minute)) * 60


runs = []
for table, before, key, direction, number, stations, times_at in ROUTES:
    times = list(departures(table))
    assert times == sorted(set(times)) and len(times) == (60 if key == 'KoS' else 141)
    for n, first in enumerate(times):
        at = first - before * 60
        calls = [[stations[0], 0, at]]
        for station, (arrive, leave) in zip(stations[1:], times_at, strict=True):
            calls.append([station, at + arrive, leave and at + leave])
        runs.append([f'X{number + 2 * n}', '일반', key, direction, calls])
runs.sort(key=lambda run: (run[4][0][2], run[0]))
data = json.dumps(runs, ensure_ascii=False, separators=(',', ':')).encode()
for day in (0, 1):
    Path(f'native/assets/data/service/Ko-{day}.bin').write_bytes(gzip.compress(data, 9, mtime=0))
print(len(runs), 'trains')
