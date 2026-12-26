"""Build Kn (Sillim Line, in force from 2024-12-18) and Kl (Ui-Sinseol Line, from 2024-12-28).

python scripts/seoul/timetable-light.py 'folder of the timetables'

The folder holds SL/SL_W_20241218.json and _H_ for weekdays and holidays, and the same for UI. Each
file lists every train with its arrival and departure at every station, to half a minute.

The last four weekday trains for Sinseol-dong list Samyang Sageori before Samyang, with the time of
the station before both. They are given the two minutes from Samyang that all other trains take.
"""
import gzip
import json
from pathlib import Path
import sys

source = Path(sys.argv[1])
routes = json.loads(Path('native/assets/data/seoul.json').read_text())


def seconds(value):
    if not value:
        return 0
    hour, minute, second = map(int, value.split(':'))
    # The service day ends after midnight.
    return ((hour + 24 if hour < 3 else hour) * 60 + minute) * 60 + second


for key, name, date in [('Kn', 'SL', '20241218'), ('Kl', 'UI', '20241228')]:
    stations = [stop[1] for stop in routes[key]['stops']]
    for day, letter in enumerate('WH'):
        sheet = json.loads((source / name / f'{name}_{letter}_{date}.json').read_text())
        assert sheet['weekend'] == bool(day)
        runs = []
        for train in sheet['trains'].values():
            calls = [[stations.index(c['staName']), seconds(c['arr']), seconds(c['dpt'])] for c in train['timedata']]
            if train['trainnum'] in ('U1510', 'U1512', 'U1514', 'U1516') and not day:
                assert calls[5][0] == 6 and calls[6][0] == 5 and calls[5][1:] == calls[4][1:]
                calls[5:7] = [calls[6], [6, calls[6][1] + 120, calls[6][2] + 120]]
            direction = 1 if calls[1][0] > calls[0][0] else -1
            # It calls at every station on its way, and time never runs back.
            assert all(b[0] - a[0] == direction for a, b in zip(calls, calls[1:]))
            times = [t for call in calls for t in call[1:] if t]
            assert times == sorted(times) and len(times) == 2 * len(calls) - 2
            runs.append([train['trainnum'], '일반', key, direction, calls])
        runs.sort(key=lambda run: (run[4][0][2], run[0]))
        data = json.dumps(runs, ensure_ascii=False, separators=(',', ':')).encode()
        Path(f'native/assets/data/service/{key}-{day}.bin').write_bytes(gzip.compress(data, 9, mtime=0))
        print(key, day, len(runs), 'trains')
