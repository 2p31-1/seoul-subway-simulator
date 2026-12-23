"""Platform length of every station, from the outlines in OSM.

Usage: platform-lengths.py rails.json seoul.json [out.json]
The length belongs to the station, whatever train calls there. A platform
counts when it lies along the road of a service at one of its stops.
"""
import json
import math
import sys
from collections import defaultdict

rails,network=(json.load(open(p)) for p in sys.argv[1:3])
nodes=rails['nodes']
cell=defaultdict(list)
for way,tags,refs in rails['platforms']:
    pts=[nodes[str(r)] for r in refs if str(r) in nodes]
    if len(pts)<2:continue
    for key in {(int(x//200),int(z//200)) for x,z in pts}:cell[key].append((way,tags,pts))
found=defaultdict(dict)
for key,route in network.items():
    stops=route['stops']
    for legs,back in ((route['forward'],False),(route['back'],True)):
        for j,leg in enumerate(legs):
            for end in (0,-1):
                i=j+(end!=0)
                stop=stops[len(stops)-1-i if back else i]
                (x,z),line=leg[end],leg if end==0 else leg[::-1]
                # The tangent over the platform, not over the first few metres.
                u,v=next((p for p in line if math.hypot(p[0]-x,p[1]-z)>90),line[-1])
                n=math.hypot(u-x,v-z) or 1
                dx,dz=(u-x)/n,(v-z)/n
                for cx in range(int(x//200)-1,int(x//200)+2):
                    for cz in range(int(z//200)-1,int(z//200)+2):
                        for way,tags,pts in cell[cx,cz]:
                            s=[(p-x)*dx+(q-z)*dz for p,q in pts]
                            t=[(q-z)*dx-(p-x)*dz for p,q in pts]
                            # Along the train, beside the road and next to the stop.
                            if min(s)>0 or max(s)<0 or min(map(abs,t))>9 or max(t)-min(t)>45:continue
                            found[key,stop[0],stop[1]][way]=max(s)-min(s)
lengths={}
for (key,code,name),ways in found.items():
    lengths.setdefault((code,name),{}).update({(way,key):l for way,l in ways.items()})
out={}
for (code,name),ways in sorted(lengths.items()):
    sizes=sorted(ways.values())
    out[code]=round(sizes[len(sizes)//2])
    keys=sorted({k for _,k in ways})
    print(code,name,'/'.join(keys),out[code],[round(s) for s in sizes][:12])
if len(sys.argv)>3:json.dump(out,open(sys.argv[3],'w'),separators=(',',':'))
