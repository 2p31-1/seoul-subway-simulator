import {clamp} from '../lines.ts'
import type {Course,Platform} from '../course.ts'
import type {Batch} from './geometry.ts'
import type {Apron} from './openStation.ts'

type Rails=(b:Batch,a:number,z:number,second:boolean,siding:number,axis:(d:number)=>number)=>void
export type LoopPlan={aprons:Apron[];wall:number;farWall:number;road:number;side:-1|1}

// Sinnonhyeon and VHS Medical Center: two through tracks between a side
// platform and an island whose outer face serves a third track, on the side
// of the trains to Gaehwa. OSM ways around stop_positions 925 and 938, the
// signature PRRPS / PLXPL in the track diagrams, photos 28940 and 39124.
// The island width is an estimate from the photographs.
const island=9,open=2.48
/** Local track frame: the player's road at zero, the other one at `gap`. */
export function loopPlan(c:Course,st:Platform,gap:number):LoopPlan|undefined{
  if(!c.line.code.startsWith('K9')||st.stop.code!=='925'&&st.stop.code!=='938')return
  const e=st.edge,side=clamp(st.width||5.3,4.1,7.7),reach=e+island+e
  return c.dir<0
    ?{aprons:[{left:-e-island,right:-e,fence:0},{left:gap+e,right:gap+e+side,fence:1}],
      wall:-reach-open,farWall:gap+e+side,road:-reach,side:-1}
    :{aprons:[{left:-e-side,right:-e,fence:-1},{left:gap+e,right:gap+e+island,fence:0}],
      wall:-e-side,farWall:gap+reach+open,road:gap+reach,side:1}
}

/** The third road runs through the station and a short way into its own
 * tunnel. The turnouts beyond are not modelled; the bore ends in the dark. */
export function loopRoad(b:Batch,plan:LoopPlan,a:number,z:number,roof:number,rails:Rails){
  const axis=()=>plan.road
  rails(b,a,z,true,0,axis)
  for(const [start,end,far] of [[a-46,a,a-46],[z,z+46,z+46]]){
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
