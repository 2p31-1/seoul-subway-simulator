// sindorim.ts: 신도림역을 지나는 종별마다 승강장 배치와 역사를 그린다.
import {sindorimAprons,sindorimStation} from '../../../../src/scene/sindorim.ts'
import {bench,course,drawn,labels,station} from './west.mjs'
const list={}
for(const [key,type] of [['K1','일반'],['K1','급행'],['K1S','서울 급행']])for(const dir of [1,-1])list[key+type+dir]=()=>{
  const {c,input}=course(key,dir,type),st=station(c,'140'),f=c.line.train.floor-.026,aprons=sindorimAprons(c,st)
  return {input:{...input,f},output:[aprons.map(a=>[a.left,a.right,a.fence]),drawn(c,b=>sindorimStation(b,st,aprons,labels,f,0,bench(b)))]}
}
export default list
