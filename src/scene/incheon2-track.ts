import type {Course} from '../course.ts'
import {tint,type Batch} from './geometry.ts'
import {gapAt} from './way.ts'

// Incheon Line 2 runs on jointed concrete slabs, on its viaducts and in the
// tunnels, where the same fasteners show in the front views.
// Front views Geomdan Oryu to Wanggil, Geomam to Geombawi and Namdong-gu
// Office to Incheon Grand Park, linked from docs/seoul-elevated-platforms.md:
// jointed plinths under the rails, a white cover over the third rail, a
// raised walk between the roads and a plain low parapet. Sizes are estimates.
export const slabLine=(c:Course)=>c.line.code==='Kb'
const slab=0xe9e5de,cover=0xe9e9e4

// Fixed chainages keep the joints in place over the streamed sections.
function every(a:number,z:number,pitch:number,draw:(d:number)=>void){
  for(let i=Math.ceil(a/pitch-1e-6);i*pitch<z-1e-6;i++)draw(i*pitch)
}

export function slabTrack(b:Batch,a:number,z:number,x0:(d:number)=>number,second:boolean,rail:number,light=1){
  const c=b.course,concrete=tint(slab,light*1.12)
  b.sweep('cement',a,z,[[-1.86,-.41],[1.86,-.41]],tint(0xb5aea1,light),2.4,3,x0)
  b.sweep('cement',a,z,[[-1.13,-.41,.55],[-1.1,-.17,.92],[-.5,-.165],[.5,-.165],[1.1,-.17,.92],[1.13,-.41,.55]],concrete,2.4,2.5,x0)
  every(a,z,5.2,d=>b.box('rubber',d,x0(d),-.166,2.2,.012,.05,0x4b463d))
  every(a,z,.65,d=>{
    for(const s of [-1,1])b.box('steel',d,x0(d)+s*rail,-.15,.38,.034,.17,tint(0x5b4030,light))
  })
  // Between stations the conductor lies on the parapet side. Along the
  // platforms it changes to the side away from the doors.
  const st=c.nearest((a+z)/2),near=second?1:-1
  const runs:[number,number,number][]=[]
  const lo=st.d-st.half-7,hi=st.d+st.half+7
  for(const [u,v,s] of [[a,Math.min(z,lo),near],[Math.max(a,lo),Math.min(z,hi),-near],[Math.max(a,hi),z,near]])if(v-u>.05)runs.push([u,v,s])
  for(const [u,v,s] of runs){
    const x=s*1.36
    b.sweep('steel',u,v,[[x-.045,-.06],[x-.045,.03],[x+.045,.03],[x+.045,-.06]],0x7d7468,1,2.5,x0)
    b.sweep('base',u,v,[[x-.075,-.02],[x-.085,.1],[x-.05,.135],[x+.05,.135],[x+.085,.1],[x+.075,-.02]],tint(cover,light),1,2.5,x0)
    every(u,v,3.9,d=>b.box('base',d,x0(d)+x,-.23,.16,.36,.12,0xb9b4a8))
  }
}

/** Between the tunnel mouths of Dokjeong and Asiad Main Stadium the walk
 * stands on piers level with the car floor, one long handrail follows its edge
 * beside the road towards Geomdan Oryu, and a pipe tops the parapets. Front
 * views D0nF5q4J4-s 750-1000 s and CzhLxpfevx8 768-876 s. The rail gauge in
 * the pictures gave the heights; the ends are read from the running time. */
export function onPiers(c:Course,d:number){
  const at=(code:string)=>c.stations.find(s=>s.stop.code===code)
  const from=at('I206'),to=at('I208')
  return !!from&&!!to&&(d-from.d)*c.dir>1200&&(d-to.d)*c.dir<490
}
const pale=0xb9bdbd

/** The walk of the other viaducts: a slab at knee height on splayed
 * brackets, with ladder-like loop rails along its middle. Front views
 * D0nF5q4J4-s 111-231 s and 2928-3045 s; the pitch is read from the
 * perspective of the rails, about 3 m. */
function bracketWalk(b:Batch,u:number,v:number,mid:(d:number)=>number){
  b.sweep('cement',u,v,[[-.5,.29,.5],[-.5,.42,.95],[.5,.42],[.5,.29,.5],[-.5,.29,.5]],tint(slab,1.12),2.4,2.5,mid)
  every(u,v,2.6,d=>{
    b.box('cement',d,mid(d),.2,.96,.18,.22,tint(slab,1))
    b.box('cement',d,mid(d),-.16,.5,.56,.2,tint(slab,.92))
  })
  every(u,v,3.25,d=>{
    const x=mid(d)
    for(const k of [-1,1])b.box('steel',d,x+k*.2,.98,.05,1.14,.05,pale)
    for(const y of [1.54,.8,.6])b.box('steel',d,x,y,.42,.05,.05,pale)
    b.box('steel',d,x,.43,.5,.02,.12,pale)
  })
}

/** Raised walk with loop handrails, where the two roads run side by side. */
export function centreWalk(b:Batch,a:number,z:number,light=1){
  const c=b.course,wide=(d:number)=>{const g=Math.abs(gapAt(c,d));return g>3.7&&g<4.4}
  if(!wide(a)||!wide(z)||!wide((a+z)/2))return
  const mid=(d:number)=>gapAt(c,d)/2,st=c.nearest((a+z)/2)
  const lo=st.d-st.half-7,hi=st.d+st.half+7
  for(const [u,v] of [[a,Math.min(z,lo)],[Math.max(a,hi),z]]){
    if(v-u<1)continue
    if(onPiers(c,(u+v)/2)){
      b.sweep('cement',u,v,[[-.3,.43,.5],[-.3,.75,.9],[.3,.75],[.3,.43,.5],[-.3,.43,.5]],tint(slab,light),2.4,2.5,mid)
      every(u,v,2.6,d=>b.box('cement',d,mid(d),.01,.3,.86,.34,tint(slab,light*.8)))
      const edge=(d:number)=>mid(d)+c.dir*Math.sign(gapAt(c,d))*.26
      every(u,v,2.6,d=>b.pole('steel',d,edge(d),1.32,.024,1.14,pale))
      for(const y of [1.12,1.5,1.88])b.sweep('steel',u,v,[[-.022,y],[0,y+.022],[.022,y],[0,y-.022],[-.022,y]],pale,1,2.5,edge)
      continue
    }
    if(light===1){
      const d=(u+v)/2
      // The open cut has a flat fill between the roads and no walk.
      if(c.surfaceLevel(d)-c.frame(d).y>-.8)continue
      bracketWalk(b,u,v,mid)
      continue
    }
    b.sweep('cement',u,v,[[-.36,-.41,.6],[-.36,-.03],[.36,-.03],[.36,-.41,.6]],tint(slab,light),2.4,2.5,mid)
    every(u,v,7.8,d=>{
      if(d-.4<u||d+.4>v)return
      for(const k of [-1,1])b.pole('steel',d+k*.3,mid(d),.48,.024,1.02,0xb9bdbd)
      b.pipe('steel',d-.3,d+.3,mid(d),.99,.024,0xb9bdbd)
      b.pipe('steel',d-.3,d+.3,mid(d),.52,.018,0xb9bdbd)
    })
  }
}

export function slabParapet(b:Batch,a:number,z:number,side:number,x0:(d:number)=>number){
  const x=side*2.48
  b.sweep('cement',a,z,[[x,-.41,.7],[x,.46],[x-side*.05,.48],[x-side*.05,.6],[x+side*.3,.6],[x+side*.3,.46],[x+side*.24,.44],[x+side*.24,-1.2]],tint(0xece9e5,1.12),2.2,2.5,x0)
  if(onPiers(b.course,(a+z)/2)){
    const r=.085,o=x+side*.12,ring=[0,1,2,3,4,5,6].map(i=>[o-side*r*Math.cos(Math.PI*i/6),.67+r*Math.sin(Math.PI*i/6)] as [number,number])
    b.sweep('steel',a,z,[[o-side*r*.6,.6],...ring,[o+side*r*.6,.6]],0xc3c1ba,1,2.5,x0)
  }
  every(a,z,5.2,d=>b.box('rubber',d,x0(d)+x+side*.12,.05,.27,1.12,.025,0x7a7468))
}
