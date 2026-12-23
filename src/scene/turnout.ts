import type {Batch} from './geometry.ts'
import type {Course,Platform} from '../course.ts'

// Projected platform outlines (OSM 627907293/4, 628199122/5 and
// 628199084/7) relative to each formation centre. The 5 m clearance
// at the front of a four-car train at Yeoju is a modelling allowance.
export function platformReach(c:Course,st:Platform,side:number){
  if(st.reach)return Math.max(st.half,st.reach[side*c.dir<0?0:1])
  if(st.stop.code==='K119')return 105
  // OSM 226245427 at Gaehwa. Both spare cars are at the airport end.
  if(c.line.code==='K9'&&st.stop.code==='901'&&side*c.dir>0)return 107.6
  // EverLine halls are about 40 m long for a single 16 m car.
  if(c.line.code==='Kk')return Math.max(st.half,20)
  if(c.line.code!=='Kh'||!st.outside)return st.half
  switch(st.stop.code){
    case 'K415':return Math.max(st.half,69)
    case 'K418':return Math.max(st.half,side*c.dir<0?107.6:72.6)
    case 'K419':return Math.max(st.half,70)
    case 'K420':return Math.max(st.half,side<0?96.3:45)
    default:return Math.max(st.half,72)
  }
}
export function platformEnd(c:Course,st:Platform,side:number){
  return st.d+side*platformReach(c,st,side)
}

// The loop at Gunpo is left of the line, the second road from there to
// Dangjeong on its right. One ends at a turnout midway before the other
// begins. Length of that turnout, or zero where the roads run through.
export function swapLength(c:Course,st:Platform,side:number){
  const next=c.stations[st.index+side],flank=st.siding==='flank'
  if(!st.siding||!st.parallel||!next?.parallel||!next.siding||flank===(next.siding==='flank'))return 0
  return flank?140:240
}

// OSM 405047350 and 405047349 share the same two junctions with the
// inner roads. From the platform centre, Hoegi is west and Sangbong east.
export function turnoutEnd(c:Course,st:Platform,side:number){
  if(swapLength(c,st,side))return st.d+side*(Math.abs(c.stations[st.index+side].d-st.d)/2-20)
  if(st.stop.code==='K119')return st.d+side*(side*c.dir<0?185:239)
  return platformEnd(c,st,side)+side*164
}

// Yeoju's two trains stop at opposite ends of one island. Its stairs
// and covered access stay in the middle when the direction changes.
export function platformAccess(c:Course,st:Platform){
  return c.line.code==='Kh'&&st.stop.code==='K420'?
    (platformEnd(c,st,-1)+platformEnd(c,st,1))/2:st.d
}

export const headWidth=.067
export const railCentre=(gauge:number)=>(gauge+headWidth)/2

// Solve for the visible blade and the crossing along the same easing curve
// used by the centre lines. All offsets are in the local layout frame.
export function switchGeometry(start:number,end:number,delta:(d:number)=>number,gauge:number){
  const sign=Math.sign(delta(end))
  const at=(x:number)=>{
    let a=start,z=end
    for(let i=0;i<24;i++){
      const d=(a+z)/2
      if(delta(d)*sign<x)a=d
      else z=d
    }
    return (a+z)/2
  }
  return {sign,toe:at(.069),crossing:at(2*railCentre(gauge)),dir:Math.sign(end-start)}
}

type Axis=(d:number)=>number
export function switches(b:Batch,a:number,z:number,gap:Axis,siding:Axis){
  const c=b.course
  if(!c.line.code.startsWith('K')||c.line.code==='Kp')return
  const fixed=()=>0
  // Two sections share one single road where a station has no loop.
  for(const road of new Set(c.track.sections?.map(r=>r.single))){
    if(!road)continue
    const [p,q]=road
    if(p>=a&&p<z)junction(b,p,p-122,fixed,gap)
    if(q>=a&&q<z)junction(b,q,q+122,fixed,gap)
  }
  for(const st of c.stations){
    if(!st.siding||st.stop.code==='211')continue
    for(const side of [-1,1]){
      const d=turnoutEnd(c,st,side)
      if(d<a||d>=z||Math.abs(siding(d))>.01)continue
      const end=st.stop.code==='K119'?platformEnd(c,st,side):d-side*(swapLength(c,st,side)||140)
      if(Math.abs(siding(end))<2)continue
      junction(b,d,end,fixed,siding)
      // The road beside or behind an island joins one running road only.
      if(st.siding==='beside'||st.siding==='behind')continue
      junction(b,d,end,gap,x=>gap(x)-siding(x))
      if(st.siding==='middle')junction(b,end,d,siding,x=>gap(x)-siding(x))
    }
  }
}

export function junction(b:Batch,start:number,end:number,main:Axis,branch:Axis){
  const half=railCentre(b.course.line.train.gauge)
  const {sign:s,toe,crossing,dir}=switchGeometry(start,end,d=>branch(d)-main(d),half*2-headWidth)
  const h=(d:number,x:number)=>Math.sin(b.frame(d).roll)*b.course.layoutSign(d)*x
  // The tongue gradually thickens towards the heel. The switch machine
  // and throw rods sit outside/below the two running surfaces.
  const outside=main(toe)-s*(half+.84)
  b.box('cement',toe,outside,-.254,.71,.19,1.38,0x837e75)
  b.box('grime',toe,outside,-.108,.604,.18,1.15,0x46433c)
  b.box('steel',toe,outside,.011,.61,.075,1.18,0x787774)
  for(const shift of [-.47,-.36,.36,.47])b.box('rubber',toe+shift,outside,.053,.585,.023,.034,0x312e29)
  for(const u of [-.16,.16]){
    const d=toe+u,x=main(d)
    b.box('steel',d,x-s*.38,-.102,2*half+.83,.043,.045,0x6c665f)
    for(const k of [-1,1])b.box('grime',d,x+k*half,-.131,.21,.045,.128,0x52483e)
  }
  for(let i=0;i<13;i++){
    const d=toe+dir*(i+.5)*.56,x=main(d)+s*(half-.136-i*.008)
    b.box('grime',d,x,h(d,x-main(d))-.072,.013+i*.0043,.14,.568,0x745944)
    b.box('steel',d,x,h(d,x-main(d))-.008,.012+i*.004,.016,.568,0xababa6)
  }
  const centre=main(crossing)+s*half
  b.box('grime',crossing,centre,-.154,.56,.037,4.8,0x4c3c32)
  for(const side of [-1,1]){
    const route=side===-1?main:branch
    const shift=(d:number)=>route(d)+side*s*(half-.125-.087*Math.max(0,Math.abs(d-crossing)-2.38))
    b.sweep('grime',crossing-3.2,crossing+3.2,[[-.055,-.157],[-.031,-.038],[.031,-.038],[.055,-.157]],0x694637,.8,.25,shift,undefined,true)
    b.sweep('steel',crossing-3.2,crossing+3.2,[[-.032,-.038],[-.032,-.018],[.032,-.018],[.032,-.038]],0xa89987,1,.25,shift,undefined,true)
    for(let j=-3;j<=3;j++){
      const d=crossing+j*.625
      b.box('steel',d,shift(d),-.131,.247,.025,.189,0x634c39)
    }
  }
}
