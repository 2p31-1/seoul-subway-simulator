import type {Batch} from '../geometry.ts'
import type {Course} from '../../course.ts'
import {smoothstep} from '../../lines.ts'
import {gapAt} from '../way.ts'

// Crossovers and service walks of the EverLine, read from the cab recordings
// Jt-wJk5vgaQ (to Everland) and RPyeaOIIqRE (to Giheung). Distances come from
// the crossovers in OpenStreetMap (1026259146, 147, 157, 158, 554528008, 009),
// measured from the middle of the mapped platforms at both ends of the line.

/** Metres from the station towards Everland: where a crossover leaves the
 * track to Everland and where it meets the track to Giheung. */
const links:Record<string,[number,number][]>={
  Y110:[[22,65],[170,108]],
  Y116:[[-133,-79],[-338,-373]],
  Y124:[[-106,-164],[-89,-43]]
}
/** Railed walks outside both parapets, in the same direction. */
const walks:Record<string,[number,number]>={Y110:[14,195],Y116:[-392,-15],Y124:[-235,-16]}
/** Triangle to the depot south of Samga, OpenStreetMap 486791130 and 131:
 * metres towards Everland and to the right of that track. The viaduct meets
 * the hillside at its far end. */
const triangle:[t:number,s:number][][]=[
  [[-156,0],[-172,1.2],[-188,3.5],[-202,6.2],[-212,11],[-220,17.7],[-228,28],[-233,40],[-234.6,54],[-234.6,88],[-234.6,116]],
  [[-322,0],[-306,.7],[-291,2],[-280,4.2],[-271,7.6],[-258,14.7],[-249,23.8],[-243,34],[-239.6,48],[-238.9,60],[-238.9,88],[-238.9,116]]
]

/** Points on a smooth curve through these. */
function curve(points:[number,number][]){
  const out:[t:number,s:number][]=[],n=points.length
  const at=(i:number)=>points[Math.max(0,Math.min(n-1,i))]
  for(let i=0;i<n-1;i++){
    const [p,q,r,w]=[at(i-1),at(i),at(i+1),at(i+2)],steps=Math.max(2,Math.ceil(Math.hypot(r[0]-q[0],r[1]-q[1])/2.6))
    for(let k=0;k<(i===n-2?steps+1:steps);k++){
      const t=k/steps,mix=(j:0|1)=>.5*(2*q[j]+(r[j]-p[j])*t+(2*p[j]-5*q[j]+4*r[j]-w[j])*t*t+(3*q[j]-p[j]-3*r[j]+w[j])*t**3)
      out.push([mix(0),mix(1)])
    }
  }
  return out
}
const depotRoads=triangle.map(curve)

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

/** Offsets of the crossovers and of the depot roads near the player's track. */
export function everlineAxes(c:Course,d:number):number[]{
  if(c.line.code!=='Kk')return []
  const out=layout(c).links.filter(l=>d>=l.from&&d<=l.to).map(l=>l.at(d))
  // They leave the track to Everland.
  const st=c.dir>0?samga(c):undefined,t=st?d-st.d:0
  if(t< -150&&t> -325)for(const road of depotRoads)for(let i=1;i<road.length&&road[i][1]<5;i++){
    const [[p,x],[q,y]]=[road[i-1],road[i]]
    if((t-p)*(t-q)>0)continue
    out.push(-(x+(y-x)*(t-p)/(q-p)))
    break
  }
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

const samga=(c:Course)=>c.line.code==='Kk'?c.stations.find(s=>s.stop.code==='Y116'):undefined
/** Where the parapet on one side opens for the depot triangle. */
export function depotOpenings(c:Course,a:number,z:number,side:number):[number,number][]{
  const st=samga(c)
  // The branch leaves on the outside of the track to Everland, which runs on
  // the right.
  if(!st||side!==-c.dir)return []
  return clip([[-199,-158],[-319,-278]].map(([p,q])=>{
    const [u,v]=[st.d+p*c.dir,st.d+q*c.dir]
    return {from:Math.min(u,v),to:Math.max(u,v)}
  }),a,z)
}

/** The two curved viaducts to the depot, drawn with the section that holds
 * their middle. */
export function depotTriangle(b:Batch,a:number,z:number,gauge:number){
  const c=b.course,st=samga(c)
  if(!st)return
  const middle=st.d-236*c.dir
  if(middle<a||middle>=z)return
  type Node={d:number,x:number,u:number,v:number,s:number}
  const roads=depotRoads.map(points=>{
    const out:Node[]=points.map(([t,s])=>{
      const d=st.d+t*c.dir
      return {d,s,x:c.dir>0?-s:gapAt(c,d)+s,u:0,v:0}
    })
    // Unit normal in the plane of the track.
    out.forEach((o,i)=>{
      const p=out[Math.max(0,i-1)],q=out[Math.min(out.length-1,i+1)],l=Math.hypot(q.d-p.d,q.x-p.x)
      o.u=-(q.x-p.x)/l;o.v=(q.d-p.d)/l
    })
    return out
  })
  const point=(o:Node,e:number,y:number)=>b.coord(o.d+o.u*e,o.x+o.v*e,y)
  const strip=(key:string,o:Node,q:Node,row:[number,number][],color:number,tile=2)=>{
    for(let i=1;i<row.length;i++){
      const [[e,h],[f,k]]=[row[i-1],row[i]]
      const p=[point(o,e,h),point(o,f,k),point(q,f,k),point(q,e,h)] as const
      b.quad(key,p[0],p[1],p[2],p[3],color,tile);b.quad(key,p[3],p[2],p[1],p[0],color,tile)
    }
  }
  roads.forEach((road,n)=>{
    const other=roads[1-n]
    // Nothing solid may stand in the other branch or on the main deck.
    const free=(o:Node,e:number)=>o.s+(c.dir>0?-1:1)*o.v*e>2.5&&
      other.every(q=>Math.hypot(q.d-o.d-o.u*e,q.x-o.x-o.v*e)>2.2)
    let run=0
    for(let i=1;i<road.length;i++){
      const o=road[i-1],q=road[i],mid={d:(o.d+q.d)/2,x:(o.x+q.x)/2,u:o.u,v:o.v,s:(o.s+q.s)/2}
      if(q.s>1.2)strip('cement',o,q,[[-1.95,-.31],[1.95,-.31]],0xcad0d8,2.4)
      if(q.s>3)strip('cement',o,q,[[-2.63,-.4],[-2.3,-1.7],[2.3,-1.7],[2.63,-.4]],0xb4b9bd,2.4)
      for(const s of [-1,1]){
        const e=s*gauge
        if(o.s>.12){
          strip('rail-web',o,q,[[e-.06,-.15],[e-.012,-.12],[e-.012,-.05],[e-.033,-.016]],0x724c36,.65)
          strip('rail-web',o,q,[[e+.033,-.016],[e+.012,-.05],[e+.012,-.12],[e+.06,-.15]],0x724c36,.65)
          strip('chrome',o,q,[[e-.033,-.012],[e+.033,-.012]],0xd7c9b5,1)
        }
        const w=s*2.36
        if(free(o,w)&&free(q,w)){
          strip('cement',o,q,[[w,-.4],[w,1.14],[w+s*.27,1.14],[w+s*.27,-.4]],0xb4c2d2,2)
        }
      }
      if(q.s>1.4)strip('steel',o,q,[[-.24,-.07],[-.24,-.04],[.24,-.04],[.24,-.07]],0xd2cfc9,.8)
      if(o.s>.9){
        const yaw=Math.atan2(q.x-o.x,q.d-o.d)
        for(const s of [-1,1])for(const t of [0,.5]){
          const m={...mid,d:o.d+(q.d-o.d)*t,x:o.x+(q.x-o.x)*t}
          b.box('cement',m.d+m.u*s*gauge,m.x+m.v*s*gauge,-.225,.44,.13,.36,0xa4aab0,yaw)
        }
      }
      run+=Math.hypot(q.d-o.d,q.x-o.x)
      // Round piers with a flared head, one for each road until they meet.
      if(run>24&&q.s>9&&q.s<100&&(n===0||q.s<52)){
        run=0
        const shared=q.s>=52,x=shared?q.x:q.x,d=shared?q.d-2.15*c.dir:q.d
        b.pole('cement',d,x,-6.6,.85,9.2,0xb7b9b8)
        b.pole('cement',d,x,-2.1,shared?2.6:1.7,.8,0xb7b9b8)
      }
    }
  })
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
