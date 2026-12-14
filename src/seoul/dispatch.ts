import {clamp,type Dir,type Network} from '../lines.ts'
import type {Simulation} from '../simulation.ts'
import {readRuns,type Run} from './service.ts'

export type CabDisplay={
  stations:string[],position:number,dir:Dir,
  others:{number:string,position:number,dir:Dir}[],
  calls:{name:string,arrival:number,departure:number}[],
  number:string,now:number,ato:boolean
}

// Use the timetable's original indices. Line 2 in the physics engine is
// rotated to the player's starting point. It has a duplicate terminal.
export function estimate(run:Run,time:number,loop:number){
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
      return loop?(position+loop)%loop:position
    }
    if(time<=(dep||arr))return i
    prev=row
  }
}

export class Dispatch {
  private data:CabDisplay
  private runs:Run[]=[]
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
    this.data={stations:names,calls,number:train?.number??line.train.number,position:0,dir,others:[],now:0,ato:false}
  }
  async load(sim:Simulation){
    const service=sim.plan.service
    const day=new Date(sim.environmentStart+32400000).getUTCDay()
    this.runs=service?.runs??await readRuns(sim.plan.line.code,Number(day===0||day===6)).catch(()=>[])
  }
  update(sim:Simulation){
    const d=this.data
    const a=sim.course.before(sim.position),b=sim.course.stations[a.index+1]
    const t=clamp((sim.position-a.d)/(b.d-a.d),0,1)
    const p=this.indices[a.i]
    d.position=this.loop?(p+d.dir*t+this.loop)%this.loop:p+(this.indices[b.i]-p)*t
    d.ato=sim.ato
    const clock=(sim.environmentStart/1000+32400+sim.elapsed)%86400
    d.now=Math.floor(sim.plan.service?sim.serviceTime:clock<10800?clock+86400:clock)
    if(this.stamp!==d.now){
      this.stamp=d.now
      d.others.length=0
      for(const run of this.runs){
        if(run[0]===sim.plan.train?.number)continue
        const position=estimate(run,d.now,this.loop)
        if(position!==undefined)d.others.push({number:run[0],dir:run[3],position})
      }
    }
    return d
  }
}
