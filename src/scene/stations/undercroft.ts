import type {Course,Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'

// Where the concourse of Haengsin crosses the platforms the canopy gives way
// to a ribbed slab on square tiled piers (photographs 29995, 18815 and 26583).
// The length is an estimate.
export const undercroft=(c:Course,st:Platform)=>/^Kc/.test(c.line.code)&&st.stop.code==='K320'?21:0
const under=5.02,deck=6.46,tile=0xd8d0c2,joint=0xb9b1a4

export function croftBay(b:Batch,from:number,to:number,left:number,right:number,f:number){
  const mid=(left+right)/2,w=(right-left)/2+.5
  b.sweep('base',from,to,[[mid+w,under+.42,1.2],[mid-w,under+.42,1.2]],0x9b968c,2)
  b.sweep('base',from,to,[[mid-w,under],[mid-w,deck],[mid+w,deck],[mid+w,under]],0xb8b3a8,2)
  const ribs=Math.round(2*w/1.5),step=2*w/ribs
  for(let i=0;i<=ribs;i++){
    const x=mid-w+i*step
    b.sweep('base',from,to,[[x-.13,under+.44,.8],[x-.13,under,.9],[x+.13,under,.9],[x+.13,under+.44,.8]].reverse() as [number,number,number][],0xd9d4c8,2)
  }
  const n=Math.round((to-from)/1.5),pitch=(to-from)/n
  for(let i=0;i<=n;i++)b.box('base',from+i*pitch,mid,under+.22,2*w,.44,.26,0xd9d4c8)
  const piers=Math.max(1,Math.round((to-from)/8))
  for(let i=0;i<piers;i++){
    const d=from+(i+.5)*(to-from)/piers
    // Two rows, clear of the doors.
    for(const x of [mid-1.75,mid+1.75]){
      b.box('base',d,x,(under+f)/2,.9,under-f,.9,tile)
      b.box('rubber',d,x,f+.09,.92,.18,.92,0x2e2c2b)
      for(let y=f+.75;y<under-.2;y+=.75)b.box('base',d,x,y,.906,.012,.906,joint)
    }
  }
  for(const s of [-1,1])b.sweep('lamp',from+.3,to-.3,[[mid+s*w*.62-.06,under-.05],[mid+s*w*.62+.06,under-.05]].reverse() as [number,number][],0xfff4de)
}

/** Concourse on either side of the common 14 m bridge. */
export function croftHall(b:Batch,d:number,left:number,right:number,reach:number){
  const x=(left+right)/2,span=right-left+2.6,length=reach-7.1
  for(const s of [-1,1]){
    const at=d+s*(7.1+length/2),end=d+s*reach
    b.box('cement',at,x,7.04,span,1.16,length,0x8b8984)
    b.box('base',at,x,11.86,span+.4,.22,length+.3,0xaeb3b3)
    // Glazed long walls and gables over a pale sill.
    for(const k of [-1,1]){
      const q=x+k*(span/2-.25)
      b.box('base',at,q,8.1,.24,.96,length,0xc9c8c1)
      b.box('glass',at,q,10.1,.06,3.1,length,0x9fb8bd)
      const n=Math.round(length/2.3)
      for(let i=0;i<=n;i++)b.box('paint',at+(i/n-.5)*length,q,10.1,.16,3.3,.14,0xd5d8d6)
    }
    b.box('base',end,x,8.1,span-.4,.96,.24,0xc9c8c1)
    b.box('glass',end,x,10.1,span-.5,3.1,.06,0x9fb8bd)
    const n=Math.round(span/2.3)
    for(let i=0;i<=n;i++)b.box('paint',end,x+(i/n-.5)*(span-.5),10.1,.14,3.3,.16,0xd5d8d6)
  }
}
