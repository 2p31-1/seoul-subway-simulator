// daebang.ts: 대방역 옆 경부 본선 지하 통과부의 선로 높이와 구조물.
import {daebangCut,daebangRail,daebangUnderpass,underpassRoof} from '../../../../src/scene/daebang.ts'
import {chunks,course,drawn,scatter,station} from './west.mjs'
const list={}
for(const [key,type] of [['K1','일반'],['K1','급행'],['K1S','서울 급행'],['K1G','일반']])for(const dir of [1,-1])list[key+type+dir]=()=>{
  const {c,input}=course(key,dir,type),at=station(c,'137')?.d??0
  const points=scatter(71,-4400,5750,1900),spans=chunks(at-420,at+420)
  return {input:{...input,points,spans},output:[
    points.map(([x,z])=>[daebangRail(c,x,z)??-1,underpassRoof(x,z)??-1,daebangCut(c,x,z,24)]),
    spans.map(([a,z])=>drawn(c,b=>daebangUnderpass(b,a,z)))]}
}
export default list
