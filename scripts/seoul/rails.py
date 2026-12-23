"""Every mapped rail, turnout and platform of the capital area, once.

Usage: rails.py korea.osm.pbf out.json
Coordinates are the metres of extract.py: x east, z south. Nothing here
belongs to a service. The map of shared tracks is built from this file.
"""
import json
import sys

import osmium

source,target=sys.argv[1:]
kinds={'rail','subway','light_rail','monorail','construction'}
keep=('railway','name','ref','usage','service','tunnel','bridge','layer','level','maxspeed','electrified',
      'railway:track_ref','passenger_lines','railway:preferred_direction','oneway')
area=(126.35,36.7,127.85,38.15)
ways,platforms,nodes,need=[],[],{},set()
for w in osmium.FileProcessor(source,osmium.osm.WAY).with_filter(osmium.filter.KeyFilter('railway','public_transport')):
    t=w.tags
    refs=[n.ref for n in w.nodes]
    if t.get('railway') in kinds:
        ways.append([w.id,{k:t[k] for k in keep if k in t},refs])
    elif t.get('railway') in ('platform','platform_edge') or t.get('public_transport')=='platform' and (t.get('train')=='yes' or t.get('subway')=='yes'):
        platforms.append([w.id,{k:t[k] for k in keep+('width','height') if k in t},refs])
    else:continue
    need.update(refs)
tags={}
for n in osmium.FileProcessor(source,osmium.osm.NODE).with_filter(osmium.filter.IdFilter(need)):
    lon,lat=n.location.lon,n.location.lat
    if not(area[0]<lon<area[2] and area[1]<lat<area[3]):continue
    nodes[n.id]=[round((lon-126.978)*88400,1),round((37.566-lat)*110990,1)]
    if n.tags.get('railway') or n.tags.get('public_transport'):
        tags[n.id]={k:v for k,v in n.tags if k.startswith('railway') or k in ('name','public_transport','ref')}
def inside(rows):
    return [[i,t,r] for i,t,r in rows if sum(n in nodes for n in r)>1]
json.dump(dict(ways=inside(ways),platforms=inside(platforms),nodes=nodes,tags=tags),open(target,'w'),ensure_ascii=False,separators=(',',':'))
print(len(ways),len(platforms),len(nodes),len(tags))
