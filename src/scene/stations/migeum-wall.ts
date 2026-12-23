import {tint,type Batch} from '../geometry.ts'
import {finishPitch} from '../platform-finish.ts'

const size=.2,period=7,line=0x8fbe86,fill=0xc4d9b6
/** Tiles of one wave: first, end, course above the floor, whether it belongs to the line on top. */
export const wave:[number,number,number,boolean][]=[
  [0,1,1,true],[1,2,2,true],[2,5,3,true],[5,6,2,true],[6,7,1,true],
  [1,6,1,false],[2,5,2,false]
]

/** Green stepped wave along the foot of the wall of Migeum (photographs 20187 and
 * 28685). The length of a wave is an estimate. `s` points from the wall to the tracks. */
export function migeumWave(b:Batch,x:number,s:number,f:number,a:number,z:number,hidden:(d:number)=>boolean){
  const run=(from:number,to:number,low:number,high:number,color:number)=>
    b.sweep('wall-square',from,to,[[x+s*.018,f+low],[x+s*.018,f+high]],tint(color,1.5),finishPitch['wall-square'])
  run(a,z,.16,size,fill)
  for(let d=a;d+period*size<z;d+=period*size){
    if(hidden(d+period*size/2))continue
    for(const [from,to,row,top] of wave)run(d+from*size,d+to*size,row*size,(row+1)*size,top?line:fill)
  }
}
