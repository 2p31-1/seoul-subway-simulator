"""Overture 건물에서 선로 둘레 1,000 m만 추려 ov.npz로 저장한다. 약 160 MB를 받는다.
overture.py <파일 주소>  (주소는 릴리스의 theme=buildings/type=building 가운데 한국이 든 조각)"""
import sys,time; import duckdb; from lib import *
B=(126.35,36.70,127.80,38.15)
def fetch(url):
    c=duckdb.connect(); c.execute("install httpfs;load httpfs;set threads=4;set memory_limit='2GB'"); out=T+'overture.parquet'
    if not os.path.exists(out):
        c.execute(f"""copy (select geometry,height,num_floors,subtype,class,names.primary as name,sources[1].dataset as src,sources[1].record_id as rec,is_underground
          from read_parquet('{url}') where bbox.xmin<{B[2]} and bbox.xmax>{B[0]} and bbox.ymin<{B[3]} and bbox.ymax>{B[1]}) to '{out}' (format parquet, compression zstd)""")
    import pyarrow.parquet as pq
    return pq.read_table(out)
if __name__=='__main__':
    t0=time.time(); os.makedirs(T,exist_ok=True); t=fetch(sys.argv[1]); L=json.load(open(T+'courses.json'))['lines']
    tr=geo.STRtree([geo.LineString([p[:2] for p in a[i:i+21]]) for a in L.values() for i in range(0,len(a)-1,20)])
    g=geo.transform(geo.from_wkb(np.array(t['geometry'].to_pylist(),object)),proj)
    i=np.unique(tr.query_nearest(geo.centroid(g),max_distance=1000,all_matches=False)[0])
    d=t.take(i).drop_columns(['geometry']).to_pydict()
    np.savez_compressed(T+'ov.npz',wkb=np.array(geo.to_wkb(g[i]),object),**{k:np.array(v,object) for k,v in d.items()})
    print(len(i),'/',len(t),'채',round(time.time()-t0),'초')
