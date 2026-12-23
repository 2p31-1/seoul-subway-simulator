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
/** Steel moving beams with chevron plates on a concrete deck, the spare beam
 * parked between the tracks, and the signals at the open end. */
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
    // The spare beam rests askew in the middle.
    const m=(p+q)/2,narrow=Math.min(1.2,wide-2.4),turn=.028
    if(m>=a&&m<z&&narrow>.5){
      const x=mid(m)
      b.box('steel',m,x,-.75,narrow,.72,13,0xaeb5b8,turn)
      b.box('base',m,x,-.375,narrow*.62,.03,12.8,0x4c5459,turn)
      b.box('base',m,x,-.33,.2,.06,12.8,0xe3e7e8,turn)
      for(const s of [-1,1])b.box('steel',m+s*5,x,-1.42,narrow+.5,.6,.7,0xc3c6c6)
    }
    const end=p+q>2*c.stations.reduce((n,s)=>Math.abs(s.d-m)<Math.abs(n-m)?s.d:n,Infinity)?q:p
    if(end>=a&&end<z)for(const s of [-1,1]){
      const x=mid(end)+s*.32
      b.pole('steel',end,x,.1,.05,3.3,0xb8bcbe);b.box('base',end,x,1.95,.3,.5,.24,0x1b1d1f)
      for(const k of [-1,1])b.box('lamp',end+k*.125,x,1.9,.16,.16,.012,0xe0322a)
      b.box('paint',end,x,2.34,.3,.2,.04,0xe9eae7)
    }
  }
}
