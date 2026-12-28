"""Points in the traced routes that no train could follow.

Found with audit-curves.mjs --spots and by comparing each track with the
opposite one: two running lines cannot come within 3.5 m of each other.
Run by extract.py, or on its own to correct native/assets/data/seoul.json.
"""
import json
from pathlib import Path

def replace(leg,start,end,points):
    """Swap the vertices from start to end, both included, for points."""
    if start not in leg:return
    leg[leg.index(start):leg.index(end)+1]=points

def tidy(routes):
    # metro.py joined the platform road at Yongmun to the opposite main
    # with a 72 m chord, a turn of 36 degrees. Follow the down road out of
    # the platform instead (OSM 934654135, 624113690) and close the 5.7 m to
    # the shared relation over the 590 m straight beyond.
    replace(routes['Kc']['forward'][-1],[54578.2,9287.0],[54756.6,9161.9],
        [[54644.4,9209.2],[54687.0,9187.3],[54727.6,9172.3],[54881.0,9086.7]])
    # From there the relation runs on along the up main. Trains to Jipyeong keep
    # to the down main and take the crossover 425 to 475 m short of the stop
    # (934654132) into platform road 4 (624113690 to 934654140).
    replace(routes['Kc']['forward'][-1],[54881.0,9086.7],[57536.1,9899.0],[
        [54881.0,9086.7],[55389.1,8803.2],[55525.1,8726.5],[55572.6,8708.4],[55616.3,8696.0],
        [55653.0,8689.3],[55656.8,8688.6],[55711.7,8684.1],[55760.0,8685.3],[55815.3,8689.4],
        [55874.4,8697.5],[55918.3,8707.6],[55975.1,8725.5],[56024.0,8744.8],[56077.9,8772.7],
        [56139.0,8812.8],[56170.6,8837.2],[56686.1,9232.0],[56980.1,9456.4],[57036.3,9500.0],
        [57066.6,9528.6],[57150.2,9587.0],[57196.9,9627.2],[57224.2,9645.1],[57275.4,9683.9],
        [57279.4,9687.2],[57333.8,9734.0],[57373.1,9771.9],[57536.1,9899.0]])
    # South end of Dongho bridge, 1.0 m from the other track (406947062).
    # The other track (640473000) has no such corner.
    for leg in routes['K3']['forward']:replace(leg,[4155.2,3927.0],[4155.2,3927.0],[])
    # Before Wondeok the map runs up to ten metres south of the track for
    # 2.5 km. Only the 35 m bridge (1317367600, 1317367602) and what lies east
    # of it are in place, which bent the road into an S (track-fixes.json).
    fixes=json.loads(Path(__file__).with_name('track-fixes.json').read_text())
    for road,way in ('down','forward'),('up','back'):
        points=[[round(v,1) for v in p] for p in fixes['Kc'][road]]
        for leg in routes['Kc'][way]:replace(leg,points[0],points[-1],points)
    # Crossover north of Suwon drawn as 16 m at 25 degrees (481143131).
    # A turnout diverges at a few degrees. Ease between the two roads.
    for _,legs in routes['K1S']['limited'][:1]:
        for leg in legs:replace(leg,[1744.4,32894.8],[1756.3,32905.8],[])
    # The map carries the name of the line on this stop.
    for stop in routes['K4']['stops']:
        if stop[1]=='정부과천청사':stop[2]='Government Complex Gwacheon'
    return routes

if __name__=='__main__':
    path=Path('native/assets/data/seoul.json')
    path.write_text(json.dumps(tidy(json.loads(path.read_text())),ensure_ascii=False,separators=(',',':')))
