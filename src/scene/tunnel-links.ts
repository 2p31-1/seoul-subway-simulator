import type {Course} from '../course.ts'
import type {Batch} from './geometry.ts'
import {junction,railCentre} from './turnout.ts'
import {gapAt} from './way.ts'

/** A crossover between the two roads of a tunnel. `road` is the direction of
 * travel of the road it leaves at `start`; it joins the other one at `end`. */
export function tunnelLink(c:Course,start:number,end:number,road:1|-1){
  const main=(d:number)=>c.dir===road?0:gapAt(c,d),other=(d:number)=>gapAt(c,d)-main(d)
  const axis=(d:number)=>{
    const t=Math.min(1,Math.max(0,(d-start)/(end-start)))
    return main(d)+(other(d)-main(d))*t*t*(3-2*t)
  }
  return {start,end,main,other,axis,low:Math.min(start,end),high:Math.max(start,end)}
}
export type TunnelLink=ReturnType<typeof tunnelLink>

/** Rails, blades and bearers of a road that joins `main` to `other`. A stub
 * has blades at its start only. */
export function drawLink(b:Batch,a:number,z:number,{start,end,main,other,axis,low,high}:TunnelLink,stub=false){
  const w=railCentre(b.course.line.train.gauge)
  if(start>=a&&start<z)junction(b,start,end,main,axis)
  if(!stub&&end>=a&&end<z)junction(b,end,start,other,axis)
  // The blades take over where the heads would run into the main rails.
  const from=Math.max(a,low+4),to=Math.min(z,high-4)
  if(to>from)for(const x of [-w,w]){
    b.sweep('steel',from,to,[[x-.061,-.157],[x-.031,-.09],[x-.031,-.02],[x+.031,-.02],[x+.031,-.09],[x+.061,-.157]],0x86563b,1,1,axis,undefined,true)
    b.sweep('chrome',from,to,[[x-.034,-.02],[x-.033,-.002],[x+.033,-.002],[x+.034,-.02]],0xb5aca0,1,1,axis,undefined,true)
  }
  // Timber bearers lie across the slab under the whole link.
  for(let d=Math.ceil(Math.max(a,low)/.625)*.625;d<Math.min(z,high);d+=.625){
    const x=axis(d),near=Math.abs(x-main(d))<Math.abs(x-other(d))?main(d):other(d)
    b.box('sleeper',d,(x+near)/2,-.263,Math.abs(x-near)+2.4,.23,.24,0x6d5a49)
  }
}

// Line 9, rear view of WzyIQzoJ_NM. At 5:42 a crossover leaves the road for
// Gaehwa just east of Eonju; at 0:33 and 0:36 the point machines of both roads
// lie at both ends of the pair west of Sports Complex. Metres run from the
// station towards VHS Medical Center, timed against the platforms.
const nine=[['926',105,155],['930',-205,-255],['930',-255,-205]] as const
const links=new WeakMap<Course,TunnelLink[]>()
export function lineNineLinks(c:Course){
  let list=links.get(c)
  if(!list)links.set(c,list=!c.line.code.startsWith('K9')?[]:nine.flatMap(([code,start,end])=>{
    const s=c.stations.find(v=>v.stop.code===code)
    return s?[tunnelLink(c,s.d+c.dir*start,s.d+c.dir*end,-1)]:[]
  }))
  return list
}
/** Offsets of the links at `d`, for the sound of the points. */
export const linkAxes=(c:Course,d:number)=>lineNineLinks(c).filter(l=>d>=l.low&&d<=l.high).map(l=>l.axis(d))
