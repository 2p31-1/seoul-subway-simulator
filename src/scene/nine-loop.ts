import {clamp} from '../lines.ts'
import type {Course,Platform} from '../course.ts'
import type {Batch} from './geometry.ts'
import type {Apron} from './openStation.ts'
import {junction,railCentre} from './turnout.ts'
import {gapAt} from './way.ts'

type Rails=(b:Batch,a:number,z:number,second:boolean,siding:number,axis:(d:number)=>number)=>void
export type LoopPlan={aprons:Apron[];wall:number;farWall:number;road:number;side:-1|1}

// Sinnonhyeon and VHS Medical Center: two through tracks between a side
// platform and an island whose outer face serves a third track, on the side
// of the trains to Gaehwa. OSM ways around stop_positions 925 and 938, the
// signature PRRPS / PLXPL in the track diagrams, photos 28940 and 39124.
// The island width is an estimate from the photographs.
const island=9,open=2.48
const reachOf=(st:Platform)=>st.edge+island+st.edge
/** Local track frame: the player's road at zero, the other one at `gap`. */
export function loopPlan(c:Course,st:Platform,gap:number):LoopPlan|undefined{
  if(!c.line.code.startsWith('K9')||st.stop.code!=='925'&&st.stop.code!=='938')return
  const e=st.edge,side=clamp(st.width||5.3,4.1,7.7),reach=reachOf(st)
  return c.dir<0
    ?{aprons:[{left:-e-island,right:-e,fence:0},{left:gap+e,right:gap+e+side,fence:1}],
      wall:-reach-open,farWall:gap+e+side,road:-reach,side:-1}
    :{aprons:[{left:-e-side,right:-e,fence:-1},{left:gap+e,right:gap+e+island,fence:0}],
      wall:-e-side,farWall:gap+reach+open,road:gap+reach,side:1}
}

// Where the third road joins the road for Gaehwa, in metres from the stop
// towards VHS Medical Center. OSM ways 379091106 and 379091132 put the points
// at Sinnonhyeon some 160 m either side of the stop. Cab footage looking back
// from a train for Gaehwa (WzyIQzoJ_NM, 6:24 to 6:36) passes a striped buffer
// stop on that side about 200 m out, where the vault steps from two roads to
// three, so the points are set by the running time. The west end follows the
// map and is an estimate. At VHS Medical Center way 650568203 gives the west
// end; the roads beyond the terminus are not modelled.
type Lead={toe:number,buffer?:number}
const leads:Record<string,Lead[]>={'925':[{toe:-205},{toe:212,buffer:206}],'938':[{toe:-271}]}
// Clear of the running road, the stub runs beside it at the usual spacing.
const beside=4.25,parting=6
export type LoopLead={
  /** Points on the running road, the platform end and the side of the station. */
  toe:number,from:number,out:1|-1,low:number,high:number
  main:(d:number)=>number,axis:(d:number)=>number
  /** Short stub straight on to a buffer stop. */
  stub?:{from:number,end:number,axis:(d:number)=>number}
  /** Extra width of the tunnel on the side of the third road. */
  extra:(d:number)=>number
}
const cache=new WeakMap<Course,LoopLead[]>()
export function loopLeads(c:Course):LoopLead[]{
  let list=cache.get(c)
  if(list)return list
  cache.set(c,list=[])
  if(!c.line.code.startsWith('K9'))return list
  // The road for Gaehwa is the player's own on the way there.
  const side=c.dir<0?-1:1,main=(d:number)=>c.dir<0?0:gapAt(c,d)
  for(const st of c.stations)for(const {toe:t,buffer} of leads[st.stop.code]??[]){
    const reach=reachOf(st),toe=st.d+c.dir*t,out=toe<st.d?-1:1,from=st.d+out*(st.half+3)
    const u=(d:number)=>clamp((d-from)/(toe-from),0,1)
    const offset=(d:number)=>{const v=u(d);return reach*(1-v*v*(3-2*v))}
    const axis=(d:number)=>main(d)+side*offset(d)
    let stub:LoopLead['stub'],aside=offset
    if(buffer!==undefined){
      // Leave the curve on its tangent and ease out parallel to the main road.
      let a=from,z=toe
      for(let i=0;i<30;i++){const m=(a+z)/2;if(offset(m)>parting)a=m;else z=m}
      const start=a,end=st.d+c.dir*buffer,slope=(offset(start+out*.5)-offset(start-out*.5))
      const run=2*(beside-parting)/slope
      const wide=(d:number)=>{const x=clamp((d-start)*out,0,run);return parting+slope*x-slope*x*x/(2*run)}
      stub={from:start,end,axis:d=>main(d)+side*wide(d)}
      aside=d=>(d-start)*out<0||(d-end)*out>0?offset(d):Math.max(offset(d),wide(d))
    }
    const low=Math.min(toe,from),high=Math.max(toe,from)
    list.push({toe,from,out,low,high,main,axis,stub,extra:d=>d<low||d>high?0:aside(d)})
  }
  return list
}
/** Signed width the third road adds beside the two running ones, the platforms included. */
export function loopWidth(c:Course,d:number){
  if(!c.line.code.startsWith('K9'))return 0
  const side=c.dir<0?-1:1
  for(const l of loopLeads(c))if(d>=l.low&&d<=l.high)return side*l.extra(d)
  const st=c.nearest(d)
  return leads[st.stop.code]&&Math.abs(d-st.d)<=st.half+3?side*reachOf(st):0
}
/** Offsets of the third road and its stub, for the sound of the points. */
export const loopAxes=(c:Course,d:number)=>loopLeads(c).filter(l=>d>=l.low&&d<=l.high).map(l=>l.axis(d))

const heads=(b:Batch,a:number,z:number,axis:(d:number)=>number)=>{
  if(z<=a)return
  const w=railCentre(b.course.line.train.gauge)
  for(const x of [-w,w]){
    b.sweep('steel',a,z,[[x-.061,-.157],[x-.031,-.09],[x-.031,-.02],[x+.031,-.02],[x+.031,-.09],[x+.061,-.157]],0x86563b,1,1,axis,undefined,true)
    b.sweep('chrome',a,z,[[x-.034,-.02],[x-.033,-.002],[x+.033,-.002],[x+.034,-.02]],0xb5aca0,1,1,axis,undefined,true)
  }
}
const place=(l:LoopLead,x:number)=>{
  // Distance at which the third road is x metres from the running road.
  let a=l.from,z=l.toe
  for(let i=0;i<30;i++){const m=(a+z)/2;if(Math.abs(l.axis(m)-l.main(m))>x)a=m;else z=m}
  return (a+z)/2
}
/** The third road between the platforms and the points. */
export function drawLoopLeads(b:Batch,a:number,z:number,rails:Rails){
  const c=b.course
  for(const l of loopLeads(c)){
    if(l.high<=a||l.low>=z)continue
    const {toe,from,out,main,axis,stub}=l
    // Its own sleepers until the bearers have to reach under both roads.
    const free=place(l,2.6)
    const [p,q]=[Math.max(a,Math.min(from,free)),Math.min(z,Math.max(from,free))]
    if(q>p)rails(b,p,q,true,0,axis)
    const near=toe-out*4
    heads(b,Math.max(a,Math.min(free,near)),Math.min(z,Math.max(free,near)),axis)
    for(let d=Math.ceil(Math.max(a,Math.min(free,toe))/.625)*.625;d<Math.min(z,Math.max(free,toe));d+=.625){
      const x=axis(d),m=main(d)
      b.box('sleeper',d,(x+m)/2,-.263,Math.abs(x-m)+2.4,.23,.24,0x6d5a49)
    }
    if(toe>=a&&toe<z)junction(b,toe,from,main,axis)
    if(!stub)continue
    const inside=(d:number)=>d>=a&&d<z
    if(inside(stub.from))junction(b,stub.from,stub.end,axis,stub.axis)
    // Rails of the stub, once it is clear of the curve.
    const clear=stub.from+out*4
    heads(b,Math.max(a,Math.min(clear,stub.end)),Math.min(z,Math.max(clear,stub.end)),stub.axis)
    for(let d=Math.ceil(Math.max(a,Math.min(clear,stub.end))/.625)*.625;d<Math.min(z,Math.max(clear,stub.end));d+=.625){
      const x=stub.axis(d),y=axis(d),wide=Math.abs(x-y)<2.6
      b.box('sleeper',d,wide?(x+y)/2:x,-.263,2.4+(wide?Math.abs(x-y):0),.23,.24,0x6d5a49)
    }
    if(!inside(stub.end))continue
    // Striped boards on a braced frame, and the end wall behind them.
    const d=stub.end-out*.9,x=stub.axis(d)
    for(const s of [-.75,.75]){
      b.box('steel',d,x+s,.42,.14,1.2,.16,0x6b6d6c)
      b.rod('steel',b.coord(d,x+s,.95),b.coord(d-out*1.3,x+s,-.12),.05,0x6b6d6c)
    }
    b.box('paint',d-out*.12,x,.9,2.5,.62,.07,0xe2a634)
    for(let i=0;i<7;i++){
      // Slanted bars, kept inside the edges of the board.
      const q=x-1.05+i*.35,o=d-out*.16
      b.quad('paint',b.coord(o,q-.17,.6),b.coord(o,q-.01,.6),b.coord(o,q+.17,1.2),b.coord(o,q+.01,1.2),0x24221f)
    }
    b.pole('light',d-out*.18,x,1.36,.09,.07,0xff3a30)
    const inner=main(stub.end)+(c.dir<0?-1:1)*2.94,far=stub.axis(stub.end)+(c.dir<0?-1:1)*3.4
    b.box('cement',stub.end+out*.2,(inner+far)/2,3.1,Math.abs(far-inner),7.2,.4,0x8a8881)
  }
}

/** The third road through the station. Where no points are laid beyond the
 * platforms its bore ends in the dark. */
export function loopRoad(b:Batch,st:Platform,plan:LoopPlan,a:number,z:number,roof:number,rails:Rails){
  const axis=()=>plan.road,c=b.course
  rails(b,a,z,true,0,axis)
  for(const [start,end,far] of [[a-46,a,a-46],[z,z+46,z+46]]){
    const out=far<st.d?-1:1
    if(loopLeads(c).some(l=>l.out===out&&Math.abs(l.from-st.d-out*(st.half+3))<.1&&c.nearest(l.from)===st))continue
    // Plain rails without the hangers, which are cut to the main bores.
    for(const x of [-.75,.75]){
      b.sweep('grime',start,end,[[x-.06,-.15],[x-.03,-.013],[x+.03,-.013],[x+.06,-.15]],0x724c36,.65,2.2,axis)
      b.sweep('chrome',start,end,[[x-.033,-.013],[x-.03,0],[x+.03,0],[x+.033,-.013]],0xd7c9b5,1,2,axis)
    }
    b.sweep('cement',start,end,[[-open,-.41],[-open,5.1],[open,5.1],[open,-.41]],0x8d8a83,4.8,1.5,axis,
      d=>.5*(1-.8*Math.abs(d-(far===start?end:start))/46))
    b.sweep('bed',start,end,[[-open,-.4],[open,-.4]],0x454648,3,1.5,axis)
    const p=(x:number,y:number)=>b.coord(far,plan.road+x*(far===start?1:-1),y)
    b.quad('rubber',p(-open,-.41),p(open,-.41),p(open,5.1),p(-open,5.1),0x0b0c0d)
    // Head wall above the portal, up to the slab of the track box.
    const d=far===start?end:start
    if(roof>5.1)b.box('cement',d,plan.road,(roof+5.1)/2,2*open,roof-5.1,.24,0x878580)
  }
}
