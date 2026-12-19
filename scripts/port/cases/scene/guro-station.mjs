// guro-station.ts: 구로역을 지나는 종별마다 승강장 배치와 역사를 그린다.
import {buildGuro,guroAprons} from '../../../../src/scene/guro-station.ts'
import {bench,course,drawn,labels,station} from './west.mjs'
const list={}
for(const [key,type] of [['K1','일반'],['K1','급행'],['K1D','일반·급행선'],['K1S','서울 급행'],['K1G','일반']])for(const dir of [1,-1])list[key+type+dir]=()=>{
  const {c,input}=course(key,dir,type),st=station(c,'141'),f=c.line.train.floor-.026,aprons=guroAprons(c,st)
  return {input:{...input,f},output:[aprons.map(a=>[a.left,a.right,a.fence]),drawn(c,b=>buildGuro(b,st,aprons,labels,f,bench(b)))]}
}
export default list
