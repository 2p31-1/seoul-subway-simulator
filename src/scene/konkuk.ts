import type {Course,Platform} from '../course.ts'
import type {Batch} from './geometry.ts'
import {underpassDrop} from './platform-access.ts'

// Line 2's 3F side platforms descend to a 2F concourse. The station
// diagram shows two wider stair halls linked by a narrower passage.
// Longitudinal dimensions are estimates, relative to the platform centre.
export const konkuk=(c:Course,st:Platform)=>c.line.code==='K2'&&st.stop.code==='212'
export const konkukAccess=(st:Platform)=>[st.d-40,st.d+40]
export const hallHalf=74
export const hallBase=-5.12

export function konkukHall(b:Batch,st:Platform,lo:number,hi:number,f:number){
  const mid=(lo+hi)/2,floor=f-underpassDrop,top=-1.36
  const section=(a:number,z:number,inset:number)=>{
    const left=lo+inset,right=hi-inset
    b.sweep('cement',a,z,[[left,top],[left,hallBase],[right,hallBase],[right,top]],0xbab9b3,2)
    b.sweep('granite',a,z,[[left,floor],[right,floor]],0xccccca,2)
    for(const x of [left,right]){
      const side=x<mid?-1:1
      b.sweep('steel',a,z,[[x+side*.03,-2.04],[x+side*.03,-3.85]],0x486068)
      for(let d=a;d<z;d+=1.8)b.box('base',d,x+side*.06,-2.95,.09,1.87,.09,0xbac0bc)
    }
  }
  const a=st.d-hallHalf,z=st.d+hallHalf,inset=3
  section(a,st.d-24,0)
  section(st.d-24,st.d+24,inset)
  section(st.d+24,z,0)
  for(const side of [-1,1]){
    const y=(top+hallBase)/2,h=top-hallBase
    b.box('base',st.d+side*hallHalf,mid,y,hi-lo,h,.15,0xbab9b3)
    for(const x of [lo+inset/2,hi-inset/2])
      b.box('base',st.d+side*24,x,y,inset,h,.15,0xbab9b3)
  }
}
