"""Join Seoul stop coordinates and routes (2026-11-02) to TOPIS route types.

python scripts/seoul/bus-routes.py "서울시버스정류소위치정보(20261102).xlsx" "서울시버스노선별정류소정보(20261102).xlsx"
https://data.seoul.go.kr/dataList/OA-15067/A/1/datasetView.do
https://data.seoul.go.kr/dataList/OA-1095/A/1/datasetView.do
https://topis.seoul.go.kr/map/openBusMap.do
"""
from collections import defaultdict
from contextlib import closing
import json
from pathlib import Path
import re
import sys

from openpyxl import load_workbook
import requests
from shapely.geometry import LineString, Point
from shapely.strtree import STRtree


def topis():
    page = 1
    while True:
        response = requests.post('https://topis.seoul.go.kr/map/busMap/selectBusList.do',
                                 data={'routName': '', 'pageIndex': page, 'recordPerPage': 1000}, timeout=30)
        response.raise_for_status()
        result = response.json()
        yield from result['rows']
        if page >= result['paginationInfo']['totalPageCount']:
            break
        page += 1


def sections():
    # Limit scenery data to the vicinity of above-ground tracks and their
    # approaches. These bounds are a selection filter, not tunnel surveys.
    db = json.loads(Path('native/assets/data/seoul.json').read_text())
    corridors = {
        'K1': [('도봉산', '청량리'), ('서울역', '온수')],
        'K1S': [('구로', '석수')],
        'K2': [('왕십리', '잠실'), ('신림', '신도림'), ('영등포구청', '합정')],
        'K2S': [('성수', '용두')],
        'K3': [('금호', '압구정')],
        'K4': [('불암산', '쌍문'), ('이촌', '동작')],
        'K7': [('장암', '도봉산'), ('건대입구', '청담')],
        'K9': [('개화', '김포공항')],
        'Kc': [('용산', '양원')],
        'KcS': [('한국항공대', '서울역')],
        'KfG': [('광운대', '갈매')],
    }
    for key, pairs in corridors.items():
        route = db[key]
        names = [s[1] for s in route['stops']]
        for a, b in pairs:
            for leg in route['forward'][names.index(a):names.index(b)]:
                yield LineString(leg)


def rows(path):
    with closing(load_workbook(path, read_only=True, data_only=True)) as book:
        yield from book.active.iter_rows(min_row=2, values_only=True)


def main(locations, routes):
    colors = {'간선': 'blue', '지선': 'green'}
    services = {int(t['routId']): t for t in topis() if t['routType'] in colors}
    numbers = defaultdict(lambda: {'blue': set(), 'green': set()})
    terminals = {}
    for route, number, _, node, ars, *_ in rows(routes):
        info = services.get(route)
        if not info or info['routName'] != number or not re.fullmatch(r'\d{3,4}', number):
            continue
        numbers[node, ars][colors[info['routType']]].add(number)
        terminals[number] = [info['stnFirst'], info['stnLast']]

    tracks = STRtree(list(sections()))
    stops = []
    used = set()
    for node, ars, name, lon, lat, kind in rows(locations):
        service = numbers.get((node, ars))
        if not service or kind not in {'일반차로', '중앙차로', '가로변시간', '가로변전일'}:
            continue
        x, z = round((lon - 126.978) * 88400, 1), round((37.566 - lat) * 110990, 1)
        if not len(tracks.query(Point(x, z), predicate='dwithin', distance=520)):
            continue
        # The app has no names of the operators.
        name = name.removeprefix('서울교통공사.')
        stops.append(dict(id=ars, name=name, type=kind, x=x, z=z,
                          blue=sorted(service['blue']), green=sorted(service['green'])))
        used.update(service['blue'], service['green'])
    if not stops:
        raise ValueError('No matching stops')
    data = {'routes': {n: terminals[n] for n in sorted(used)}, 'stops': stops}
    Path('native/metal/src/port/data/bus-stops.json').write_text(json.dumps(data, ensure_ascii=False, separators=(',', ':'))+'\n')
    print(len(stops), 'stops,', len(used), 'routes')


if __name__ == '__main__':
    main(*sys.argv[1:])
