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

/** Granite flight against the side wall (photographs 7188, 7213, 21429). The
 * track side has clear glass whose cut edges look green, the wall a plain
 * handrail. A charcoal post with a yellow field marks the way out. `s` points
 * from the wall to the track. They end at the ceiling `y`, or `more` treads on. */
export function uiStairs(b:Batch,d:number,wall:number,f:number,ceiling:number,s=1,more=0){
  const low=Math.ceil((ceiling-f)/.157),count=low+more,width=2,x=wall+s*(.06+width/2),e=d+count*.292
  const y=more?f+count*.157:ceiling
  for(let j=0;j<count;j++){
    const h=(j+1)*.157
    b.box('base',d+j*.292,x,f+h/2,width,h,.294,0x9f9e9b)
    b.box('base',d+j*.292-.13,x,f+h-.012,width+.004,.03,.05,0xb7b6b2)
  }
  b.sweep('bumps',d-.95,d-.35,[[x-width/2,f+.017],[x+width/2,f+.017]],0xf4e2b4,.3,2)
  const rail=wall+s*(.08+width)
  b.rod('base',b.coord(d,rail,f-.02),b.coord(e,rail,y-.02),.17,0xc9cac8,.056)
  b.rod('glass',b.coord(d,rail,f+.62),b.coord(e,rail,y+.62),.62,0xd9ebe4,.02)
  b.rod('paint',b.coord(d,rail,f+.945),b.coord(e,rail,y+.945),.022,0x8fc4ae,.024)
  const n=Math.ceil((e-d)/1.15)
  for(let i=0;i<=n;i++){
    const t=i/n
    b.box('steel',d+(e-d)*t,rail,f+(y-f)*t+.5,.034,1,.045,0xb9bebf)
  }
  for(const q of [rail-s*.09,wall+s*.1])b.rod('steel',b.coord(d-.2,q,f+.86),b.coord(e,q,y+.95),.045,0xd3d6d7)
  // The post stands clear of the lane beside the rail.
  const post=rail-s*.02,at=d-.42
  b.box('base',at,post,f+.95,.17,1.9,.17,0x33363a)
  b.face('ui-exit',at-.088,post,f+1.3,.165,.8,0)
  b.face('ui-exit',at+.088,post,f+1.3,.165,.8,Math.PI)
  b.face('ui-exit',at,post+s*.088,f+1.3,.165,.8,s*HALF)
  b.face('ui-way',d-1.5,wall+s*.02,f+1.45,.82,2.5,s*HALF)
}

/** Ceiling lamps (photographs 962, 408, 964, 1004). Twin tubes run beside the
 * doors. Behind them short tubes lie across the walk, or square panels at
 * Sungshin Women's University (30050). `gap` is the stretch over the stairs. */
export function uiLamps(b:Batch,a:number,z:number,first:number,x:number,y:number,doors:boolean,square:boolean,gap?:number[]){
  if(doors){
    // Where the ceiling is open the row goes on under the hall (ui-atrium.ts).
    for(const [u,v] of gap?[[a,gap[0]],[gap[1],z]]:[[a,z]])
      b.sweep('steel',u,v,[[x-.27,y-.03],[x-.27,y+.091],[x+.27,y+.091],[x+.27,y-.03]],0x9a9fa1)
    for(const q of [-.17,.17])for(let d=first;d<z-1.16;d+=2.8)if(!gap||d+1.38<gap[0]||d-1.38>gap[1])b.box('lamp',d,x+q,y,.115,.072,2.76,0xe4eeff)
    return
  }
  const w=square?.6:1.2,l=square?.6:.16
  for(let d=first+.7;d<z-1;d+=4.2){
    if(gap&&d>gap[0]&&d<gap[1])continue
    b.box('steel',d,x,y+.1,w+.06,.12,l+.06,0xb9bdbe)
    b.box('lamp',d,x,y+.036,w,.034,l,0xe8f0ff)
  }
  if(square)return
  // Square louvres in the panels between the short lamps, one for every other
  // gap (965, 964). The ceiling lies .26 m above the row.
  for(let d=first+2.8;d<z-1;d+=8.4){
    if(gap&&d>gap[0]-.4&&d<gap[1]+.4)continue
    b.box('base',d,x,y+.243,.6,.03,.6,0xd3d5d4)
    for(let i=-2;i<=2;i++)b.box('rubber',d+i*.1,x,y+.227,.46,.004,.045,0x55595b)
  }
}

/** Off-white fire cabinet let into the side wall (photograph 965): bell and
 * call button above, a plain door with a dark pull below. */
export function uiHydrant(b:Batch,d:number,wall:number,f:number){
  const x=wall+.05,front=x+.052
  b.box('base',d,x,f+.84,.1,1.42,1.3,0xdeddd6)
  b.box('base',d,front,f+1.02,.004,.012,1.24,0x8b8c88)
  b.box('base',d+.5,front+.004,f+.62,.016,.2,.05,0x3d4244)
  b.box('paint',d-.3,front+.012,f+1.29,.03,.17,.17,0xb5281f)
  b.box('paint',d,front+.008,f+1.31,.02,.075,.13,0xc23a2c)
  b.box('base',d+.42,front+.006,f+1.29,.014,.2,.13,0x33383b)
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
