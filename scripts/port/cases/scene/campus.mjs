// campus.ts: 지도에 빠진 구내 도로 잇기와 길 표면.
import fs from 'node:fs'
import {campusLinks,campusNetwork,campusSteps,campusSurface,campusVerge} from '../../../../src/scene/campus.ts'
import {Batch} from '../../../../src/scene/geometry.ts'
import {trip,surfaces} from '../../fixture.mjs'
import {clearance,ground,land,streets} from './roads.mjs'

const ways=JSON.parse(fs.readFileSync(new URL('../../../../public/data/seoul-campus.json',import.meta.url)))
const source=await streets(),network=campusNetwork(source,ways)
const changed=Object.keys(network).filter(k=>network[k]!==source[k]).map(k=>k.split(',').map(Number)).sort((a,b)=>a[0]-b[0]||a[1]-b[1])
const links=([i,j])=>network[i+','+j].filter(r=>campusLinks.has(r))
/** 원형 노선(2호선)에서는 한양대 언덕을 2 m 격자로 자른다. */
const surface=(route,step)=>async()=>{
  const {course,input}=await trip(route),kit=await surfaces()
  const b=new Batch(course,kit)
  for(const key of ['Street paving','Sidewalk pavers'])if(!kit.has(key))kit.set(key,kit.material('base').clone())
  const roads=changed.flatMap(links).filter((r,i)=>i%step===0)
  for(const r of roads)campusSurface(b,r,{ground},clearance)
  return {input:{...input,step},output:{count:roads.length,draws:b.finish().group}}
}
/** 길가의 나무와 보행등. 보행자는 street_walkers의 시험이 다룬다. */
const verge=async()=>{
  const {course,input}=await trip('K2'),kit=await surfaces()
  for(const key of ['Seoul foliage','Street LEDs','Street lighting'])kit.set(key,kit.material('base').clone())
  const grove=new Batch(course,kit),street=new Batch(course,kit),roads=changed.flatMap(links).filter((r,i)=>i%5===0)
  const place={...land,plantingClear:(x,z,w)=>Math.floor((x-w)/45)%4!==1,railPierClear:(x,z,r,paths)=>Math.floor((x+(paths?9:0))/60)%6!==2}
  for(const r of roads)campusVerge(grove,street,r,place,clearance)
  return {input,output:{grove:grove.finish().group,street:street.finish().group}}
}
export default {
  verge,
  network:()=>({input:null,output:changed.map(c=>[c,network[c.join(',')].map(r=>[...r.slice(0,8).map(Number),campusLinks.has(r),campusSteps(r)])])}),
  circle:surface('K2',3),
  line:surface('K1',11)
}
