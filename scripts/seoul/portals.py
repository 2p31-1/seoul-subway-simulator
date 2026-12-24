"""Map OSM tunnel way tags to individual directional legs, including mountain bores."""
import json
import sys
from pathlib import Path
import osmium
import numpy as np
import shapely as sh

class Rails(osmium.SimpleHandler):
    def __init__(self):
        super().__init__()
        self.lines, self.covered = [], []

    def way(self, way):
        if way.tags.get('railway') not in ('rail','subway','light_rail','monorail'):
            return
        coords = [(round((n.lon-126.978)*88400,1),round((37.566-n.lat)*110990,1)) for n in way.nodes if n.location.valid()]
        if len(coords)<2:
            return
        self.lines.append(sh.LineString(coords))
        self.covered.append(way.tags.get('tunnel','no') not in ('no','building_passage') or way.tags.get('location')=='underground')

rails = Rails()
rails.apply_file(sys.argv[1], locations=True)
tree = sh.STRtree(rails.lines)
covered = np.array(rails.covered)
out = {}
for key, line in json.loads(Path('native/assets/data/seoul.json').read_text()).items():
    for direction in ['forward','back']:
        stops = line['stops'][::1 if direction=='forward' else -1]
        for (a, name, _),(b, dest, _),path in zip(stops,stops[1:],line[direction]):
            rail = sh.LineString(path)
            bins = max(1,round(rail.length/8))
            points = sh.line_interpolate_point(rail,(np.arange(bins)+.5)/bins,normalized=True)
            idx = tree.nearest(points)
            if (sh.distance(points,tree.geometries.take(idx))>7).mean()>.1:
                continue
            # Reject incidental intersections with an unrelated track.
            mask = np.convolve(np.pad(covered[idx].astype(int),5,mode='edge'),np.ones(11),'valid')>5
            changes = np.flatnonzero(mask[:-1]!=mask[1:])+1
            if len(changes):
                marks = [int(mask[0]),*[round(i/bins,5) for i in changes]]
                out[key+' '+a+' '+b] = marks
                if direction=='forward':
                    print(key,name,dest,marks)
Path('native/metal/src/port/data/portals.json').write_text(json.dumps(out,indent=None,sort_keys=True)+'\n')
