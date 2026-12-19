// 방지턱 도형과, 시설이 있는 실제 도로 위의 배치.
import {hump,roadFeatures,loadRoadFeatures} from '../../../../src/scene/road-features.ts'
import {streetMaterials} from '../../../../src/scene/street-finish.ts'
import {Batch} from '../../../../src/scene/geometry.ts'
import {trip,surfaces} from '../../fixture.mjs'
import {streets,ground} from './roads.mjs'
const shapes=[[6.7],[9.66,6.4,.1,4],[1.75,2.7,.076,1.35],[5.2,.86,.078],[3.1],[33.7]]
export default {
  humps:()=>({input:shapes.map(s=>[s[0],s[1]??3.6,s[2]??.1,s[3]??0]),output:shapes.map(s=>hump(...s))}),
  batch:async()=>{
    const {course,input}=await trip('K5'),kit=await surfaces(),roads=await streets()
    await loadRoadFeatures();streetMaterials(kit)
    const b=new Batch(course,kit,'시험'),controls=[]
    for(let i=-40;i<60;i++)for(let j=-40;j<40;j++)for(const r of roads[i+','+j]??[])
      controls.push({uncontrolled:1,signal:2,junction:3}[roadFeatures(b,r,ground(r[0],r[1]),ground(r[2],r[3]))]??0)
    return {input,output:{controls:Float64Array.from(controls),batch:b.finish().group}}
  }}
