// oryu-yard.ts: 오류동 유치선과 화물선.
import {oryuLimits,oryuMappedYard,oryuSection,oryuYard} from '../../../../src/scene/oryu-yard.ts'
import {chunks,course,drawn,scatter} from './west.mjs'
const list={}
for(const type of ['일반','급행'])for(const dir of [1,-1])list[type+dir]=()=>{
  const {c,input}=course('K1',dir,type),[u,v]=oryuLimits(c),spans=chunks(Math.min(u,v)-30,Math.max(u,v)+30,120),points=scatter(41,-11792,7951,1300)
  return {input:{...input,spans,points},output:[[u,v],spans.map(([a])=>oryuSection(c,a)),points.map(p=>oryuMappedYard(c,...p)),
    spans.map(([a,z])=>drawn(c,b=>oryuYard(b,a,z)))]}
}
export default list
