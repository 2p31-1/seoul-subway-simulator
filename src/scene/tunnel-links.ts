import type {Course} from '../course.ts'
import type {Batch} from './geometry.ts'
import {junction,railCentre} from './turnout.ts'
import {loopAxes} from './nine-loop.ts'
import {gapAt} from './way.ts'

/** A crossover between the two running roads. `road` is the direction of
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
export function drawLink(b:Batch,a:number,z:number,{start,end,main,other,axis,low,high}:TunnelLink,stub=false,bearer=0x6d5a49){
  const w=railCentre(b.course.line.train.gauge)
  if(start>=a&&start<z)junction(b,start,end,main,axis)
  if(!stub&&end>=a&&end<z)junction(b,end,start,other,axis)
  // The blades take over where the heads would run into the main rails.
  const from=Math.max(a,low+4),to=Math.min(z,high-4)
  if(to>from)for(const x of [-w,w]){
    b.sweep('steel',from,to,[[x-.061,-.157],[x-.031,-.09],[x-.031,-.02],[x+.031,-.02],[x+.031,-.09],[x+.061,-.157]],0x86563b,1,1,axis,undefined,true)
    b.sweep('chrome',from,to,[[x-.034,-.02],[x-.033,-.002],[x+.033,-.002],[x+.034,-.02]],0xb5aca0,1,1,axis,undefined,true)
  }
  // Long bearers lie across the bed under the whole link.
  for(let d=Math.ceil(Math.max(a,low)/.625)*.625;d<Math.min(z,high);d+=.625){
    const x=axis(d),near=Math.abs(x-main(d))<Math.abs(x-other(d))?main(d):other(d)
    b.box('sleeper',d,(x+near)/2,-.263,Math.abs(x-near)+2.4,.23,.24,bearer)
  }
}

// Line 9, rear view of WzyIQzoJ_NM. At 5:42 a crossover leaves the road for
// Gaehwa just east of Eonju; at 0:33 and 0:36 the point machines of both roads
// lie at both ends of the pair west of Sports Complex. Metres run from the
// station towards VHS Medical Center, timed against the platforms.
// OSM ways 379091161 and 650568201 give the ones west of Sinnonhyeon and of
// VHS Medical Center, between the points of the third road there.
const nine=[['925',-167,-205],['926',105,155],['930',-205,-255],['930',-255,-205],['938',-316,-373]] as const
const links=new WeakMap<Course,TunnelLink[]>()
export function lineNineLinks(c:Course){
  let list=links.get(c)
  if(!list)links.set(c,list=!c.line.code.startsWith('K9')?[]:nine.flatMap(([code,start,end])=>{
    const s=c.stations.find(v=>v.stop.code===code)
    return s?[tunnelLink(c,s.d+c.dir*start,s.d+c.dir*end,-1)]:[]
  }))
  return list
}
// Gyeyang on the airport railway. In Commons photos 54219624992 and
// 54219624927 (2024-04-07) a crossover leaves the airport-bound road just off
// the platform and joins the Seoul-bound one, whose train comes in with its
// headlights lit. Distances are estimated from the length of the train.
// The others are OSM ways 717933089 and 1212198787 at Seoul Station, 226245406
// at Gyeyang, 227332891 beyond Geomam, 627050955 at Yeongjong, 627050966,
// 627050967, 627050972 and 627050973 at Terminal 1 and 627050981 before
// Terminal 2. The pair at Seoul is drawn longer than mapped, and the one at
// Yeongjong lies just clear of the points of the passing loops. Metres run
// from the station towards Terminal 2.
const arex:readonly [code:string,start:number,end:number,road:1|-1][]=[
  ['A01',210,250,1],['A01',252,292,-1],['A06',-116,-195,1],['A06',81,131,1],['A07',1010,1065,-1],
  ['A072',-228,-277,-1],['A10',-228,-178,1],['A10',-228,-178,-1],['A10',246,293,1],['A10',246,293,-1],
  ['A11',-399,-486,-1]
]
const open=new WeakMap<Course,TunnelLink[]>()
export function openLinks(c:Course){
  let list=open.get(c)
  if(!list){
    open.set(c,list=c.line.code!=='Ke'?[]:arex.flatMap(([code,start,end,road])=>{
      const s=c.stations.find(v=>v.stop.code===code)
      return s?[tunnelLink(c,s.d+c.dir*start,s.d+c.dir*end,road)]:[]
    }))
  }
  return list
}
export function drawOpenLinks(b:Batch,a:number,z:number){
  for(const l of openLinks(b.course))if(l.high>a&&l.low<z)drawLink(b,a,z,l,false,b.course.tunnel(l.low)?undefined:0x9a9287)
}
/** Offsets of the links at `d`, for the sound of the points. */
export const linkAxes=(c:Course,d:number)=>[...[...lineNineLinks(c),...openLinks(c)].filter(l=>d>=l.low&&d<=l.high).map(l=>l.axis(d)),...loopAxes(c,d)]
