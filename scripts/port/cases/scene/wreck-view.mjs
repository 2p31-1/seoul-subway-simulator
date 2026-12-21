// wreck-view.ts: 사고마다 네 시점의 눈과 초점, 화각을 기록한다. 땅과 지붕은 derailment.mjs의 식이다.
import {Vector3} from 'three'
import {Wreck} from '../../../../src/scene/derailment.ts'
import {sceneAngle,wreckEye} from '../../../../src/scene/wreck-view.ts'
import {country} from './derailment.mjs'
import {trip} from '../../fixture.mjs'
const looks=[[0,0,0,0,0,0],[1.3,0,.7,-.4,0,1],[4.2,0,-2.1,.9,.55,1],[99,12.5,.2,.1,0,1],[99,80,-.3,-.2,.82,1]]
const cases=(route,station,offset)=>async()=>{
  const {course:c,input}=await trip(route,station,1),at=c.stations.find(s=>s.stop.name===station).d+offset,around=country(true)
  const runs=[['overspeed',112,1,0],['collision',88,-1,2],['overspeed',38,-1,0]].map(([cause,speed,side,car],i)=>{
    const q=c.place(at+30*i,side*(17+i*6),-1)
    return {cause,speed,side,car,position:at,place:new Vector3(q.x,q.y,q.z),looks}
  })
  return {input:{...input,runs},output:runs.flatMap(r=>{
    const w=new Wreck(c,{...r,limit:80,elapsed:0,duration:3.6},around),angle=sceneAngle(c,w,r.position,r.side,r.car,r.place,around,[r.place,new Vector3(r.place.x+9,r.place.y,r.place.z-4)])
    return [Float64Array.of(angle),...looks.flatMap(([t,after,turn,tilt,small,place])=>['exterior','side','top','scene'].map(mode=>{
      const e=wreckEye(mode,c,w,r.position,r.side,r.car,t,after,turn,tilt,small,around,place?r.place:undefined,angle)
      return Float64Array.of(...e.eye,...e.focus,...e.up,e.fov,e.distance,Number(e.sky))
    }))]
  })}
}
export default {open:cases('K1','동두천중앙',500),tunnel:cases('K1','종로3가',300),viaduct:cases('K2','성수',500)}
