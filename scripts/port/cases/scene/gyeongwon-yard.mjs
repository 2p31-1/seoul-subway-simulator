// gyeongwon-yard.ts: 서빙고와 왕십리의 부본선.
import {bundangCutDepth,gyeongwonBuilding,gyeongwonCutting,gyeongwonExtra,gyeongwonMapped,gyeongwonYard,gyeongwonYardShoulder} from '../../../../src/scene/gyeongwon-yard.ts'
import {both,chunks,course,sample,station} from './lines.mjs'
export default both(dir=>{
  const {c,input}=course('Kc',dir),seob=station(c,'K112').d,wang=station(c,'K116').d,nodes=new Map()
  const range=[[seob,-720,480],[wang,-720,360]].map(([d,u,v])=>[Math.min(d+dir*u,d+dir*v),Math.max(d+dir*u,d+dir*v)])
  gyeongwonCutting(c,nodes)
  return {input,output:{
    extra:range.flatMap(([a,z])=>sample(a,z,7.7,d=>gyeongwonExtra(c,d))),
    depth:sample(-700,0,13,bundangCutDepth),
    mapped:sample(240,5520,31,x=>sample(200,5220,101,z=>gyeongwonMapped(c,x,z)?1:0)),
    building:[[-1504,4539],[586,5187],[1287,5167],[1,2]].map(p=>gyeongwonBuilding(...p)),
    nodes:[...nodes].map(([k,n])=>[k,n.range,n.x,n.y,n.inside]).sort((a,b)=>a[0]-b[0]),
    track:range.map(([a,z])=>chunks(c,a,z,120,(b,a,z)=>gyeongwonYard(b,a,z))),
    shoulder:range.map(([a,z])=>[-1,1].map(s=>chunks(c,a,z,120,(b,a,z)=>gyeongwonYardShoulder(b,a,z,s,d=>s*2+d*1e-5))))
  }}
})
