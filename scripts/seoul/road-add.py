"""roads.py가 새로 받아들인 길만 뽑아 seoul-streets.bin에 더한다. 전체를 다시 뽑으면 그 뒤에 손본 길이 사라지기 때문이다.

python scripts/seoul/road-add.py <osm.pbf>
지금은 김포공항의 구내 도로(roads.py의 airport)다. 이미 있는 길과 끝이 만나는 자리의 교차로 표시는 새 길에만 넣는다.
두 번 돌리면 그대로 둔다.
"""
import ast,gzip,json,os,re,subprocess,sys,tempfile
from pathlib import Path
import osmium
root=Path(__file__).resolve().parents[2]; source=Path(sys.argv[1]).resolve(); script=root/'scripts/seoul/roads.py'
ids=ast.literal_eval(re.search(r'^airport=(\{.*\})$',script.read_text(),re.M)[1])
dest=root/'native/assets/data/seoul-streets.bin'
with tempfile.TemporaryDirectory() as d:
    d=Path(d); (d/'native/assets/data').mkdir(parents=True); os.symlink(root/'native/assets/data/seoul.json',d/'native/assets/data/seoul.json')
    ways=[osmium.osm.mutable.Way(id=w.id,nodes=[n.ref for n in w.nodes],tags=dict(w.tags)) for w in osmium.FileProcessor(str(source),osmium.osm.WAY).with_filter(osmium.filter.IdFilter(ids))]
    need={n for w in ways for n in w.nodes}
    with osmium.SimpleWriter(str(d/'some.osm.pbf')) as out:
        for n in osmium.FileProcessor(str(source),osmium.osm.NODE).with_filter(osmium.filter.IdFilter(need)): out.add_node(n)
        for w in ways: out.add_way(w)
    print('길',len(ways),'/',len(ids))
    subprocess.run([sys.executable,str(script),'some.osm.pbf'],cwd=d,check=True)
    new=json.loads(gzip.open(d/'native/assets/data/seoul-streets.bin').read())[0]
data=json.loads(gzip.open(dest).read()); old=data[0]
have={tuple(r[:4]) for v in old.values() for r in v}; n=0
for k,v in new.items():
    v=[r for r in v if tuple(r[:4]) not in have]; n+=len(v)
    if v: old.setdefault(k,[]).extend(v)
print('더한 토막',n)
if n: dest.write_bytes(gzip.compress(json.dumps(data,separators=(',',':')).encode(),mtime=0))
