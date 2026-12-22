import type {Course,Platform} from '../../course.ts'
import {support,supports,suspension} from '../catenary.ts'
import {gapAt,sidingAt} from '../way.ts'
import {ends,paving,type Shed} from './arex-parts.ts'
import {cheongnaRoof} from './arex-cheongna.ts'
import {geomamHeight,geomamRoof} from './arex-geomam.ts'
import {gyeyangHeight,gyeyangRoof} from './arex-gyeyang.ts'
import {unseoHeight,unseoRoof} from './arex-unseo.ts'
import {yeongjongRoof} from './arex-yeongjong.ts'
import {hall} from './arex-halls.ts'

// Underside of the arched roofs above a rail, for the wire supports.
const heights:Record<string,(s:Shed,x:number)=>number>={A06:gyeyangHeight,A07:geomamHeight,A08:unseoHeight}
const codes=new Set(['A06','A07','A071','A072','A08'])
/** The five surface stations of the airport railway have their own sheds. */
export const arexSurface=(c:Course,st:Platform)=>c.line.code==='Ke'&&codes.has(st.stop.code)

export function arexStation(site:Shed,stairs:(x:number,roof:number)=>void){
  // With sidings the station hands over the width of one island and its two
  // tracks. The roofs span all four tracks, so take the full distance.
  const c=site.b.course,gap=gapAt(c,site.st.d),s={...site,gap}
  const {b,st,aprons,a,z}=s,code=st.stop.code
  const loop=st.siding?sidingAt(c,st.d):0,roads=[0,gap,...(loop?[loop,gap-loop]:[])]
  const lo=Math.min(...roads.map(x=>x-2.36),...aprons.map(p=>p.left))
  const hi=gap-lo
  ends(s)
  paving(s,code==='A072'?26:8.6,code==='A07'?0x55575a:code==='A08'?0x3c4044:0x6b6c6c)
  b.sweep('cement',a,z,[[lo+.06,-1.36],[lo+.06,-.42],[hi-.06,-.42],[hi-.06,-1.36]],0x767771,2.2)
  if(code==='A06')gyeyangRoof(s)
  else if(code==='A07')geomamRoof(s)
  else if(code==='A08')unseoRoof(s)
  else{
    // Opening for the stairs up to the concourse above the tracks.
    const hole:[number,number]=c.dir>0?[st.d-5.6,st.d+12]:[st.d-12,st.d+5.6]
    for(const p of aprons)(code==='A071'?cheongnaRoof:yeongjongRoof)(s,p,hole)
  }
  for(const p of aprons)stairs((p.left+p.right)/2,code==='A07'?4.8:code==='A071'||code==='A072'?5.4:6.6)
  hall(s,lo,hi)
  const roof=heights[code]
  supports(a,z,d=>{
    if(!roof){
      support(b,d,roads,lo-2.61,hi+2.61)
      return
    }
    // Drop tubes hang from a channel fixed to the ribs of the roof.
    const top=6.32
    b.box('steel',d,(roads[0]+gap)/2,top,Math.max(...roads)-Math.min(...roads)+3.4,.123,.24,0xa9aeae)
    for(const x of roads){
      const y=roof(s,x)-.15
      b.box('steel',d,x,(top+y)/2,.09,y-top,.11,0xb4b9b8)
      suspension(b,d,x,x<gap/2?-1:1,top)
    }
  })
}
