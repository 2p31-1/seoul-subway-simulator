import type {Course,Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {hallLook} from './over-halls.ts'

// Where the concourse crosses the platforms the canopy gives way to its slab
// on stout piers. Haengsin (photographs 29995, 18815 and 26583) and Baengma
// (353) have a ribbed ceiling, Deokso (18819) and Donong (25606) a flat white
// one, and Goksan (393) bare concrete. The lengths are estimates.
type Croft={reach:number,flat?:number,pier:number,size:number,row:number,round?:boolean,band?:number,dark?:number,/** Pitch of small closed coffers of pressed metal. */cell?:number}
const tiled:Croft={reach:21,pier:0xd8d0c2,size:.9,row:1.75}
const crofts:Record<string,Croft>={
  K320:tiled,
  K324:{reach:23,pier:0xd9d8d0,size:1.04,row:0,round:true,cell:.6},
  K126:{reach:25,flat:0xd9d5ca,pier:0xeceded,size:.86,row:0,round:true,band:0x2f5f86},
  K124:{reach:24,flat:0xdedcd2,pier:0xe6e3d8,size:.9,row:0},
  // Two piers stand either side of the escalators (5774).
  K323:{reach:14,flat:0x9d978c,pier:0xdcdad2,size:.78,row:1.62}
}
const croft=(c:Course,st:Platform)=>/^Kc/.test(c.line.code)?crofts[st.stop.code]:undefined
export const undercroft=(c:Course,st:Platform)=>croft(c,st)?.reach??0
const under=5.02,deck=6.46,joint=0xb9b1a4

export function croftBay(b:Batch,st:Platform,from:number,to:number,left:number,right:number,f:number){
  const {flat,pier,size,row,round,band,dark,cell}=croft(b.course,st)??tiled
  const mid=(left+right)/2,w=(right-left)/2+.5
  b.sweep('base',from,to,[[mid+w,under+.42,1.2],[mid-w,under+.42,1.2]],dark??0x9b968c,2)
  b.sweep('base',from,to,[[mid-w,under],[mid-w,deck],[mid+w,deck],[mid+w,under]],0xb8b3a8,2)
  if(cell){
    // Shallow trays between thin ribs (353). The pitch is read off the slabs
    // of the floor below.
    b.sweep('base',from,to,[[mid+w,under+.13,1.3],[mid-w,under+.13,1.3]],0xb2b1aa,2)
    const count=Math.round(2*w/cell),step=2*w/count,n=Math.round((to-from)/cell),pitch=(to-from)/n
    for(let i=0;i<=count;i++){
      const x=mid-w+i*step
      b.sweep('base',from,to,[[x+.035,under+.13,.8],[x+.035,under,1.2],[x-.035,under,1.2],[x-.035,under+.13,.8]],0xd0cfc8,2)
    }
    for(let i=0;i<=n;i++)b.box('base',from+i*pitch,mid,under+.066,2*w,.128,.07,0xc9c8c1)
  }else if(flat===undefined){
    const ribs=Math.round(2*w/1.5),step=2*w/ribs
    for(let i=0;i<=ribs;i++){
      const x=mid-w+i*step
      b.sweep('base',from,to,[[x-.13,under+.44,.8],[x-.13,under,.9],[x+.13,under,.9],[x+.13,under+.44,.8]].reverse() as [number,number,number][],0xd9d4c8,2)
    }
    const n=Math.round((to-from)/1.5),pitch=(to-from)/n
    for(let i=0;i<=n;i++)b.box('base',from+i*pitch,mid,under+.22,2*w,.44,.26,0xd9d4c8)
  }else{
    b.sweep('base',from,to,[[mid+w,under,1.4],[mid-w,under,1.4]],flat,2)
    for(let x=mid-w+.6;x<mid+w;x+=.6)b.sweep('steel',from,to,[[x+.012,under-.006],[x-.012,under-.006]],0x8d897f,2)
  }
  const piers=Math.max(1,Math.round((to-from)/8))
  for(let i=0;i<piers;i++){
    const d=from+(i+.5)*(to-from)/piers
    // Two rows, clear of the doors, or one along the middle.
    for(const x of row?[mid-row,mid+row]:[mid]){
      const h=under-f
      if(round){
        b.pole('paint',d,x,(under+f)/2,size/2,h,pier)
        b.pole('paint',d,x,f+2.05,size/2+.012,.22,band??pier)
        b.pole('rubber',d,x,f+.09,size/2+.012,.18,0x2e2c2b)
        continue
      }
      b.box('base',d,x,(under+f)/2,size,h,size,pier)
      b.box('rubber',d,x,f+.09,size+.02,.18,size+.02,0x2e2c2b)
      for(let y=f+.75;y<under-.2;y+=.75)b.box('base',d,x,y,size+.006,.012,size+.006,joint)
    }
  }
  const lamps=flat===undefined?[-.62,.62]:[-.72,-.26,.26,.72]
  for(const k of lamps)b.sweep('lamp',from+.3,to-.3,[[mid+k*w-.06,under-.05],[mid+k*w+.06,under-.05]].reverse() as [number,number][],0xfff4de)
}

/** Concourse on either side of the common 14 m bridge, for as long as nobody
 * can enter it (bridge-hall.ts). */
export function croftHall(b:Batch,st:Platform,d:number,left:number,right:number,reach:number){
  const {wall=0xc9c8c1,glass=0x9fb8bd,trim=0xaeb3b3,frame=0xd5d8d6}=hallLook(b.course,st)??{}
  const x=(left+right)/2,span=right-left+2.6,length=reach-7.1
  for(const s of [-1,1]){
    const at=d+s*(7.1+length/2),end=d+s*reach
    b.box('cement',at,x,7.04,span,1.16,length,0x8b8984)
    b.box('base',at,x,11.86,span+.4,.22,length+.3,trim)
    // Glazed long walls and gables over a pale sill.
    for(const k of [-1,1]){
      const q=x+k*(span/2-.25)
      b.box('base',at,q,8.1,.24,.96,length,wall)
      b.box('glass',at,q,10.1,.06,3.1,length,glass)
      const n=Math.round(length/2.3)
      for(let i=0;i<=n;i++)b.box('paint',at+(i/n-.5)*length,q,10.1,.16,3.3,.14,frame)
    }
    b.box('base',end,x,8.1,span-.4,.96,.24,wall)
    b.box('glass',end,x,10.1,span-.5,3.1,.06,glass)
    const n=Math.round(span/2.3)
    for(let i=0;i<=n;i++)b.box('paint',end,x+(i/n-.5)*(span-.5),10.1,.14,3.3,.16,frame)
  }
}
