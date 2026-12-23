import type {Platform} from '../../course.ts'
import {type Batch,type ProfilePoint,HALF} from '../geometry.ts'
import {gapAt} from '../way.ts'
import {board} from '../gyeongwon-station.ts'

type Apron={left:number,right:number}
export const hannamStation=(route:string,id:string)=>route==='Kc'&&id==='K113'

// Two lean-to roofs rise from the glazed outside walls and stop short of
// each other, leaving a strip of sky over the tracks. Cross ribs tie the two
// ridges together and carry the contact line. Read from the platform photos
// of October 2019 and January 2022 and the street view across Seobinggo-ro
// (docs/seoul-station-survey.md). Heights above the rail are estimates.
const slit=1.9,ridge=7.35,knee=5.5
const slope=(r:number,q:number)=>ridge-(ridge-knee)*(q-slit)/(r-.9-slit)
export const hannamHanger=7.24
export const hannamInset=3.35

export function hannamShed(b:Batch,st:Platform,aprons:Apron[],a:number,z:number,f:number,paint:number,ceiling:number){
  const c=b.course,gap=gapAt(c,st.d),centre=(d:number)=>gapAt(c,d)/2
  const bays=Math.ceil((z-a)/7.3),pitch=(z-a)/bays
  for(const {left,right} of aprons){
    const mid=(left+right)/2,s=mid>gap/2?1:-1
    const r=Math.abs((s>0?right:left)-gap/2),post=Math.abs(mid-gap/2)
    const skin:ProfilePoint[]=[[s*slit,ridge],[s*(r-.9),knee],[s*(r-.25),5.2],[s*(r+.1),4.8],[s*(r+.14),3.98]]
    b.sweep('base',a,z,skin,0xc6cbca,2,3.2,centre)
    b.sweep('base',a,z,skin.map(([x,y])=>[x-s*.03,y-.07] as ProfilePoint),ceiling,2,3.2,centre)
    // Ridge trim, purlins and the gutter over the windows.
    b.sweep('paint',a,z,[[s*slit,ridge+.05],[s*slit,ridge-.27],[s*(slit+.09),ridge-.27]],paint,1,3.2,centre)
    for(let i=1;i<5;i++){
      const q=slit+(r-.9-slit)*i/5,y=slope(r,q)-.08
      b.sweep('paint',a,z,[[s*q-.04,y],[s*q-.04,y-.11],[s*q+.04,y-.11],[s*q+.04,y]],paint,1,3.2,centre)
    }
    b.sweep('steel',a,z,[[s*(r+.15),4.07],[s*(r+.29),4.07],[s*(r+.29),3.93],[s*(r+.15),3.93]],0x9ca3a5,1,3.2,centre)
    for(let i=0;i<=bays;i++){
      // Keep the frames in line with the row of columns, plus one at each gable.
      const d=i===bays?a+.16:a+(i+.5)*pitch,x=centre(d),at=(q:number,y:number)=>b.coord(d,x+s*q,y)
      b.rod('paint',at(slit,ridge-.27),at(r-.86,knee-.23),.13,paint,.15)
      b.rod('paint',at(r-.86,knee-.23),at(r-.08,4.68),.1,paint,.15)
      if(i===bays)continue
      b.box('paint',d,x+s*(post+r-.05)/2,4.58,r-post-.05,.17,.13,paint)
      b.box('paint',d,x+s*post,(5.4+slope(r,post)-.15)/2,.3,slope(r,post)-5.55,.3,paint)
      if(s>0)b.box('paint',d,x,ridge-.17,2*slit,.22,.15,paint)
    }
    b.rod('paint',b.coord(z-.16,centre(z)+s*slit,ridge-.27),b.coord(z-.16,centre(z)+s*(r-.86),knee-.23),.13,paint,.15)
    // The street side stands on a red brick retaining wall with a pale coping.
    if(s!==-c.dir)continue
    const face=(d:number)=>centre(d)+s*(r+.24)
    b.sweep('base',a-9,z+9,[[0,-3.1],[0,f-.42],[-s*.23,f-.42]],0x82463a,1.2,3.2,face)
    b.sweep('base',a-9,z+9,[[s*.05,f-.42],[s*.05,f-.3],[-s*.23,f-.3]],0xb5aba0,1.2,3.2,face)
    for(let d=a-9;d<z+9;d+=3.65)b.box('base',d,face(d)+s*.05,(f-3.52)/2,.13,f+2.68,.4,0x743d33)
    // Roof sign towards the road, over the Seobinggo end.
    const d=st.d-c.dir*(st.half-13),q=centre(d)+s*(r-1.25),y=7.55
    const sign=board(b,'한 남 역','Hannam Station')
    b.box('steel',d,q,y,.2,2.02,4.9,0x23407c)
    b.face(sign,d,q+s*.112,y+.1,4.66,1.02,s*HALF)
    for(const k of [-1,1]){
      b.box('steel',d+k*1.7,q,6.02,.12,1.3,.12,0x59626a)
      b.rod('steel',b.coord(d+k*1.7,q-s*.1,7.6),b.coord(d+k*1.7,q-s*1.2,6.0),.045,0x59626a)
    }
  }
}
