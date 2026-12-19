// 노면 마모 자료, 가로 재질, 가로등과 표지, 도로 표지의 행선지, 가로수.
import * as T from 'three'
import {roadWearMap,streetMaterials,streetLighting,StreetSigns,streetLamp,indexStreets,onStreet} from '../../../../src/scene/street-finish.ts'
import {streetTrees} from '../../../../src/scene/street-trees.ts'
import {roadDestination} from '../../../../src/scene/road-signs.ts'
import {corrected} from '../../../../src/scene/road-grade.ts'
import {Batch,random} from '../../../../src/scene/geometry.ts'
import {trip,surfaces} from '../../fixture.mjs'
import {texture} from '../../encode.mjs'
import {streets,land} from './roads.mjs'
const frame=(i,width)=>{
  const a=i*.71,x=500+i*83,z=-300+i*61,dx=Math.sin(a),dz=Math.cos(a),rise=(i%4-1.5)*.02
  const at=(t,q,y)=>new T.Vector3(x+dx*t-dz*q,21+rise*t+y,z+dz*t+dx*q)
  return {at,yaw:Math.atan2(dx,dz),rot:new T.Quaternion().setFromEuler(new T.Euler(.02*i,a,0,'YXZ')),edge:width/2}
}
const names=['강남대로','세종대로','통일로','','종로','테헤란로']
const destinations=[]
for(const name of ['강남대로','통일로','종로','없는길'])for(let i=0;i<60;i++)destinations.push([name,-6000+i*210,-6500+i*240,i*.37])
export default {
  wear:()=>({input:null,output:texture(roadWearMap())}),
  materials:async()=>{
    const kit=await surfaces();streetMaterials(kit);new StreetSigns(kit)
    const list=()=>['Street paving','Street markings','Sidewalk pavers','Street lighting','Street LEDs','Street signage'].map(k=>kit.material(k)),out=[]
    for(const [mode,weather] of [['day','clear'],['dusk','rain'],['night','snow'],['night','rain']]){
      streetLighting(kit,mode,weather);out.push(list().map(m=>[m.opacity,m.visible,m.emissiveIntensity??null,m.color.clone()]))
    }
    return {input:null,output:out}
  },
  lamps:async()=>{
    const {course,input}=await trip('K5'),kit=await surfaces();streetMaterials(kit)
    const b=new Batch(course,kit,'시험'),signs=new StreetSigns(kit)
    // block의 공용 회전 순서는 place가 한 번 돈 뒤의 YXZ다. 앱에서는 늘 그렇다.
    new Batch(course,kit,'준비').box('base',0,0,0,1,1,1)
    for(let i=0;i<24;i++){
      const width=[7,10,14,23.4][i%4],{at,yaw,rot,edge}=frame(i,width),express=i%7===3
      streetLamp(b,signs,{at,rot,t:9+i*.3,edge,outside:edge+(express?-.12:.87),width,yaw,roadName:names[i%6],english:i%2?'Road '+i%5:'',atCrossing:i%3===0,speed:i%5===0?50:0,express})
      signs.surface(b,i%2?'bus':'limit|60',new T.Matrix4().makeRotationY(i))
    }
    return {input,output:b.finish().group}
  },
  streets:async()=>{
    const roads=await streets(),kit=await surfaces(),out=[],r=random(77)
    for(let i=4;i<=8;i++)for(let j=-4;j<=0;j++)if((i+j)%3)indexStreets(kit,corrected(roads[i+','+j]??[]))
    for(let n=0;n<20000;n++)out.push(+onStreet(kit,950+r()*1400,-1050+r()*1400,r()*4.5))
    return {input:null,output:Float64Array.from(out)}
  },
  trees:async()=>{
    const {course,input}=await trip('K5'),kit=await surfaces();streetMaterials(kit)
    kit.set('Seoul foliage',new T.MeshStandardMaterial({vertexColors:true}))
    const b=new Batch(course,kit,'시험'),seed=random(5)
    // 노선 밖의 나무는 건물 모듈의 것이라 도시 가로만 다룬다.
    for(let i=0;i<90;i++){
      const width=[10,14,23.4][i%3],{at,yaw,edge}=frame(i,width),sign=i%2?1:-1
      const near=(t,q,y)=>{const p=at(t,q,y);p.y=land.ground(p.x,p.z)+.5+y;return p}
      streetTrees(b,land,{floor:(x,z)=>Math.floor(x/60)%9===0?99:-Infinity},{at:near,edge:sign*edge,sign,side:2.56,from:1.3,to:30+i%5*9,width,yaw,lampAt:i%3?12:Infinity,
        crossingAt:i%4?Infinity:25,blocked:(d,r)=>Math.abs(d-18)<r*(i%2),seed})
    }
    return {input,output:b.finish().group}
  },
  destinations:()=>({input:destinations,output:destinations.map(d=>roadDestination(...d))}),
}
