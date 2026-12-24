import {Color} from 'three'
import type {Course} from '../course.ts'
import {smoothstep} from '../lines.ts'

// Metro lines whose track beyond the city runs on a ballasted bank with
// open grass shoulders. A concrete parapet belongs to their bridges only.
// Cab view yHWBW80aEOk 96–111 s, 198–243 s, 453–486 s and 588–621 s,
// and w82nya1_t0c 9–39 s and 84–141 s. Other parts of Line 4 are not listed
// because no cab view of them has been compared yet.
const banks:Readonly<Record<string,readonly [from:number,to:number]>>={
  K3:[313,319],K4:[447,448]
}
/** True between two stations of the listed section, in both directions. */
export function openBankAt(c:Course,d:number){
  const range=banks[c.line.code]
  if(!range)return false
  const at=c.before(d),next=c.stations[at.index+1]??at
  return [at,next].every(({stop})=>+stop.code>=range[0]&&+stop.code<=range[1])
}
/** No lineside fence stands on the bank out of the cutting past Baekseok, across
 * the fields between Daegok and Hwajeong, on the grass before Wondang and up
 * to the hill beyond it. Cab view yHWBW80aEOk 96-111 s, 207 s, 234 s,
 * 483-501 s and 600-615 s. Fractions run between the two stations. */
const open:readonly [from:number,to:number,start:number,end:number][]=[
  [313,314,0,1],[314,315,0,1],[315,316,.66,1],[316,317,.1,1]
]
export function unfencedAt(c:Course,d:number){
  if(c.line.code!=='K3')return false
  const at=c.before(d),next=c.stations[at.index+1]??at
  const p=+at.stop.code,q=+next.stop.code,t=(d-at.d)/Math.max(1,next.d-at.d),low=Math.min(p,q),u=p<q?t:1-t
  return open.some(([from,to,start,end])=>low===from&&Math.max(p,q)===to&&u>=start&&u<=end)
}
/**
 * Retaining wall and coping of a cutting on such a section. The concrete
 * texture is dark brown. A linear tint above 1 brings the walls to the pale
 * beige of the video, which an sRGB hex colour cannot reach.
 */
export const cutting={wall:new Color(1.5,1.4,1.2),cap:new Color(1.02,.96,.84),
  recess:new Color(.62,.58,.5)} as const
/** The low end of the cutting between Baekseok and Daegok has a ribbed parapet
 * on both sides. Cab view yHWBW80aEOk, the frame before the green road bridge.
 * It starts where the wall top is below this height above the rail. */
export const ribTop=2.8
export function ribbedAt(c:Course,d:number){
  if(c.line.code!=='K3')return false
  const at=c.before(d),next=c.stations[at.index+1]??at
  return Math.min(+at.stop.code,+next.stop.code)===313&&Math.max(+at.stop.code,+next.stop.code)===314
}

/** The roads north of Gyeyang and beside its platforms lie among grass, without a parapet: a
 * photograph from the platform end towards Ara, linked from
 * docs/seoul-elevated-platforms.md. Metres are along the line from Gyeyang
 * towards Songdo. The mouth of the tunnel ends it on one side. How far it goes
 * on towards Gyulhyeon is an estimate. */
export function grassEdgeAt(c:Course,d:number){
  const at=pastGyeyang(c,d)
  return at>-640&&at<130
}
/** Width of the level grass between the ballast and the slope there. */
export function grassEdge(c:Course,d:number){
  const at=pastGyeyang(c,d)
  return 3.2*smoothstep(-640,-610,at)*(1-smoothstep(100,130,at))
}
function pastGyeyang(c:Course,d:number){
  const st=c.line.code==='Ka'?c.nearest(d):undefined
  return st?.stop.code==='I110'?(d-st.d)*c.dir:Infinity
}
