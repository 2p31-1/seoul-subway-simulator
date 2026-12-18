// guro-junction.ts: 구로 삼각선과 고가.
import {guroBounds,guroJunction,guroRightOfWay,guroTraffic} from '../../../../src/scene/guro-junction.ts'
import {chunks,course,drawn,scatter} from './west.mjs'
const list={}
for(const [key,type] of [['K1','일반'],['K1','급행'],['K1S','서울 급행'],['K1G','일반']])for(const dir of [1,-1])list[key+type+dir]=()=>{
  const {c,input}=course(key,dir,type),j=guroBounds(c),spans=chunks(j.a,j.b,120),ds=[],points=scatter(23,-8900,7500,2400)
  for(let d=j.a-20;d<j.b+20;d+=11.3)ds.push(d)
  return {input:{...input,spans,ds,points},output:[[j.start,j.a,j.b,j.player],points.map(p=>guroRightOfWay(c,...p)),
    [true,false].map(inner=>ds.map(d=>guroTraffic(c,d,inner)??null)),spans.map(([a,z])=>drawn(c,b=>guroJunction(b,a,z,j)))]}
}
export default list
