// hapjeong-hood.ts: 합정역 남쪽 덮개의 자리와 60 m 칸마다 그린 것.
import {drawHapjeongHood,hapjeongHood} from '../../../../src/scene/hapjeong-hood.ts'
import {both,chunks,course} from './lines.mjs'
const list={}
for(const key of ['K2','K3'])for(const [name,f] of Object.entries(both(dir=>{
  const {c,input}=course(key,dir),hood=hapjeongHood(c)
  return {input,output:hood?[[hood.a,hood.z,hood.glass],chunks(c,hood.a-70,hood.z+70,60,(b,a,z)=>drawHapjeongHood(b,a,z))]:null}
})))list[key+name]=f
export default list
