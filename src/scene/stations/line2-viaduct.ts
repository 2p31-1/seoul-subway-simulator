import type {Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {vergeLand} from '../verge.ts'
import {finish,lineTwoHall} from './line2-finish.ts'

type Axis=(d:number)=>number
// Beams under the platform slabs beyond either end of the ticket hall.
// Spacing was read from the street photographs of Guui.
export function shedGirders(b:Batch,a:number,z:number,st:Platform,left:Axis,right:Axis){
  const reach=st.edge+(st.width??5.8)-.5,near=left(st.d)-reach,far=right(st.d)+reach
  for(const [from,to] of [[a,Math.min(z,st.d-lineTwoHall)],[Math.max(a,st.d+lineTwoHall),z]]){
    if(to-from<.1)continue
    const n=7
    for(let i=0;i<n;i++){
      const x=near+(far-near)*i/(n-1)
      b.sweep('cement',from,to,[[x-.24,-1.5],[x-.24,-2.38],[x+.24,-2.38],[x+.24,-1.5]],0xaaa79d,2)
    }
    for(let k=Math.ceil(from/9);k*9<to;k++)
      b.box('cement',k*9,(near+far)/2,-1.86,far-near,.62,.26,0xa19e95)
  }
}

// Two concrete box girders, one below each track, carry the line from
// Ttukseom to Jamsillaru. The deck overhangs their outer webs.
export function eastGirders(b:Batch,a:number,z:number,left:Axis,right:Axis){
  const c=b.course
  if(c.line.code!=='K2')return
  const code=Number(c.nearest((a+z)/2).stop.code)
  if(!(code>=210&&code<=215))return
  for(const axis of [left,right])
    b.sweep('cement',a,z,[[-1.26,-1.5],[-1.02,-2.4],[1.02,-2.4],[1.26,-1.5]],0xb0ada3,2,2.5,axis)
}

// Yellow and black collar at road level.
export function hazardBand(b:Batch,d:number,x:number){
  const land=vergeLand.get(b.course)
  if(!land?.ground)return
  const p=b.coord(d,x,0),y=land.ground(p.x,p.z)-p.y
  if(y>-5)return
  b.pole(finish(b.kit,'hazard'),d,x,y+1.45,1.085,1.9)
}
