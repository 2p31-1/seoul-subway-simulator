// yeongdeungpo.ts: 영등포역과 앞뒤 선로 배치.
import {yeongdeungpoAxis,yeongdeungpoLayout,yeongdeungpoMapped,yeongdeungpoStation} from '../../../../src/scene/yeongdeungpo.ts'
import {random} from '../../../../src/scene/geometry.ts'
import {bench,course,drawn,labels,station} from './west.mjs'
const list={}
for(const [key,type] of [['K1','일반'],['K1','급행'],['K1S','서울 급행'],['K1G','일반']])for(const dir of [1,-1])list[key+type+dir]=()=>{
  const {c,input}=course(key,dir,type),st=station(c,'139'),f=c.line.train.floor-.026,at=[]
  for(let d=-600;d<=600;d+=31.7)at.push(st.d+d)
  return {input:{...input,f,at},output:[at.map(d=>[...yeongdeungpoLayout(c,st,d),yeongdeungpoAxis(c,st,d,true),yeongdeungpoAxis(c,st,d,false)]),
    drawn(c,b=>yeongdeungpoStation(b,st,[],labels,f,0,bench(b)))]}
}
list.mapped=()=>{
  const r=random(58),points=Array.from({length:4000},()=>[-6249+(r()-.5)*1200,5577+(r()-.5)*1200])
  return {input:{points},output:points.map(([x,z])=>yeongdeungpoMapped(x,z))}
}
export default list
