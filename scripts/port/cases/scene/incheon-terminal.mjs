// incheon-terminal.ts: 경인선 인천역의 세 선로와 대합실.
import {incheonGap,incheonStart,incheonTerminal,incheonTrack} from '../../../../src/scene/incheon-terminal.ts'
import {Batch} from '../../../../src/scene/geometry.ts'
import {both,bench,chunks,course,drawn,floor,kit,labels,sample,station} from './lines.mjs'
const list=both(dir=>{
  const {c,input}=course('K1',dir),st=station(c,'161'),f=floor(c),gap=2*st.edge+st.width,at=incheonStart(c)
  // way.ts의 rails는 선로 모듈에서 대조한다. 여기서는 넘긴 값만 남긴다.
  const calls=[]
  const rails=(b,a,z,second,siding,axis)=>calls.push([a,z,second?1:0,siding,axis(a),axis((a+z)/2),axis(z)])
  const track=chunks(c,at-60,at+dir*420,60,(b,a,z)=>incheonTrack(b,a,z,rails))
  const parts=Array.from({length:3},()=>new Batch(c,kit,''))
  const hall=drawn(c,b=>incheonTerminal(b,st,labels,f,gap,[parts[0],parts[1]],bench(b),parts[2]))
  return {input,output:{start:at,gap:sample(st.d-300,st.d+300,17,d=>incheonGap(c,st,d,4.3)),calls,track,hall,parts:parts.map(p=>p.finish().group)}}
})
list.other=()=>{const {c,input}=course('K2',1);return {input,output:incheonStart(c)??null}}
export default list
