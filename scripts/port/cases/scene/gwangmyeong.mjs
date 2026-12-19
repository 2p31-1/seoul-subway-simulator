// gwangmyeong.ts: 광명역 전동열차 승강장에서 본 역사 전체.
import {gwangmyeongLayout,gwangmyeongStation} from '../../../../src/scene/gwangmyeong.ts'
import {material} from '../../encode.mjs'
import {bench,course,drawn,kit,labels,station} from './west.mjs'
const list={}
for(const dir of [1,-1])list['K1G'+dir]=()=>{
  const {c,input}=course('K1G',dir),st=station(c,'P144-1'),f=c.line.train.floor-.026,l=gwangmyeongLayout(st.d,dir)
  return {input:{...input,f},output:[[l.center,l.start,l.end,...l.tracks],drawn(c,b=>gwangmyeongStation(b,st,[],labels,f,0,bench(b))),material(kit.material('gwangmyeong-glazing'))]}
}
export default list
