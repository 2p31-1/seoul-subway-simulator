import type {Simulation} from '../simulation.ts'

type Change={at:number,limit:number,kind:'line'|'curve'|'stop'}
type Pass={name:string,distance:number,time:number,basis:'목표'|'추정'|'예상'}

// Course uses nearest 2 m samples. Its values switch at odd metres, not
// necessarily at the original floating-point zone boundary. A curve has
// many small steps. Point to the first location of its lowest advisory.
function changes(sim:Simulation){
  const list:Change[]=[]
  let curve:Change|undefined
  let previous=sim.course.limit(0)
  for(let at=1;at<sim.final.d;at+=2){
    const line=sim.course.limit(at)
    if(line!==previous){
      list.push({at,limit:line,kind:'line'})
      previous=line
      curve=undefined
    }
    const limit=sim.derailLimitAt(at)
    if(limit>=line)curve=undefined
    else if(!curve){
      curve={at,limit,kind:'curve'}
      list.push(curve)
    }else if(limit<curve.limit){
      curve.at=at
      curve.limit=limit
    }
  }
  return list
}

function nextPass(sim:Simulation,now:number):Pass|undefined{
  const {current,target,course,position}=sim
  if(target.index<=current.index+1)return
  for(let i=current.index+1;i<target.index;i++){
    const station=course.stations[i],distance=station.d-position
    if(distance<=0)continue
    const name=station.stop.name
    const exact=sim.plan.service?.passTimes?.[station.i]
    if(exact)return {name,distance,time:exact,basis:'목표'}
    const from=sim.departureTime,to=sim.arrivalTime
    if(from&&to&&target.d>current.d){
      const fraction=(station.d-current.d)/(target.d-current.d)
      const span=to<from?to+86400-from:to-from
      if(span>0)return {name,distance,time:Math.round(from+span*fraction),basis:'추정'}
    }
    // Free drive has no target time. Assume immediate departure with
    // moderate acceleration, then cruise at the suggested speed.
    const v=sim.speed,cruise=Math.max(v,course.suggested(position)/3.6,1)
    const a=.8,t=(Math.min(cruise,Math.sqrt(v*v+2*a*distance))-v)/a
    const beyond=Math.max(0,distance-v*t-a*t*t/2)
    return {name,distance,time:Math.round(now+t+beyond/cruise),basis:'예상'}
  }
}

export class DriveGuide {
  private sim:Simulation
  private profile:Change[]
  private index=0
  constructor(sim:Simulation){
    this.sim=sim
    this.profile=changes(sim)
  }
  read(now:number){
    const {sim,profile}=this
    const signal=sim.terminalSignal
    const riskLimit=sim.derailRisk>0?sim.derailLimit:0
    const risk=sim.phase==='driving'&&sim.velocity>riskLimit?sim.derailRisk:0
    const limit=signal?.limit??(risk>0?riskLimit:sim.lineSpeed)
    const position=sim.position
    // Seek in either direction on a stop correction or a mode switch.
    while(this.index&&profile[this.index-1].at>position)this.index--
    while(this.index<profile.length&&profile[this.index].at<=position)this.index++
    const change:Change|undefined=signal?{at:sim.final.d,limit:0,kind:'stop'}:profile[this.index]
    const distance=change?Math.max(0,change.at-position):0
    const target=change?change.limit/3.6:0
    // Allow three seconds to react before moderate service braking.
    const decelerate=!!change&&change.at<=sim.target.d&&sim.speed>target&&
      distance<=(sim.speed**2-target**2)/1.32+sim.speed*3
    return {limit,risk,signal,pass:nextPass(sim,now),
      next:change?{kind:change.kind,limit:change.limit,distance,decelerate}:undefined}
  }
}

export type GuideReading=ReturnType<DriveGuide['read']>
