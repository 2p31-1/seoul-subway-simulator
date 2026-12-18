// gayang.ts: 가양역 승강장, 안전문, 대피 열차의 문짝 움직임.
import {Batch} from '../../../../src/scene/geometry.ts'
import {gayangAprons,gayangDoors,gayangGap,gayangSiding,gayangStation,updateGayang} from '../../../../src/scene/gayang.ts'
import {bench,course,drawn,kit,labels,station} from './west.mjs'
const list={}
for(const key of ['K9','K9X'])for(const dir of [1,-1])for(const fitted of [true,false])list[key+dir+(fitted?'':' 표지 없음')]=()=>{
  const {c,input}=course(key,dir),st=station(c,'907'),f=c.line.train.floor-.026
  const shape=[-260,-190,-120,-82.5,0,40,82.5,111,171.3].map(t=>{const s=gayangSiding(st,st.d+t,4.15);return [s,gayangGap(st,st.d+t,4,s)]})
  const siding=gayangSiding(st,st.d,4.15),gap=gayangGap(st,st.d,4,siding),aprons=gayangAprons(st,gap,siding),a=st.d-st.half,z=st.d+st.half
  const signs=fitted?labels:Object.fromEntries(Object.entries(labels).filter(([k])=>!k.startsWith('nine')))
  return {input:{...input,f,fitted,gap,siding},output:[shape,aprons.map(p=>[p.left,p.right,p.fence]),
    drawn(c,b=>gayangStation(b,st,aprons,signs,a,z,f,4.6,-5,gap+5,bench(b)))]}
}
// 시각표에 대피가 있는 완행. 문짝은 열린 정도를 바꿔 가며 세 번 움직인다.
for(const dir of [1,-1])for(const index of [0,1,2,3])list['안전문'+dir+index]=()=>{
  const {c,input}=course('K9',dir,'일반',r=>r[4].some(q=>q[0]===6&&q[3])),st=station(c,'907'),f=c.line.train.floor-.026,t=c.line.train
  const siding=gayangSiding(st,st.d,4.15),gap=gayangGap(st,st.d,4,siding),ap=gayangAprons(st,gap,siding)[index>>1]
  const positions=[];for(let i=0;i<t.count;i++)for(const q of t.doors)positions.push(st.d+c.halfTrain-(i+.5)*t.length-q)
  positions.sort((x,y)=>x-y)
  const edge=index&1?ap.right:ap.left,s=index&1?-1:1,a=st.d-st.half,z=st.d+st.half,width=t.doorWidth+.4
  const b=new Batch(c,kit,'');gayangDoors(b,labels,positions,edge,s,f,width,a,z)
  const call=c.track.service.times[st.i],start=c.track.service.start,at=[call[3]-start+.7,call[3]-start+9,call[5]-start-.4,call[5]-start+3]
  // 대피 문짝은 그룹에 먼저 들어간다. 나머지와 나눠 비교한다.
  const own=b.group.children.length
  b.finish()
  const body=b.group.children.slice(own),moves=[]
  const group=list=>list.map(m=>m)
  const snapshot=()=>b.group.children.slice(0,own).flatMap(g=>g.children).map(m=>Float32Array.from(m.instanceMatrix.array))
  const first=snapshot()
  for(const e of at){updateGayang(b,e);moves.push(snapshot())}
  return {input:{...input,f,positions,edge,s,width,a,z,at},output:[own,group(body),first,moves]}
}
export default list
