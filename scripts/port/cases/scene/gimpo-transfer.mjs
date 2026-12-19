// gimpo-transfer.ts: 김포공항역 지하 3·4층의 공항철도와 9호선.
import {gimpoLayout,gimpoTransfer} from '../../../../src/scene/gimpo-transfer.ts'
import {Batch} from '../../../../src/scene/geometry.ts'
import {course,drawn,floor,kit,labels,station} from './lines.mjs'
const list={}
// 직통열차는 이 역을 지나가며 객차의 문 수가 다르다.
for(const [key,code,type] of [['Ke','A05'],['K9','902'],['Ke','A05','직통']])for(const dir of [1,-1])list[key+dir+(type??'')]=()=>{
  const {c,input}=course(key,dir,false,type)
  if(type&&c.line.train.code!=='KeX')throw Error('직통 편성이 아님')
  const st=station(c,code),g=gimpoLayout(st,c.dir)
  const parts=Array.from({length:3},()=>new Batch(c,kit,''))
  const hall=drawn(c,b=>gimpoTransfer(b,st,labels,floor(c),[parts[0],parts[1]],parts[2]))
  return {input,output:{layout:[g.upper?1:0,g.nine?1:0,g.nineTrack,g.airportTrack,g.siding??null,g.x(3.3)],hall,parts:parts.map(p=>p.finish().group)}}
}
export default list
