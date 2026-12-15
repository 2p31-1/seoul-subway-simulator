import type {Course} from '../course.ts'
import type {Simulation} from '../simulation.ts'
import {counterpart} from '../seoul/service.ts'
import type {Signal} from './waysidePlan.ts'

export type Road='local'|'express'
export function gyeonginRoad(c:Course,d:number,adjacent=false):Road|undefined{
  if(c.line.code!=='K1')return
  // Guro (141) to Incheon (161). A Gyeongwon rapid has no bearing
  // on the road selected here. Check the actual local/express alignment.
  const before=+c.before(d).stop.code
  if(!(before>=141&&before<=161)||before===141&&c.dir<0)return
  if(before===(c.dir>0?160:161))return adjacent?undefined:'local' // Dongincheon–Incheon
  const express=c.track.han?.road==='express'
  return express===adjacent?'local':'express'
}

type Traffic={at:number,reverse:boolean,express?:boolean}
const empty:readonly Traffic[]=[]
const estimates=new WeakMap<Simulation,{tick:number,trains:Traffic[]}>()
// Sample once per simulated quarter-second across all visible heads.
// A booking carries directional chainages, independently of the cab display.
function traffic(sim:Simulation){
  const service=sim.plan?.service
  if(!service)return empty
  const tick=Math.floor(sim.serviceTime*4)
  const prev=estimates.get(sim)
  if(prev?.tick===tick)return prev.trains
  const trains:Traffic[]=[]
  if(service.signalTrains){
    for(const {calls,reverse,express} of service.signalTrains){
      const train=counterpart(calls,sim.serviceTime,reverse)
      if(train)trains.push({at:train.at,reverse,express})
    }
  }else{
    for(const calls of service.opposing??[]){
      const train=counterpart(calls,sim.serviceTime)
      if(train)trains.push({at:train.at,reverse:true})
    }
  }
  estimates.set(sim,{tick,trains})
  return trains
}

// Signals are visual indications. A scheduled stop by itself does not
// restrict the aspect. SR 도시철도 시스템 일반, pp. 6-17 and 6-36.
export type Aspect='R'|'YY'|'Y'|'YG'|'G'
export function aspectFor(h:Signal,sim:Simulation,adjacent=false):Aspect{
  const c=sim.course,half=c.halfTrain,road=gyeonginRoad(c,h.d,adjacent)
  const front=sim.position+half,rear=sim.position-half
  let near=false
  if(!adjacent&&!h.reverse){
    if(front>=h.d&&rear<h.end)return 'R'
    if(h.role==='departure'){
      if(h.station===sim.final.index)return 'R'
      if(sim.current.index===h.station&&sim.stopped&&(sim.phase!=='closed'||sim.serviceTime<(sim.departureTime??0)))return 'R'
    }
    near=front>=h.end&&rear<h.following
  }else if(h.reverse){
    if(h.role==='departure'&&h.station===0)return 'R'
    if(h.single&&front>h.single[0]&&rear<h.single[1])return 'R'
  }
  const express=road==='express'
  for(const train of traffic(sim)){
    const d=train.at
    if(h.single&&train.reverse!==h.reverse&&d+half>h.single[0]&&d-half<h.single[1])return 'R'
    if(train.reverse!==h.reverse)continue
    if(road&&train.express!==undefined&&train.express!==express)continue
    if(h.reverse){
      if(d-half<=h.d&&d+half>h.end)return 'R'
      if(d-half<=h.end&&d+half>h.following)near=true
    }else{
      if(d+half>=h.d&&d-half<h.end)return 'R'
      if(d+half>=h.end&&d-half<h.following)near=true
    }
  }
  const urban=h.control==='mixed'||h.control==='metro-ats'
  if(!adjacent&&!h.reverse&&h.role==='home'&&h.station===sim.final.index){
    return road||urban&&!c.tunnel(h.d)?'Y':'YY'
  }
  if(near)return 'Y'
  if(!h.reverse&&c.limit(h.end)<c.limit(h.d)-8)return urban&&c.tunnel(h.d)?'Y':'YG'
  return 'G'
}
