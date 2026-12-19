// yongsan-north-yard.ts: 용산 북쪽 선로 묶음을 본선·완행·급행에서 그린다.
import {yongsanNorthAxes,yongsanNorthMapped,yongsanNorthYard} from '../../../../src/scene/yongsan-north-yard.ts'
import {chunks,course,drawn,scatter} from './west.mjs'
const list={}
for(const [key,type] of [['K1','일반'],['K1','급행'],['K1S','서울 급행']])for(const dir of [1,-1])list[key+type+dir]=()=>{
  const {c,input}=course(key,dir,type),h=c.track.han
  if(!h)return {input:null,output:null}
  const at=s=>h.yongsan+s*dir,spans=chunks(at(-1160),at(-200)),ds=[],points=scatter(31,-830,3500,1100)
  for(let s=-1130;s<-240;s+=7.3)ds.push(at(s))
  return {input:{...input,spans,ds,points},output:[ds.map(d=>yongsanNorthAxes(c,d)),points.map(p=>yongsanNorthMapped(c,...p)),
    spans.map(([a,z])=>drawn(c,b=>yongsanNorthYard(b,a,z)))]}
}
export default list
