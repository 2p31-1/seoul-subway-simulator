import type {Platform} from '../../course.ts'
import {type Batch,HALF} from '../geometry.ts'
import type {Apron} from '../openStation.ts'
import type {signs} from '../signs.ts'
import {guide,machine,screen,tidy} from './line2-elevated.ts'
import {finish,repeats} from './line2-finish.ts'

type Signs=ReturnType<typeof signs>
const white=0xe9e8e3,dark=0x2a2826,brick=0xe4d0b2

// Hanyang University. A white panel ceiling hangs over both platforms and
// beige brick covers the walls. Only the road side has windows.
// x(u) runs inwards from the wall. See docs/seoul-elevated-platforms.md.
export function campusPlatforms(b:Batch,st:Platform,aprons:Apron[],labels:Signs,f:number,access:number){
  const a=st.d-st.half,z=st.d+st.half,c=f+3.02,pitch=5
  const tile=finish(b.kit,'brick'),panel=finish(b.kit,'panels')
  const from=access-6.2,to=access+7
  for(const {left,right,fence:s} of aprons){
    const wall=s<0?left:right,w=right-left,mid=w/2,front=w-.12
    const x=(u:number)=>wall-s*u
    const road=s*b.course.dir<0
    const face=(p:number,q:number,low:number,high:number)=>
      b.sweep(tile,p,q,[[x(.16),low],[x(.16),high]],brick,repeats.brick)
    b.sweep('rubber',a,z,[[x(.18),f],[x(.18),f+.1]],dark)
    if(road){
      face(a,z,f+.1,f+1.04);face(a,z,f+2.18,c)
      b.sweep('base',a,z,[[x(.18),f+1.02],[x(.18),f+1.07],[x(0),f+1.07]],0x3b3733)
      b.sweep('base',a,z,[[x(.18),f+2.2],[x(.18),f+2.13],[x(0),f+2.13]],0x3b3733)
      b.sweep('base',a,z,[[x(.09),f+1.5],[x(.09),f+1.57]],0x3b3733)
    }else face(a,z,f+.1,c)
    // The ceiling opens over the flight that climbs to the ticket hall.
    const ceiling=(p:number,q:number,l:number,r:number)=>
      b.sweep(panel,p,q,[[x(l),c],[x(r),c]],white,repeats.panels)
    ceiling(a,from,.1,front);ceiling(to,z,.1,front)
    ceiling(from,to,.1,mid-1.17);ceiling(from,to,mid+1.17,front)
    for(const u of [mid-1.17,mid+1.17])b.sweep('base',from,to,[[x(u),c],[x(u),6.57]],0xdcdad2)
    b.box('base',from,x(mid),(c+6.57)/2,2.34,6.57-c,.08,0xdcdad2)
    b.sweep('base',a,z,[[x(front),c],[x(front),c+.42]],0x53534f)
    // Brick cheeks under the flight, cut off by the ceiling.
    const base=st.d-7.8,slope=(7.62-f)/14.4,knee=base+(c-f)/slope,end=base+14.4
    for(const u of [mid-1.13,mid+1.13]){
      const p=(d:number,y:number)=>b.coord(d,x(u),y)
      b.quad(tile,p(base,f),p(base,f+.02),p(knee,c),p(knee,f),brick,repeats.brick)
      b.quad(tile,p(knee,f),p(knee,c),p(end,c),p(end,f),brick,repeats.brick)
    }
    b.box('base',end+.05,x(mid),(f+c)/2,2.34,c-f,.1,0xd8c7a8)
    const n=Math.round((z-a)/pitch)
    for(let i=0;i<=n;i++){
      const d=a+i*pitch,near=Math.abs(d-access)
      if(road){
        // Stone pilasters divide the windows of the road side.
        b.box('base',d,x(.2),(f+c)/2,.16,c-f,.62,0xdad8d1)
        b.box('rubber',d,x(.21),f+.06,.16,.12,.64,dark)
      }
      if(near>11&&near<48&&i%2===0){
        b.pole('paint',d,x(1.55),(f+c)/2,.41,c-f,0xccd8d6)
        for(const y of [.75,1.5,2.25])b.pole('steel',d,x(1.55),f+y,.413,.012,0x9ba5a3)
        b.pole('chrome',d,x(1.55),f+.08,.425,.16,0xb9bcb8)
        b.face('shadow',d,x(1.55),f+.03,1.7,1.7,0,0xffffff,-HALF)
      }
      if(i===n)continue
      const m=d+pitch/2,clear=Math.abs(m-access)>9
      if(road)for(let j=1;j<4;j++)b.box('base',d+j*pitch/4,x(.1),f+1.6,.1,1.08,j===2?.1:.07,0x3b3733)
      for(const u of [1.25,mid+1.55]){
        b.box('lamp',m+(u<2?0:pitch/2),x(u),c-.012,.28,.03,1.16,0xeef3f4)
        b.box('steel',m+(u<2?0:pitch/2),x(u),c-.006,.34,.016,1.24,0xc5c6c2)
      }
      if(!clear)continue
      if(i%4===1)nameWall(b,labels,m,x,s,f,s!==st.side)
      else if(i%8===2)screen(b,labels,m,x,()=>c,f-.12,s)
      else if(i%8===6)guide(b,labels,m,x,()=>c,f-.12)
      else if(i%8===3)tidy(b,m,u=>x(u+.08),f)
      else if(i%8===7)machine(b,m,u=>x(u+.1),f)
    }
  }
}

function nameWall(b:Batch,labels:Signs,d:number,x:(u:number)=>number,s:number,f:number,far:boolean){
  const width=labels.plaque?.width??3.4,height=labels.plaque?.height??.68
  b.box('paint',d,x(.21),f+1.62,.05,.2,width+.04,0x1d6f46)
  b.face(labels.nameFor(far),d,x(.245),f+1.62,width,height,-s*HALF)
  // Flat white bench in a dark frame whose ends rise into armrests.
  b.box('base',d,x(.52),f+.45,.42,.06,1.84,0xd9dadc)
  b.box('rubber',d,x(.52),f+.41,.46,.04,1.9,dark)
  for(const k of [-1,1]){
    for(const u of [.3,.74])b.box('rubber',d+k*.95,x(u),f+.32,.05,.64,.055,dark)
    b.box('rubber',d+k*.95,x(.52),f+.64,.49,.045,.06,dark)
  }
  b.face('shadow',d,x(.55),f+.026,1.1,2.3,0,0xffffff,-HALF)
}
