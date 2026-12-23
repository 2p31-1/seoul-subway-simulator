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
    # South end of Dongho bridge, 1.0 m from the other track (406947062).
    # The other track (640473000) has no such corner.
    for leg in routes['K3']['forward']:replace(leg,[4155.2,3927.0],[4155.2,3927.0],[])
    # Wondeok: both ends of a 35 m bridge (1317367600, 1317367602) lie ten
    # metres off the line through the track on either side. With them the road
    # turned 14 degrees right and 12 left within 56 m, at 100 km/h.
    for leg in routes['Kc']['forward']:replace(leg,[49732.2,10676.5],[49766.5,10683.3],[])
    for leg in routes['Kc']['back']:replace(leg,[49766.3,10686.9],[49731.9,10679.8],[])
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
