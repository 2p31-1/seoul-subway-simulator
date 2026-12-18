// arex-west.ts: 수색 연결선과 방화대교 앞 고가.
import {arexWest,arexWestCuts,susaekRails} from '../../../../src/scene/arex-west.ts'
import {both,chunks,course,sample} from './lines.mjs'
export default both(dir=>{
  const {c,input}=course('Ke',dir),a=c.stations.find(s=>s.stop.code==='A04').d,z=a+dir*7700
  const lo=Math.min(a,z),hi=Math.max(a,z),cuts=arexWestCuts(c)
  return {input,output:{cuts,rails:sample(lo,hi,11.3,d=>susaekRails(c,d)),
    flags:sample(lo,hi,60,d=>{let hit;chunks(c,d,d+.01,.02,(b,a,z)=>{hit=arexWest(b,a,z)});return hit}),
    track:chunks(c,lo+1400,hi,120,(b,a,z)=>arexWest(b,a,z)),
    split:cuts.slice(0,6).map((d,i)=>i%2?null:chunks(c,d,cuts[i+1],Math.abs(cuts[i+1]-d),(b,a,z)=>arexWest(b,a,z)))}}
})
