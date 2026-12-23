// emergency.ts: 긴급차량의 자리, 던지는 빛, 차체와 글씨, 경광등을 기록한다.
import {PointLight} from 'three'
import {Wreck} from '../../../../src/scene/derailment.ts'
import {Emergency,responders} from '../../../../src/scene/emergency.ts'
import {country} from './derailment.mjs'
import {trip,surfaces} from '../../fixture.mjs'
import {junction} from './seongsu-roads.mjs'
const around={...country(true),onTrack:(x,z)=>Math.floor(x/17)%6===0&&Math.floor(z/13)%5===0,water:x=>Math.floor(x/90)%8===0,overpass:(x,z)=>Math.floor((x-z)/22)%7===0,
  street:(x,z)=>Math.floor(z/30)%6===0?{yaw:.4,y:40.6+.004*x}:undefined}
const cases=(route,station,offset)=>async()=>{
  const {course:c,input}=await trip(route,station,1),kit=await surfaces(),at=c.stations.find(s=>s.stop.name===station).d+offset
  const runs=[['overspeed',112,1,0],['collision',60,-1,2]].map(([cause,speed,side,car])=>({cause,speed,side,car,position:at}))
  return {input:{...input,runs,roads:await junction(route)},output:runs.map(r=>{
    const w=new Wreck(c,{...r,limit:80,elapsed:0,duration:3.6},country(true))
    const e=new Emergency(kit,responders(c,r.position+c.halfTrain-c.lengthOfCar*(r.car+1),w,c.line.train.count,c.line.train.width,around))
    const lights=[0,1.37,8.9].flatMap(t=>[0,1,2,3].map(i=>{
      const l=new PointLight();e.light(i,t,l)
      return e.places[i]?Float64Array.of(...l.position,l.color.r,l.color.g,l.color.b,l.intensity):null
    }))
    return {places:e.places.map(p=>[p.kind,p.x,p.y,p.z,p.yaw]),lights,model:e.group}
  })}
}
export default {open:cases('K1','동두천중앙',500),tunnel:cases('K1','종로3가',300),piers:cases('K2','성수',-420)}
