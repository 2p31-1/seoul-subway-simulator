import {clamp,mix,smoothstep} from '../lines.ts'
import type {Course} from '../course.ts'
import {gapAt,isTube} from './way.ts'

/** Horizontal clearance relative to the track, in metres. Start bringing
 * the lens inboard before the first mast, even when it is panned by hand.
 * No binary change of a lateral limit at a tunnel edge or platform end. */
export function exterior(c:Course,front:number,face:number,turn:number,tilt:number,small:number){
  const station=c.nearest(front),off=Math.abs(front-station.d)-station.half
  const near=1-smoothstep(-3,12,off)
  const tube=isTube(c,front)
  const angle=clamp(-face*.43+turn,-1.19,1.19)
  const length=5.14+small*2.65+Math.max(0,-tilt)*1.6
  const d=front+Math.cos(angle)*length
  let open=c.tunnel(d)?0:1,headroom=open
  const zones=c.track.zones
  for(let j=1;j<zones.length;j++){
    const [at,under]=zones[j]
    if(under===zones[j-1][1]||Math.abs(d-at)>36)continue
    const distance=(d-at)*(under?-1:1)
    open=smoothstep(-26,0,distance)
    headroom=smoothstep(0,25,distance)
  }
  const span=mix(mix(tube?1.78:2.08,3.55,open),1.96,near)
  const left=c.line.train.wire?mix(span,Math.min(span,1.61),open):span
  // Keep the lens inside the centre-column line of Korean box tunnels.
  // When tracks merge there is no adjacent train to avoid. In particular
  // the camera's right limit must never force it through a left-hand mast.
  const gap=gapAt(c,d),korea=c.line.code.startsWith('K')
  const clearance=korea?mix(1.59,Math.max(1.59,gap-1.9),smoothstep(2.4,3.8,gap)):gap-1.9
  const right=korea?Math.min(span,clearance,mix(Math.max(1.21,gap*.5-.57),span,open)):Math.min(span,clearance)
  const wall=smoothstep(.01,.73,near)
  const safeLeft=korea?Math.min(left,mix(1.36,span,open)):left
  const x=clamp(Math.sin(angle)*length,-mix(safeLeft,1.19,station.side<0?wall:0),
    mix(right,1.19,station.side>0?wall:0))
  const ceiling=mix(mix(tube?2.98:3.97,4.07,near),5.66,headroom)
  const height=clamp(mix(1.86,1.72,near)-tilt*2.7,1,ceiling)
  return {d,x,height}
}
