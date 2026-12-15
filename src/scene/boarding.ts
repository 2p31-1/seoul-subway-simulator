import type {Simulation} from '../simulation.ts'
import type {Platform} from '../course.ts'
import type {PlatformExit} from './platform-access.ts'
import {random} from './geometry.ts'

export type Rider={id:number;height:number}
export type SeatedRider=Rider&{side:number,z:number}

// Schedule each door independently, allowing the nearest riders to clear
// the aisle before people from further down the bench enter their lane.
export function terminalQueue(seats:SeatedRider[],doors:number[]){
  const clear=doors.map(()=>2.25)
  return seats.map(rider=>{
    let door=0
    for(let j=1;j<doors.length;j++){
      if(Math.abs(doors[j]-rider.z)<Math.abs(doors[door]-rider.z))door=j
    }
    return {rider,door,distance:Math.abs(doors[door]-rider.z)}
  }).sort((a,b)=>a.distance-b.distance).map(({rider,door,distance})=>{
    const senior=rider.id>=8,rise=senior?1.24:.86,pace=senior?.92:1.2
    const walk=distance/pace,aisle=.98/pace
    const duration=rise+aisle+walk
    const atDoor=Math.max(clear[door],duration+.14+(rider.id%4)*.09)
    clear[door]=atDoor+(senior?1.23:.96)
    return {rider,door,rise,aisle,walk,atDoor,start:atDoor-duration,pace,done:false}
  })
}
type Exchange={
  aboard?:Rider
  leaving:boolean
  entering?:Rider
  waiting?:Rider
  lane:number
  delay:number
  out:number
  into:number
}

const unit=(v:number)=>Math.min(1,Math.max(0,v))
const rider=(next:()=>number)=>({id:Math.floor(8*next()),height:.93+next()*.11})

type Walker={rider:Rider,station:Platform,offset:number,door:number,start:number}

export function platformLane(exits:readonly PlatformExit[],edge:number,id:number){
  // Pass between the doors and any stair sidewall, even on narrow islands.
  let x=edge+1.74+.16*(id%3-1)
  for(const e of exits)x=Math.min(x,Math.min(Math.abs(e.x),Math.abs(e.endX))-e.width/2-.34)
  return Math.max(edge+.75,x)
}

// Distances increase towards the train's front. Stay on the platform side
// of the queue until clear of the railings, then turn into the stair mouth.
export function exitWalk(exits:readonly PlatformExit[],d:number,x:number,id:number,seconds:number){
  const nearest=exits.reduce<PlatformExit|undefined>((best,e)=>
    !best||Math.hypot(e.d-d,e.x-x)<Math.hypot(best.d-d,best.x-x)?e:best,undefined)
  if(!nearest)return
  const e=nearest,dir=Math.sign(e.endD-e.d)||1
  const lane=((id%3)-1)*Math.min(.46,Math.max(0,e.width*.5-.36))
  const entry=e.d-dir*1.3,turn=e.x+lane
  const along=Math.abs(entry-d),across=Math.abs(turn-x)
  const approach=along+across+1.3
  const run=Math.hypot(e.endD-e.d,e.endX-e.x,e.endY-e.y)
  const pace=1.16+.048*(id%6),walk=Math.max(0,seconds)*pace
  const onStairs=walk>=approach
  const climb=(walk-approach)*(e.steps?.68:1)
  if(climb>=run)return
  function plan(distance:number){
    const a=unit(distance/(along||1)),b=unit((distance-along)/(across||1))
    const c=unit((distance-along-across)/1.3),r=unit((distance-approach)/(run||1))
    return {d:d+(entry-d)*a+dir*1.3*c+(e.endD-e.d)*r,x:x+(turn-x)*b+(e.endX-e.x)*r}
  }
  const travel=onStairs?approach+climb:walk
  const radius=Math.min(.34,travel,approach+run-travel)
  const before=plan(travel-radius),after=plan(travel+radius),here=plan(travel)
  const turnAngle=Math.atan2(after.x-before.x,before.d-after.d)
  const initial=Math.sign(x)*Math.PI/2
  const yaw=initial+Math.atan2(Math.sin(turnAngle-initial),Math.cos(turnAngle-initial))*unit(walk/.58)
  const r=onStairs?climb/run:0
  // The common underpass has a landing after 19 steps. Jayang has two
  // landings. Keep the feet level while crossing each horizontal slab.
  const span=Math.abs(e.endD-e.d)
  const rest=e.endY>=e.y?0:e.steps===38&&Math.abs(span-13.3)<.02?1.14:e.steps===42?.99:0
  const flights=rest===.99?3:2
  const treads=span-rest*(flights-1)
  let landing=0
  if(rest)for(let j=1;j<flights;j++)landing+=Math.max(0,Math.min(rest,r*span-treads*j/flights-rest*(j-1)))
  const step=rest?(r*span-landing)*e.steps/treads:r*e.steps
  const rise=e.steps?(Math.floor(step)+unit((step%1)*2))/e.steps:r
  const cycle=(Math.min(walk,approach)/.55+(e.steps?step+landing/.55:Math.max(0,climb)/.55))*Math.PI
  return {d:onStairs?here.d:(before.d+here.d*2+after.d)/4,x:onStairs?here.x:(before.x+here.x*2+after.x)/4,
    y:e.y+(e.endY-e.y)*rise,yaw,stride:Math.sin(cycle)*(onStairs&&e.steps?.57:1),
    lift:Math.cos(cycle)*(onStairs&&e.steps?1.65:1)}
}

// One standing place per doorway. Terminal seats use a separate queue. Demand is
// illustrative, with more turnover at interchanges, not live passenger data.
export class Boarding {
  doors:Exchange[]=[]
  walkers:Walker[]=[]
  private clock=0
  private station?:Platform
  private time=0
  private offset=0
  private revision=0
  private prepare(st:Platform,count:number,density:number,terminal:boolean){
    const next=random(st.i*15731+8963)
    const transfer=!!st.stop?.transfers?.length
    const load=Math.min(.97,density+(transfer?.18:.06))
    const old=this.doors
    this.doors=Array.from({length:count},(_,i)=>{
      const prev=old[i]
      const aboard=prev?prev.into===1?prev.entering:prev.out===1?undefined:prev.aboard
        :next()<density?rider(next):undefined
      const leaving=!!aboard&&(terminal||next()<(transfer?.81:.49))
      const entering=!terminal&&(!aboard||leaving)&&next()<load?rider(next):undefined
      const waiting=!terminal&&next()<density*.78?rider(next):undefined
      return {aboard,leaving,entering,waiting,lane:next()<.5?-1:1,delay:next()*.46,out:0,into:0}
    })
    this.station=st
    this.time=this.offset=0
  }
  update(s:Simulation,st:Platform,count:number,density:number,endTime=0){
    const now=(s.elapsed??0)+endTime
    if(this.walkers.length&&now!==this.clock){
      this.revision++
      if(now-this.walkers[0].start>=180)this.walkers=this.walkers.filter(w=>now-w.start<180)
    }
    this.clock=now
    if(this.station!==st||this.doors.length!==count)this.prepare(st,count,density,st===s.final)
    if(s.current!==st)return this.revision
    const open=(s.phase==='open'||s.phase==='end')&&s.doors===1&&!s.speed
    const closing=s.phase==='closing'
    const closed=s.phase==='closed'||s.phase==='driving'
    // The timetable freezes when the final doors open. The scene keeps
    // its own elapsed seconds to let the last riders walk off the train.
    if(open)this.time=this.offset+(s.phase==='end'?endTime:s.stage)
    else if((closing||closed)&&this.time>0)this.offset=this.time
    else return this.revision
    // The warning leaves 1.48 s before the panels slide. Finish only
    // walkers already in motion, even if frames skip the whole warning.
    const t=this.time+(closed?2.5:closing?Math.min(1,s.stage/1.4)*2.5:0)
    for(const [door,d] of this.doors.entries()){
      const out=d.out,into=d.into
      if(d.leaving&&(open||out>0))d.out=Math.max(out,unit((t-d.delay)/2.4))
      if(d.entering&&(open||into>0))d.into=Math.max(into,unit((t-d.delay-(d.leaving?1.95:.12))/2.5))
      if(d.aboard&&out<1&&d.out===1){
        const start=now-(open?Math.max(0,t-d.delay-2.4):0)
        this.walkers.push({rider:d.aboard,station:st,offset:s.position-st.d,door,start})
      }
      if(out!==d.out||into!==d.into)this.revision++
    }
    if(closed)this.time=0
    return this.revision
  }
}
