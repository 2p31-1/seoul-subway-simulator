// derailment.ts: 노선·원인·속도·방향마다 사고의 모든 차량 자세와 충격, 파손 정도를 기록한다.
import {Quaternion,Vector3} from 'three'
import {Wreck,battery,mains,trampled} from '../../../../src/scene/derailment.ts'
import {trip} from '../../fixture.mjs'

export const country=on=>on?{ground:(x,z)=>40+.004*x-.003*z,
  roof:(x,z)=>Math.floor(x/40)%7===0&&Math.floor(z/40)%5===0?90:-Infinity,
  beside:(d,side)=>side>0&&Math.floor(d/100)%9===0?2.3:Infinity,siding:(x,z)=>Math.floor((x+z)/25)%3===0,woods:(x,z)=>Math.floor((x-z)/35)%4===0,yard:(x,z)=>Math.floor((x+2*z)/28)%6===0}:{ground:()=>NaN,roof:()=>-Infinity}
const times=[0,.05,.31,.77,1.4,2.3,3.9,6.1,99]
const cases=(route,station,offset)=>async()=>{
  const {course,input}=await trip(route,station,1),at=course.stations.find(s=>s.stop.name===station).d+offset
  const runs=[]
  for(const cause of ['overspeed','collision','buffer'])for(const [speed,side,car] of [[112,1,0],[93,-1,1],[61,1,3],[36,-1,0]])
    for(const on of [false,true])runs.push({cause,speed,side,car,position:at+speed,country:on})
  const count=course.line.train.count
  return {input:{...input,times,runs},output:runs.map(r=>{
    const w=new Wreck(course,{...r,limit:80,elapsed:0,duration:3.6},country(r.country)),poses=[]
    for(const t of times)for(let i=0;i<count+(w.broken<0?0:1);i++){
      const p=w.pose(i,t,3.12,{position:new Vector3(),rotation:new Quaternion()})
      poses.push([p.position,p.rotation])
    }
    return {gaps:trampled(course,w,r.position,3.12).map(g=>[g.side,g.a,g.z]),duration:w.duration,broken:w.broken,breaks:w.breaks,closed:w.closed,loose:w.loose,
      damage:w.damage.map(d=>Float64Array.of(d.front,d.rear,d.short,d.side,d.force)),
      impacts:w.impacts.map(k=>[k.at,k.force,k.car,k.kind]),poses,power:Float64Array.from(times.flatMap(t=>[mains(t),battery(t)]))}
  })}
}
export default {open:cases('K1','동두천중앙',500),bend:cases('K1','소요산',500),tunnel:cases('K1','종로3가',300),viaduct:cases('K2','성수',500),
  short:cases('Kk','강남대',300)}
