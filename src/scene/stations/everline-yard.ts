import type {Batch} from '../geometry.ts'
import type {Course} from '../../course.ts'
import {smoothstep} from '../../lines.ts'
import {gapAt} from '../way.ts'

// Crossovers and service walks of the EverLine, read from the cab recordings
// Jt-wJk5vgaQ (to Everland) and RPyeaOIIqRE (to Giheung). Distances are
// estimated from the size of the station in each frame, to about 15 m.

/** Metres from the station towards Everland: where a crossover leaves the
 * track to Everland and where it meets the track to Giheung. */
const links:Record<string,[number,number][]>={
  Y110:[[18,62],[112,68]],
  Y116:[[-130,-82]],
  Y124:[[-150,-104],[-50,-95]]
}
/** Railed walks outside both parapets, in the same direction. */
const walks:Record<string,[number,number]>={Y110:[14,150],Y116:[-215,-15],Y124:[-235,-16]}

type Run={from:number,to:number}
export type Link=Run&{
  /** Offset of the crossing road from the player's track. */
  at:(d:number)=>number
}
const cache=new WeakMap<Course,{links:Link[],walks:Run[]}>()
function layout(c:Course){
  let out=cache.get(c)
  if(out)return out
  out={links:[],walks:[]}
  for(const st of c.stations){
    const place=(t:number)=>st.d+t*c.dir
    for(const [east,west] of links[st.stop.code]??[]){
      // The player's own track is the one to Everland when dir is 1.
      const own=place(c.dir>0?east:west),far=place(c.dir>0?west:east)
      out.links.push({from:Math.min(own,far),to:Math.max(own,far),
        at:d=>gapAt(c,d)*smoothstep(0,1,Math.max(0,Math.min(1,(d-own)/(far-own))))})
    }
    const w=walks[st.stop.code]
    if(w){const p=place(w[0]),q=place(w[1]);out.walks.push({from:Math.min(p,q),to:Math.max(p,q)})}
  }
  cache.set(c,out)
  return out
}
const clip=(runs:Run[],a:number,z:number,margin=0)=>runs.map(r=>[Math.max(a,r.from-margin),Math.min(z,r.to+margin)]).filter(([p,q])=>q-p>.05) as [number,number][]

/** Pieces of a to z where the raised walkway between the tracks remains. */
export function walkwayRuns(c:Course,a:number,z:number){
  const cuts=clip(layout(c).links,a,z,5).sort((p,q)=>p[0]-q[0]),out:[number,number][]=[]
  let from=a
  for(const [p,q] of cuts){if(p-from>.05)out.push([from,p]);from=Math.max(from,q)}
  if(z-from>.05)out.push([from,z])
  return out
}

/** Curved rails, chairs, reaction rail and the yellow point machines. */
export function crossovers(b:Batch,a:number,z:number,gauge:number){
  for(const link of layout(b.course).links){
    const [p,q]=[Math.max(a,link.from),Math.min(z,link.to)]
    if(q-p<.05)continue
    b.sweep('cement',p,q,[[-.6,-.288],[.6,-.288]],0xc4cad2,2.4,2.5,d=>gapAt(b.course,d)/2)
    for(const s of [-1,1]){
      const x=s*gauge
      // Just below the running surface, where it lies inside the main rail.
      b.sweep('rail-web',p,q,[[x-.07,-.15,.4],[x-.011,-.12],[x-.011,-.052],[x-.0335,-.044],[x-.0335,-.016],[x+.0335,-.016],[x+.0335,-.044],[x+.011,-.052],[x+.011,-.12],[x+.07,-.15,.4]],0x724c36,.65,2.2,link.at)
      b.sweep('chrome',p,q,[[x-.0335,-.016,.42],[x,-.004],[x+.0335,-.016,.42]],0xd7c9b5,1,2,link.at)
    }
    for(let d=Math.ceil(p/.625)*.625;d<q;d+=.625){
      const x=link.at(d),gap=gapAt(b.course,d)
      if(x<.9||x>gap-.9)continue
      for(const s of [-1,1]){
        b.box('cement',d,x+s*gauge,-.225,.44,.13,.36,0xa4aab0)
        b.box('steel',d,x+s*gauge,-.15,.3,.02,.17,0x54473d)
      }
    }
    // The reaction rail stops where the crossing road runs over the others.
    for(let d=Math.ceil(p/3)*3;d<q;d+=3){
      const x=link.at(d),gap=gapAt(b.course,d)
      if(x>1.35&&x<gap-1.35)b.box('steel',d,x,-.055,.48,.036,2.5,0xd2cfc9)
    }
    for(const [d,x] of [[link.from+1.6,link.at(link.from)],[link.to-1.6,link.at(link.to)]])if(d>=a&&d<z){
      b.box('paint',d,x,-.1,2.5,.09,.26,0xd9a62c)
      b.box('steel',d,x,-.06,.5,.1,.3,0xb9bcba)
    }
  }
}

/** Walk outside the parapet with a white tube railing. */
export function serviceWalk(b:Batch,a:number,z:number,side:number,edge:number,axis:(d:number)=>number){
  const inner=side*edge,outer=side*(edge+1.05)
  for(const [p,q] of clip(layout(b.course).walks,a,z)){
    b.sweep('cement',p,q,[[inner,.98],[inner,1.14],[outer,1.14],[outer,.98],[inner,.98]],0xc6ccd0,2,2.5,axis)
    for(const h of [1.55,1.92,2.24])b.sweep('steel',p,q,[[outer-.024,h],[outer,h+.024],[outer+.024,h],[outer,h-.024],[outer-.024,h]],0xe2e5e5,1,2.5,axis)
    for(let d=Math.ceil(p/2)*2;d<q;d+=2)b.box('steel',d,axis(d)+outer,1.69,.05,1.1,.05,0xe2e5e5)
  }
}
