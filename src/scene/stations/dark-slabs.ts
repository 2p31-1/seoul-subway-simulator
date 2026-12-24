import {platformAccess} from '../turnout.ts'
import type {Batch} from '../geometry.ts'
import type {Platform} from '../../course.ts'

type Apron={left:number,right:number,fence:number}
/** Dark 0.6 m slabs strewn over a grey platform, in staggered rows that keep
 * clear of the door pads and the stairs. Pitch and rows follow photographs
 * 18820 (Wangsimni), 27797 and 375 (Soraepogu). */
export function darkSlabs(b:Batch,st:Platform,aprons:Apron[],a:number,z:number,f:number,color:number,pitch:number){
  const access=platformAccess(b.course,st)
  for(const {left,right,fence} of aprons){
    const edge=fence>0?left:right,s=fence>0?1:-1,w=right-left
    // An island has a pair of rows by each edge.
    const rows=fence?[2.1,3.9].filter(u=>u<w-.7).map(u=>edge+s*u):[left+2.1,left+3.9,right-3.9,right-2.1]
    for(const [i,x] of rows.entries())for(let d=a+2+(i%2)*pitch/2;d<z-1;d+=pitch){
      if(Math.abs(d-access)>12)b.box('base',d,x,f+.003,.6,.006,.6,color)
    }
  }
}
