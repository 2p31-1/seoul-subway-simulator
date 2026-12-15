import {clamp,type Dir,type Network} from '../lines.ts'
import type {Simulation} from '../simulation.ts'
import {corridorRuns,readRuns,type Run} from './service.ts'
import {serviceClock} from './calendar.ts'

export type CabDisplay={
  stations:string[],position:number,dir:Dir,
  others:{number:string,position:number,dir:Dir,stopped?:boolean}[],
  calls:{name:string,arrival:number,departure:number}[],
  number:string,now:number,ato:boolean,
  callIndex?:number,itinerary?:string[],markerDir?:Dir,
  stopped?:boolean,delaySeconds?:number
}

// Use the timetable's original indices. Line 2 in the physics engine is
// rotated to the player's starting point. It has a duplicate terminal.
function locate(run:Run,time:number,loop:number){
  const [,,,dir,rows]=run
  if(time<(rows[0][1]||rows[0][2])||time>(rows.at(-1)![2]||rows.at(-1)![1]))return
  let prev=rows[0]
  for(const row of rows){
    const [i,arr,dep]=row
    if(time<(arr||dep)){
      const fraction=(time-prev[2])/((arr||dep)-prev[2])
      let span=i-prev[0]
      if(loop&&span*dir<0)span+=dir*loop
      const position=prev[0]+span*fraction
      return {position:loop?(position+loop)%loop:position,stopped:false}
    }
    // Express passes have a time but no arrival. The first row is a
    // departure from the origin, even when its arrival is also absent.
    if(time<=(dep||arr))return {position:i,stopped:!!arr||row===rows[0]}
    prev=row
  }
}

export function estimate(run:Run,time:number,loop:number){
  return locate(run,time,loop)?.position
}

export class Dispatch {
  private data:CabDisplay
  private runs:Run[][]=[]
  private loop=0
  private indices:number[]
  private stamp=-1
  constructor(sim:Simulation,net:Network){
    const {line,dir,service,train}=sim.plan
    const names=net[line.code].stops.map(s=>s.name)
    if(line.code==='K2'){names.pop();this.loop=names.length}
    this.indices=line.stops.map((s,i)=>this.loop?names.indexOf(s.name):
      line.code==='K6'&&dir<0&&i<=6?6-i:i)
    const calls=service?sim.calls.map(s=>{
      const [,arrival,departure]=service.times[s.i]
      return {name:s.stop.name,arrival,departure}
    }):[]
    this.data={stations:names,calls,itinerary:sim.calls.map(s=>s.stop.name),number:train?.number??line.train.number,position:0,dir,others:[],now:0,ato:false}
  }
  async load(sim:Simulation){
    const {service,line}=sim.plan
    // Bookings retain their selected day. Free driving can cross 03:00 or
    // jump to another day via the environment clock while paused.
    this.runs=service?.runs?[corridorRuns(service.runs,line.code)]:
      await Promise.all([0,1].map(day=>readRuns(line.code,day).catch(()=>[])))
    this.stamp=-1
  }
  update(sim:Simulation){
    const d=this.data
    const a=sim.course.before(sim.position),b=sim.course.stations[a.index+1]
    const t=clamp((sim.position-a.d)/(b.d-a.d),0,1)
    const p=this.indices[a.i]
    // On Line 6 an inbound train first reaches Eungam (6) via Saejeol
    // and then goes round the loop in the same direction as outbound trains.
    const inbound=sim.plan.line.code==='K6'&&d.dir<0
    const q=inbound&&a.i===7?6:this.indices[b.i]
    d.position=this.loop?(p+d.dir*t+this.loop)%this.loop:p+(q-p)*t
    d.markerDir=inbound&&a.i<=6?1:d.dir
    d.callIndex=sim.calls.indexOf(sim.stopped?sim.current:sim.target)
    d.ato=sim.ato
    const booked=!!sim.plan.service
    const stamp=Math.floor(booked?sim.serviceTime:sim.environmentStart/1000+sim.elapsed)
    if(this.stamp!==stamp){
      this.stamp=stamp
      const clock=booked?{day:0,now:stamp}:serviceClock(stamp)
      d.now=clock.now
      const runs=this.runs[clock.day]
      d.others.length=0
      for(const run of runs??[]){
        if(run[0]===sim.plan.train?.number)continue
        const marker=locate(run,d.now,this.loop)
        if(marker)d.others.push({number:run[0],dir:run[3],...marker})
      }
    }
    d.stopped=sim.stopped
    const call=d.calls[d.callIndex]
    const due=d.stopped?call?.departure:call?.arrival
    d.delaySeconds=due?Math.max(0,d.now-due):undefined
    return d
  }
}
