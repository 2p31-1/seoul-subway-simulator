// 지하철 출구: 지도의 모든 출구를 칸마다 놓는다. Rust 쪽은 scene/subway_entrances.rs의 시험이다.
import {Batch} from '../../../../src/scene/geometry.ts'
import {subwayEntrances} from '../../../../src/scene/subway-entrances.ts'
import entries from '../../../../native/metal/src/port/data/subway-entrances.json' with {type:'json'}
import {trip,surfaces} from '../../fixture.mjs'

// 완만한 비탈에 급한 비탈, 자료가 없는 땅, 선로에 걸린 자리를 섞는다.
const ground=(x,z)=>{const k=(Math.floor(x/176)*7+Math.floor(z/176)*3)%11;return k===4?NaN:20+8*Math.sin(x*.011)+6*Math.cos(z*.017)+(k===7?x*.4%9:0)}
// 평지 묶음은 앱이 비탈에서 계단을 더 놓는 것과 상관없이 나머지 모양을 견준다.
const flat=()=>20
const onTrack=(x,z,w,l,yaw)=>Math.floor(Math.abs(x+z+w+l+yaw*10))%13===5
const tiles=[...new Set(entries.map(e=>Math.floor(e.x/176)+','+Math.floor(e.z/176)))]
const part=(n,level)=>async()=>{
  const {course,input}=await trip('K2'),kit=await surfaces()
  const list=tiles.filter((_,i)=>i%6===n),output=[]
  for(const tile of list){const b=new Batch(course,kit,'시험');subwayEntrances(b,{ground:level?flat:ground,onTrack},tile);output.push(b.finish().group)}
  return {input:{...input,level,tiles:list.map(t=>t.split(',').map(Number))},output}
}
export default Object.fromEntries([0,1,2,3,4,5].flatMap(n=>[['part '+n,part(n,false)],['평지 '+n,part(n,true)]]))
