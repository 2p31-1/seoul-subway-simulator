import type {Simulation} from '../simulation.ts'
import type {Platform} from '../course.ts'
import {random} from './geometry.ts'

export type Rider={id:number;height:number}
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

// One standing place per doorway. The seated riders stay put. Demand is
// illustrative, with more turnover at interchanges, not live passenger data.
export class Boarding {
  doors:Exchange[]=[]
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
  update(s:Simulation,st:Platform,count:number,density:number){
    if(this.station!==st||this.doors.length!==count)this.prepare(st,count,density,st===s.final)
    if(s.current!==st)return this.revision
    const open=s.phase==='open'&&s.doors===1&&!s.speed
    const closing=s.phase==='closing'
    const closed=s.phase==='closed'||s.phase==='driving'
    // The simulation stops advancing as soon as the final doors are open.
    if(s.phase==='end'&&s.doors===1){
      for(const d of this.doors)if(d.leaving&&d.out!==1){d.out=1;this.revision++}
      return this.revision
    }
    if(open)this.time=this.offset+s.stage
    else if((closing||closed)&&this.time>0)this.offset=this.time
    else return this.revision
    // The warning leaves 1.48 s before the panels slide. Finish only
    // walkers already in motion, even if frames skip the whole warning.
    const t=this.time+(closed?2.5:closing?Math.min(1,s.stage/1.4)*2.5:0)
    for(const d of this.doors){
      const out=d.out,into=d.into
      if(d.leaving&&(open||out>0))d.out=Math.max(out,unit((t-d.delay)/2.4))
      if(d.entering&&(open||into>0))d.into=Math.max(into,unit((t-d.delay-(d.leaving?1.95:.12))/2.5))
      if(out!==d.out||into!==d.into)this.revision++
    }
    if(closed)this.time=0
    return this.revision
  }
}
