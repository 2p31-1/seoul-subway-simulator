"""Attach OSM road fixtures to the rendered edges from roads.py.

Run after roads.py with the same Geofabrik korea.osm.pbf. Coordinates use
the game's projection. Store the OSM node ID for each match. Segment lengths,
approach setbacks and rendered dimensions are model approximations.
"""
import gzip
import json
import math
import sys
from collections import Counter, defaultdict
from pathlib import Path

import osmium

roads = json.loads(gzip.decompress(Path('native/assets/data/seoul-streets.bin').read_bytes()))[0]
# Reject markings which belong only to footpaths, private drives, flyovers
# or tunnel ways absent from the street model. Keys match roads.py.
allowed = {'motorway','trunk','primary','secondary','tertiary','residential','unclassified'}
calming = {'hump','bump','table','cushion','rumble_strip'}
points = {}
linked = set()
stream = osmium.FileProcessor(sys.argv[1], osmium.osm.NODE | osmium.osm.WAY)
for obj in stream.with_filter(osmium.filter.KeyFilter('highway','traffic_calming')):
    tags = obj.tags
    kind = tags.get('highway')
    if obj.is_way():
        if kind in allowed and not tags.get('tunnel') and tags.get('bridge','no') in ('no','false','0'):
            linked.update(n.ref for n in obj.nodes if n.ref in points)
        continue
    feature = tags.get('traffic_calming')
    if feature not in calming and kind not in ('crossing','traffic_signals'):
        continue
    if not obj.location.valid():
        continue
    x = (obj.location.lon-126.978)*88400
    z = (37.566-obj.location.lat)*110990
    crossing = tags.get('crossing','')
    signals = tags.get('crossing:signals')
    mode = None
    if kind == 'traffic_signals':
        mode = 'junction'
    elif kind == 'crossing' and crossing not in ('no','unmarked'):
        if signals == 'no' or crossing == 'uncontrolled':
            mode = 'uncontrolled'
        elif signals == 'yes' or 'traffic_signals' in crossing:
            mode = 'signal'
        else:
            mode = 'marked'
    points[obj.id] = (complex(x,z), feature if feature in calming else None, mode)

# Group by the 250 m street grid. A marker at the very end of a way can
# have a parent edge in a neighbouring tile. Search by the edge midpoint.
buckets = defaultdict(list)
for node in sorted(linked):
    p, feature, mode = points[node]
    buckets[math.floor(p.real/250),math.floor(p.imag/250)].append((node,p,feature,mode))

records = []
nearest = {}
for cell, rows in roads.items():
    i,j = map(int,cell.split(','))
    candidates = [p for u in range(i-1,i+2) for v in range(j-1,j+2)
                  for p in buckets.get((u,v),())]
    if not candidates:
        continue
    for row in rows:
        x,z,u,v,width,bridge,_,_,motorway = row[:9]
        if bridge or motorway:
            continue
        start,end = complex(x,z),complex(u,v)
        length = abs(end-start)
        if length < 3:
            continue
        axis = (end-start)/length
        centre = row[18]/10 if len(row)>18 and row[11] else 0
        clip = row[17]/10 if len(row)>17 else 0
        control = None
        key = [round(t*10) for t in row[:4]]
        for node,p,feature,mode in candidates:
            if abs(end-p)>length+6:
                continue
            d = (p-start)*axis.conjugate()
            # Raw coordinates are rounded to metres. Divided roads may also
            # be shifted laterally from the mapped centreline by roads.py.
            tolerance = 4.2 if len(row)>24 and row[24] else 1.4
            if abs(d.imag)>tolerance or not -1<d.real<length+1:
                continue
            if width>=6 and abs(d.real-length)<1.1:
                if centre>2.5 and mode in ('signal','uncontrolled') and row[11]==2:
                    control = [key,mode,0,node]
                elif mode=='junction' and not control:
                    if centre>2.5:
                        control = [key,'signal',0,node]
                    elif length-clip>9 and not row[11]:
                        control = [key,'junction',0,node]
            # Narrow roads don't have crossing columns. Fill the missing
            # zebras only there, never paint a second set over a wide street.
            if width<6 and mode in ('marked','signal','uncontrolled'):
                feature = 'zebra'
            if not feature:
                continue
            if centre and abs(centre-d.real)<4 and feature!='table':
                continue
            if feature=='table' and not centre:
                continue
            t = min(length,max(0,d.real))
            error = abs(start+axis*t-p)
            if error<nearest.get(node,(math.inf,))[0]:
                nearest[node] = (error,[key,feature,round(t*10),node])
        if control:
            records.append(control)
records.extend(r for _,r in nearest.values())
records.sort()
print(Counter(r[1] for r in records), 'nodes', len({r[3] for r in records}))
payload=json.dumps(records,separators=(',',':')).encode()
Path('native/assets/data/seoul-road-features.bin').write_bytes(gzip.compress(payload,mtime=0))
