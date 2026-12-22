import type {Batch} from '../geometry.ts'
import {HALF} from '../geometry.ts'

// Fittings shared by all thirteen stations of the Ui-Sinseol Line, opened
// together in 2017. Hwagye, Samyang Sageori and April 19th National Cemetery
// photographs are listed in docs/seoul-station-survey.md. Sizes are read off
// the screen doors.

/** Charcoal fascia between the door heads and the ceiling, leaning out over
 * the queue. `s` points from the track to the platform. */
export function uiFascia(b:Batch,a:number,z:number,x:number,s:number,low:number,high:number){
  if(high<low+.1)return
  const near=x+s*.122,far=x+s*.44,back=x-s*.12
  b.sweep('base',a,z,[[back,low],[back,high]],0x3f4549,1.4,3.2)
  b.sweep('base',a,z,[[near,low-.01,.95],[far,high,1.35]],0x50585d,1.4,3.2)
  for(let d=a+1.45;d<z;d+=2.9)
    b.sweep('base',d-.006,d+.006,[[near+s*.003,low-.012],[far+s*.003,high-.002]],0x2b2f32)
}

/** Teal glass balustrade over a pale stringer beside the stairs. */
export function uiRail(b:Batch,d:number,e:number,x:number,f:number,y:number){
  b.rod('base',b.coord(d,x,f-.02),b.coord(e,x,y-.02),.17,0xc9cac8,.056)
  b.rod('dangsan-skylight',b.coord(d,x,f+.62),b.coord(e,x,y+.62),.42,0x74b7a5,.02)
  const n=Math.ceil((e-d)/1.15)
  for(let i=0;i<=n;i++){
    const t=i/n
    b.box('steel',d+(e-d)*t,x,f+(y-f)*t+.5,.034,1,.045,0xb9bebf)
  }
}

/** Timber slab between two charcoal end panels, with two low arm rests. */
export function uiBench(b:Batch,d:number,x:number,f:number,wood=0xa5673f){
  b.box('paint',d,x,f+.425,.46,.09,1.8,wood)
  for(const o of [-1,1]){
    b.box('base',d+o*.85,x,f+.19,.46,.38,.1,0x44484b)
    for(const q of [-.15,.15])b.box('steel',d+o*.3,x+q,f+.495,.022,.06,.03,0xc3c7c8)
    b.box('steel',d+o*.3,x,f+.53,.32,.022,.03,0xc3c7c8)
  }
  b.face('shadow',d,x,f+.03,1.3,3,0,0xffffff,-HALF)
}
