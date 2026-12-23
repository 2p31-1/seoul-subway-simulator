// 수인선 역 앞마당: 땅이 있을 때의 포장과 도로를 피한 빈칸, 입구, 역사.
// 역 대조(station.mjs)에는 땅이 없어 포장이 그려지지 않는다. Rust 쪽은 scene/stations/forecourt.rs의 시험이다.
import * as T from 'three'
import {Station} from '../../../../src/scene/station.ts'
import {loadSeoulTrees} from '../../../../src/scene/seoul-facades.ts'
import {vergeLand} from '../../../../src/scene/verge.ts'
import {network,surfaces,trip} from '../../fixture.mjs'
// 완만히 기운 땅과 비스듬한 찻길로 대신한다.
const ground=(x,z)=>4+x*.0002+.6*Math.sin(x*.021+z*.013)
const railPierClear=(x,z,r)=>Math.abs(Math.sin(x*.03+z*.05))*20>r+1
const cases={}
for(const code of ['K248','K249','K250','K259','K260','K261','K262','K263','K264','K266','K267'])for(const dir of [1,-1])cases[code+(dir>0?'+':'-')]=async()=>{
  const {course:c,input}=await trip('Kd',dir>0?0:-1,dir),kit=await surfaces();await loadSeoulTrees(kit)
  vergeLand.set(c,{ground,railPierClear,plantingClear:()=>false})
  const st=c.stations.find(s=>s.stop.code===code),m=new Station(c,kit,st,await network(),new T.Scene())
  return {input:{...input,net:Object.values(await network()),index:st.index},output:m.group}
}
export default cases
