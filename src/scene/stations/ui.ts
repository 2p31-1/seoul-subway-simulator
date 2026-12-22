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

/** A flat yellow strip behind the studs: pairs of arrows lead in from both
 * ends and three point out of the doorway, above the guide blocks. */
export function uiMarks(b:Batch,positions:number[],edge:number,s:number,f:number,width:number){
  const near=edge+s*.765,far=edge+s*1.065,h=f+.017,half=width/2+.32
  for(const d of positions){
    b.sweep('paint',d-half,d+half,[[near,h],[far,h]],0xe3a52b,1,2)
    b.sweep('bumps',d-.15,d+.15,[[far,h],[far+s*.9,h]],0xf4e2b4,.3,2)
    const arrow=(at:number,along:number,away:number)=>{
      // Unit heading in the strip, then its normal.
      const n=Math.hypot(along,away),u=along/n,v=away/n,x=(near+far)/2
      const p=(q:number,r:number)=>b.coord(at+u*q-v*r,x+s*(v*q+u*r),h+.004)
      b.quad('base',p(-.09,-.014),p(-.09,.014),p(.05,.014),p(.05,-.014),0x242322)
      b.quad('base',p(.02,-.05),p(.02,.05),p(.09,.004),p(.09,-.004),0x242322)
    }
    for(const o of [-1,1])for(const k of [.12,.34])arrow(d+o*(half-k),-o,-.75)
    for(const k of [-.22,0,.22])arrow(d+k,0,1)
  }
}
