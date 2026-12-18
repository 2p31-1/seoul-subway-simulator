// gyeongui.ts: 문산에서 수색까지의 선로변.
import {gyeonguiBank,gyeonguiMargin,outerRail} from '../../../../src/scene/gyeongui.ts'
import {chunks,course,sample} from './lines.mjs'
const list={}
for(const key of ['Kc','KcS'])for(const dir of [1,-1])list[key+dir]=()=>{
  const {c,input}=course(key,dir),ends=['문산','수색'].map(n=>c.stations.find(s=>s.stop.name===n)?.d??(dir>0?0:c.length))
  const lo=Math.max(0,Math.min(...ends)),hi=Math.min(c.length-1,Math.max(...ends)),probe=side=>d=>{
    const m=gyeonguiMargin(c,d,side)
    return [outerRail(c,d,side),m?[m.leg,m.kind,m.start,m.length,m.shore]:null]
  }
  const draw=side=>{
    const out=[]
    // 종류가 바뀌는 곳마다 짧은 한 칸씩.
    let last
    for(let d=lo+30;d<hi-60;d+=60){
      const m=gyeonguiMargin(c,d+30,side),id=m&&m.leg+m.kind
      if(!m||id===last&&!(m.leg==='파주 월롱'&&d<=m.start+m.length*.825&&m.start+m.length*.825<d+60)&&
        !(m.kind==='cut'&&d<=m.start+m.length*.503&&m.start+m.length*.503<d+60))continue
      last=id
      out.push(...chunks(c,d,d+60,60,(b,a,z)=>gyeonguiBank(b,a,z,side,q=>side*2.1+q*1e-5,m)))
    }
    return out
  }
  return {input,output:{probe:[-1,1].map(s=>sample(lo,hi,83,probe(s))),bank:[-1,1].map(draw)}}
}
export default list
