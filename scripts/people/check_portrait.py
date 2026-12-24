"""Bounded, offline binary checks for the adult head and arm pieces."""
from collections import Counter, defaultdict
from hashlib import sha256
from math import dist
from pathlib import Path
import argparse
import json
import struct

from convert import check, cross, dot, sub

# Decode independently of the converter. X Y Z, normal, linear tint, three
# joint indices, two shares, paint zone. The last share is the remainder.
HEADER = struct.Struct('<4sBHH')
VERTEX = struct.Struct('<hhhbbbBBBBBBBBB')
TRI = struct.Struct('<HHH')
PART = {'head': 1, 'hands': 2, 'forearms': 3, 'hair': 4}


def verify(data, name, info):
    check(info['bytes'] == len(data) and sha256(data).hexdigest() == info['sha256'], name+' checksum')
    ident, kind, n, count = HEADER.unpack_from(data)
    check(ident == b'CCP1' and PART[info['part']] == info['kind'] == kind, name+' format')
    check(500 < n < 13000 and 900 < count < 25000, name+' budget')
    check(n == info['vertices'] and count == info['triangles'], name+' counts')
    end = HEADER.size + n * VERTEX.size
    check(len(data) == end + count * TRI.size, name+' length')
    points = []
    joints = set()
    regions = Counter()
    sides = defaultdict(list)
    for v in VERTEX.iter_unpack(data[HEADER.size:end]):
        x,y,z = v[:3]
        points.append(v[:3])
        check(0.98 < dot(v[3:6],v[3:6])/127**2 < 1.02, name+' normal')
        check(max(v[6:9]) > 0, name+' empty colour')
        check(max(v[9:12])<23 and v[12]+v[13]<=255, name+' weights')
        joint = {i for i,a in zip(v[9:12],(v[12],v[13],255-v[12]-v[13])) if a}
        joints.update(joint)
        zone = v[14]
        regions[zone] += 1
        side = x>0
        sides[side].append((x,y,z))
        if kind==1:
            check(abs(x)<1130 and 13700<y<17600 and abs(z)<1750, name+' head limits')
            check(zone in (0,1) and joint <= {2,3,4}, name+' head bones')
            if zone==0:
                check(joint=={4} and 14900<y<16400 and z>350, name+' eye and brow')
        elif kind == 4:
            check(abs(x)<1250 and 14100<y<17600 and abs(z)<1540,name+' hair limits')
            check(zone==2 and joint=={4},name+' hair bones')
        else:
            check(1500<abs(x)<4000 and 5800<y<10900 and abs(z)<1300, name+' arm limits')
            check(zone==1 and joint <= ({7,8,9} if side else {12,13,14}), name+' arm bones')
    triangles = list(TRI.iter_unpack(data[end:]))
    check({i for t in triangles for i in t} == set(range(n)), name+' index coverage')
    edges = Counter()
    longest = 0
    for i,j,k in triangles:
        normal = cross(sub(points[j],points[i]),sub(points[k],points[i]))
        check(dot(normal,normal)>0,name+' degenerate face')
        for a,b in ((i,j),(j,k),(k,i)):
            edges[min(a,b),max(a,b)] += 1
    for a,b in edges:
        longest = max(longest,dist(points[a],points[b]))
    check(longest < 950, name+' long edge '+str(round(longest/10,2))+' mm')
    if kind==1:
        check(joints == {2,3,4} and regions[0]>400 and regions[1]>700,name+' missing feature')
        x,y,z = zip(*points)
        check(min(y)<14200 and 16600<max(y)<17300, name+' neck and crown')
        check(1270<max(x)-min(x)<2200 and max(z)>960,name+' head size')
    elif kind==4:
        x,y,z = zip(*points)
        check(17000<max(y)<17400 and min(y)<15900,name+' crown')
    else:
        check(joints=={7,8,9,12,13,14},name+' missing hands')
        for side,pts in sides.items():
            sign = 1 if side else -1
            x,y,z = zip(*pts)
            check(6100<min(y)<7100 and 480<max(z)-min(z)<1280, name+' hand proportions')
            check(min(dist(p,(sign*2687,8434,0)) for p in pts)<350, name+' wrist fit')
            check(min(dist(p,(sign*2864,7603,20)) for p in pts)<290, name+' knuckle fit')
            check((8540<max(y)<9200 if kind==2 else 10200<max(y)<10850),name+' sleeve')
    return n, count, round(longest/10,1)


def verify_all(folder, progress=lambda:None):
    manifest = json.loads((folder/'sources.json').read_text())
    check(manifest['license']=='CC0-1.0' and manifest['source'].startswith(
        'https://github.com/makehumancommunity/makehuman/tree/'),'origin')
    expected = {'head-a01.bin','head-a07.bin'}
    for side in ('hands','forearms','hair'):
        expected.update(f'{side}-a{i:02}.bin' for i in (1,7))
    files = manifest['files']
    check(set(files)==expected and {p.name for p in folder.iterdir()}==expected|{'sources.json'},'unexpected files')
    check(len({v['sha256'] for v in files.values()})==len(expected),'duplicate asset')
    sizes = 0
    for name,info in sorted(files.items()):
        progress()
        check(name==info['part']+'-'+info['style']+'.bin',name)
        n,count,longest = verify((folder/name).read_bytes(),name,info)
        sizes += info['bytes']
        print(name,n,count,info['bytes'],'max edge',longest,'mm')
    print('Total',len(expected),'meshes',sizes,'bytes')


if __name__=='__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('directory',type=Path)
    verify_all(parser.parse_args().directory)
