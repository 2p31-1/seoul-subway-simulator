import * as T from 'three'
import type {Batch,ProfilePoint} from '../geometry.ts'

// Walls stand upright at most stations. Those of Seongnam on Line 7 lean
// away from the platform and curve back under a line of light at the ceiling.
// The lean is measured from a photograph, see docs/seoul-platform-form.md.
/** How far the wall stands behind its nominal line at its widest. */
export const leanDepth=.42
type Wall={a:number,z:number,x:number,sign:number,f:number,ceiling:number,y:number,
  key:string,tile:number,color:number,dado?:number,/** Opening in the ceiling over the stairs. */well?:readonly [number,number]}
const foot=.28
/** Offset from the nominal line towards the platform at a height above it. */
export const leanAt=(h:number)=>foot-(foot+leanDepth)*Math.min(1,h/2.3)
export function leanWall(b:Batch,w:Wall){
  const {a,z,x,sign,f,ceiling,y,key,tile,color,dado,well}=w,h=ceiling-f
  const at=(q:number,h:number,k?:number):ProfilePoint=>[x+sign*q,f+h,k]
  const lower=[at(leanAt(-.12),-.12,.5),at(leanAt(.9),.9,.78),at(leanAt(1.6),1.6,1),at(-leanDepth,2.3,1.12)]
  const bent=[...lower,at(-.4,h-.62,1.16),at(-.27,h-.34,1.2),at(-.02,h-.12,1.24),at(.26,h,1.28)]
  const upright=[...lower,at(-leanDepth,y-f,.8)]
  const open=well&&well[1]>a&&well[0]<z
  for(const [u,v,profile] of open?[[a,well[0],bent],[well[0],well[1],upright],[well[1],z,bent]] as const:[[a,z,bent]] as const)
    b.sweep(key,u,v,profile,color,tile)
  // Joints of the tall panels, bent with the wall.
  const lift=(p:ProfilePoint[]):ProfilePoint[]=>p.map(([q,h])=>[q+sign*.006,h])
  for(let d=Math.ceil(a/1.8)*1.8;d<z;d+=1.8)
    b.sweep('base',d-.008,d+.008,lift(open&&d>well[0]&&d<well[1]?upright:bent),new T.Color(color).multiplyScalar(.42))
  b.sweep('base',a,z,lift([at(leanAt(1.72),1.72),at(leanAt(1.735),1.735)]),new T.Color(color).multiplyScalar(.42))
  if(dado!==undefined)b.sweep('wall-panel',a,z,[[x+sign*(leanAt(.1)+.012),f+.1,.75],[x+sign*(leanAt(.85)+.012),f+.85,.9]],dado,tile)
  b.sweep('base',a,z,[[x+sign*(foot+.02),f],[x+sign*(leanAt(.12)+.02),f+.12]],0x2a2829)
  // The lamp lies in the slot between the wall and the ceiling.
  for(const [u,v] of open?[[a,well[0]],[well[1],z]]:[[a,z]])
    b.sweep('lamp',u,v,[[x+sign*.27,ceiling-.025],[x+sign*.36,ceiling-.025]],0xf0f4ff,1,4.2)
}
