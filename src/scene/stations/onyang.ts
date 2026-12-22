import {PI,type Batch} from '../geometry.ts'
import {timberSeat} from './gyeongin.ts'

// Onyangoncheon has four platforms. Line 1 stops between the inner two. The
// outer two, for the Janghang line, lie against the glazed walls (#37330,
// #33419). Their width is an estimate, the height is that of Korean low
// platforms.
export const onyangWidth=5.6
const height=.5
export function onyangSides(b:Batch,a:number,z:number,left:number,right:number){
  const s0=a+6,s1=z-6
  for(const s of [-1,1]){
    const wall=s<0?left:right,rim=wall-s*onyangWidth,m=(wall+rim)/2
    const line=(p:number,q:number)=>s<0?[[p,height+.014],[q,height+.014]]:[[q,height+.014],[p,height+.014]]
    b.sweep('cement',s0,s1,s<0?[[wall,height-.02],[rim,height-.02],[rim,-.9]]:[[rim,-.9],[rim,height-.02],[wall,height-.02]],0x9a958b,2)
    b.sweep('paving-open',s0,s1,s<0?[[wall,height],[rim,height]]:[[rim,height],[wall,height]],0x9b9791,2.1)
    b.sweep('paint',s0,s1,line(rim+s*.1,rim+s*.02) as [number,number][],0xe2ded2)
    b.sweep('bumps',s0,s1,line(rim+s*1.1,rim+s*.8) as [number,number][],0xffffff,.6)
    for(const d of [s0,s1])b.box('cement',d,m,height/2-.45,onyangWidth,height+.9,.16,0x8b8781)
    const n=Math.floor((s1-s0)/24)
    for(let i=0;i<n;i++)timberSeat(b,s0+(i+.5)*(s1-s0)/n,wall-s*1,height,0x9a6a3e)
    // Glazed waiting room with a blue head (#37330).
    const d=(a+z)/2+34,w=2.3,x=wall-s*(w/2+.35),top=height+2.5
    for(const o of [-1,1]){
      b.box('glass',d+o*3.4,x,(height+top)/2,w,2.5,.05,0x4f9c93)
      b.box('steel',d+o*3.4,x-s*w/2,(height+top)/2,.1,2.5,.1,0x9aa3a6)
    }
    b.box('glass',d,x-s*w/2,(height+top)/2,.05,2.5,6.8,0x4f9c93)
    for(const o of [-1.1,1.1])b.box('steel',d+o,x-s*w/2,(height+top)/2,.09,2.5,.08,0x9aa3a6)
    b.box('paint',d,x,top+.22,w+.1,.44,7,0x24548f)
    b.face('shadow',d,x-s*.4,height+.02,2.6,7.2,0,0xffffff,-PI/2)
  }
}
