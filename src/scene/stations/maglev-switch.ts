import type {Course} from '../../course.ts'
import {gapAt} from '../way.ts'
import type {Batch} from '../geometry.ts'

/** Crossovers of the airport maglev: before Long Term Parking on the terminal
 * side and before Paradise City on the Water Park side. Cab frames 55568 to
 * 55572, 8850, 55705 and 55706. Lengths and distances are estimates. */
const sites:readonly [string,number][]=[['102',-1],['104',1]]
const near=36,far=78
export function maglevSwitches(c:Course):[number,number][]{
  return sites.flatMap(([code,way])=>c.stations.filter(s=>s.stop.code===code).map(({d}):[number,number]=>{
    const side=way*c.dir
    return side>0?[d+near,d+far]:[d-far,d-near]
  }))
}
/** Parts of a stretch which keep the ordinary walkway between the tracks. */
export function clearOfSwitch(c:Course,a:number,z:number):[number,number][]{
  let out:[number,number][]=[[a,z]]
  for(const [p,q] of maglevSwitches(c))
    out=out.flatMap(([u,v]):[number,number][]=>[[u,Math.min(v,p)],[Math.max(u,q),v]]).filter(([u,v])=>v-u>.05)
  return out
}
/** Steel moving beams with chevron plates on a concrete deck, the curved way
 * from one track to the other, and the signals at the open end. */
export function maglevSwitch(b:Batch,a:number,z:number){
  const c=b.course
  for(const [p,q] of maglevSwitches(c)){
    const u=Math.max(a,p),v=Math.min(z,q)
    if(v-u<.05)continue
    const gap=(d:number)=>gapAt(c,d),mid=(d:number)=>gap(d)/2,wide=Math.abs(gap((p+q)/2))
    b.sweep('cement',u,v,[[-wide/2-1.5,-1.9],[-wide/2-1.5,-1.72],[wide/2+1.5,-1.72],[wide/2+1.5,-1.9]],0xa8a59c,1.8,4,mid)
    for(const axis of [()=>0,gap]){
      for(const s of [-1,1])b.sweep('steel',u,v,[[s*1.075,-1.05],[s*1.075,-.2]],0x9aa6ae,1.8,4,axis)
      for(let d=Math.ceil(u/.75)*.75;d<v;d+=.75)for(const s of [-1,1])
        b.box('steel',d,axis(d)+s*.41,-.155,.6,.05,.2,0x77858f,s*.62)
      for(let d=Math.ceil(u/6)*6;d<v;d+=6)b.box('base',d,axis(d),-1.45,1.5,.5,.5,0x6e7274)
    }
    // The curved way over to the other track. The real beams bend to one side
    // or the other: both ways are shown at once, as at a crossover of rails.
    const m=(p+q)/2,lean=(d:number)=>{const e=Math.min(1,Math.max(0,(d-p-2)/(q-p-4)));return gap(d)*e*e*(3-2*e)}
    const turn=(d:number)=>Math.atan((lean(d+.5)-lean(d-.5)))
    for(const s of [-1,1])b.sweep('steel',u,v,[[s*1.06,-1.05],[s*1.06,-.23]],0x9aa6ae,1.8,1.5,lean)
    b.sweep('base',u,v,[[-.2,-.13],[.2,-.13]],0xdfe3e4,1.8,1.5,lean)
    for(let d=Math.ceil(u/.75)*.75+.375;d<v;d+=.75)for(const s of [-1,1])
      b.box('steel',d,lean(d)+s*.41,-.185,.6,.05,.2,0x6c7a84,s*.62-turn(d))
    for(let d=Math.ceil(u/6)*6+3;d<v;d+=6)b.box('base',d,lean(d),-1.45,1.9,.5,.7,0x6e7274)
    const end=p+q>2*c.stations.reduce((n,s)=>Math.abs(s.d-m)<Math.abs(n-m)?s.d:n,Infinity)?q:p
    if(end>=a&&end<z)for(const s of [-1,1]){
      const x=mid(end)+s*.32
      b.pole('steel',end,x,.1,.05,3.3,0xb8bcbe);b.box('base',end,x,1.95,.3,.5,.24,0x1b1d1f)
      for(const k of [-1,1])b.box('lamp',end+k*.125,x,1.9,.16,.16,.012,0xe0322a)
      b.box('paint',end,x,2.34,.3,.2,.04,0xe9eae7)
    }
  }
}
