// 문을 여닫는 동안 프레임마다 움직인 문짝과 발판. 웹은 f32 행렬에 이동량을 더해 가므로 순서대로 지나야 같은 값이 된다.
// Rust 쪽은 scene/station.rs의 시험이다.
import * as T from 'three'
import {Station} from '../../../../src/scene/station.ts'
import {loadSeoulTrees} from '../../../../src/scene/seoul-facades.ts'
import {trip,surfaces,network} from '../../fixture.mjs'
// 가양은 지나는 급행의 문짝이 경과 시간으로도 움직인다.
const places=[['K2',0,1,'222'],['K3',-1,-1,'335'],['K9',0,1,'907'],['K9',0,1,'902'],['K7',0,1,'728'],['K1',0,1,'161'],['K1',0,1,'141'],['Ke',0,1,'A05']]
const frames=[]
for(let k=0;k<70;k++)frames.push([Math.min(1,k/24),20+k*.1])
for(let k=0;k<40;k++)frames.push([Math.max(0,1-k/31),27+k*3.7])
const matrices=group=>{const out=[];group.traverse(o=>{if(o.isInstancedMesh&&o.count)out.push(Float32Array.from(o.instanceMatrix.array.subarray(0,16*Math.min(o.count,400))))});return out}
export default Object.fromEntries(places.map(([route,from,dir,code])=>[route+' '+dir+' '+code,async()=>{
  const {course,input}=await trip(route,from,dir),kit=await surfaces(),scene=new T.Scene(),net=await network()
  await loadSeoulTrees(kit)
  const st=course.stations.find(s=>s.stop.code===code),station=new Station(course,kit,st,net,scene),output=[]
  frames.forEach(([open,elapsed],i)=>{station.update(open,elapsed);if(i%13===7||i===frames.length-1)output.push(matrices(station.group))})
  return {input:{...input,net:Object.values(net),index:st.index,frames},output}
}]))
