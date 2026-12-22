import {Color} from 'three'
import type {Course} from '../course.ts'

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
/**
 * Retaining wall and coping of a cutting on such a section. The concrete
 * texture is dark brown. A linear tint above 1 brings the walls to the pale
 * beige of the video, which an sRGB hex colour cannot reach.
 */
export const cutting={wall:new Color(1.5,1.4,1.2),cap:new Color(1.02,.96,.84)} as const
