import {ballast} from './ballast.ts'
import type {Batch,ProfilePoint} from './geometry.ts'
import {gwangmyeongLayout} from './gwangmyeong.ts'
import {support,supports} from './catenary.ts'
import {gapAt,rails,sidingAt} from './way.ts'
import {junction} from './turnout.ts'
import type {Course} from '../course.ts'
import {mix,smoothstep} from '../lines.ts'
import {railSection,roadOffset,roadRise} from '../seoul/rail-map.ts'

// South of Geumcheon-gu Office the shuttle changes from the outside road to
// the Gyeongbu main and takes the Siheung link, which drops between the mains
// into its tunnel. All roads lie where the map has them. The trough and its
// walls are estimates.

type Axis=(d:number)=>number
type Road={name:string,x:Axis,rise:Axis}
type Plan={
  a:number,z:number
  // Spacing of the shuttle roads at the platforms.
  gap:number
  // From here on the link lies in a trough below the surface roads.
  trough:number
  mouth:number
  // Last distance with surface roads, over the tunnel.
  end:number
  roads:Road[]
  points:{toe:number,end:number,main:Axis,branch:Axis}[]
}
const plans=new WeakMap<Course,Plan|null>()
const apart=.05
export function mappedPlan(c:Course):Plan|undefined{
  let plan=plans.get(c)
  if(plan!==undefined)return plan??undefined
  const s=railSection(c)
  plan=null
  if(s){
    const gate=c.dir===1?s.a:s.z,at=(o:number)=>gate+c.dir*o
    // The four roads of the station ease into the map over 60 m.
    const gap=gapAt(c,gate),inner=sidingAt(c,gate)
    const road=(name:string,station:number):Road=>({name,
      x:d=>{
        const o=s.out(d),x=roadOffset(c,name,d)
        return o<=0?station:o<60?mix(station,x,smoothstep(0,60,o)):x
      },
      rise:d=>s.out(d)<=0?0:roadRise(c,name,d)})
    const roads=[road(s.local[0],0),road(s.main[0],inner),road(s.main[1],gap-inner),road(s.local[1],gap)]
    let o=60
    while(roadRise(c,s.main[0],at(o))<.03)o+=2
    const trough=at(o),mouth=c.track.zones.map(z=>z[0]).find(d=>(d-trough)*c.dir>0&&d>s.a&&d<s.z)!
    while(roads.every(r=>Number.isFinite(roadOffset(c,r.name,at(o+4)))))o+=2
    plan={a:s.a,z:s.z,gap,trough,mouth,end:at(o),roads,points:[]}
    plans.set(c,plan)
    // Turnouts are where one of the two shuttle roads parts from another road.
    for(const [branch,mates] of [[()=>0,[0,1]],[(d:number)=>gapAt(c,d),[2,3]]] as [Axis,number[]][])for(const i of mates){
      const main=roads[i].x,off=(o:number)=>Math.abs(main(at(o))-branch(at(o)))
      for(let o=2;(at(o)-trough)*c.dir<0;o+=2){
        const together=off(o)<=apart
        if(together===off(o-2)<=apart)continue
        const way=together?-1:1
        let e=o
        while(off(e)<2.2&&Math.abs(e-o)<140)e+=2*way
        plan.points.push({toe:at(o),end:at(e),main,branch})
      }
    }
  }
  plans.set(c,plan)
  return plan??undefined
}
const within=(p:Plan,c:Course,d:number)=>d>p.a&&d<p.z&&(d-p.end)*c.dir<0
/** Offset of the opposite shuttle road between the two stations. */
export function mappedGap(c:Course,d:number):number|undefined{
  const s=railSection(c)
  if(!s||d<=s.a||d>=s.z)return
  const p=mappedPlan(c)!
  const hall=gwangmyeongLayout(c.stations.find(s=>s.stop.code==='P144-1')!.d,c.dir)
  const face=c.dir===1?hall.start:hall.end,left=(face-d)*c.dir
  if(left<=0)return
  const x=roadOffset(c,s.back,d),o=s.out(d)
  if(o<60)return mix(p.gap,x,smoothstep(0,60,o))
  return left<160?mix(61.7,x,smoothstep(0,160,left)):x
}
/** Whether the roads here are those of the map instead of the usual layout. */
export function onMap(c:Course,d:number){
  const s=railSection(c)
  return !!s&&d>s.a&&d<s.z&&within(mappedPlan(c)!,c,d)
}
/** Whether the player's own rails lie below the roads beside them. */
export function inTrough(c:Course,d:number){
  return onMap(c,d)&&(d-mappedPlan(c)!.trough)*c.dir>0
}
/** Offsets of the surface roads that have parted from the player's pair. */
export function mappedAxes(c:Course,d:number):number[]{
  if(!onMap(c,d))return []
  const p=mappedPlan(c)!
  const gap=gapAt(c,d)
  return p.roads.map(r=>r.x(d)).filter(x=>Math.min(Math.abs(x),Math.abs(x-gap))>apart)
}
/** Outermost roads of the formation at the player's level. */
export function mappedEdges(c:Course,d:number):[number,number]|undefined{
  if(!onMap(c,d))return
  const all=inTrough(c,d)?[0,gapAt(c,d)]:[0,gapAt(c,d),...mappedAxes(c,d)]
  return [Math.min(...all),Math.max(...all)]
}
/** Offset from a shuttle road to the nearest that shares its sleepers. */
export function mappedBearer(c:Course,d:number,x:number){
  let best:number|undefined
  for(const y of mappedAxes(c,d))if(Math.abs(y-x)<Math.abs(best??2.47))best=y-x
  return best
}
/** Whether this section draws a mapped row of the background itself. */
const lines=new WeakMap<Course,Map<number,[number,number][]>>()
export function mappedRow(c:Course,x:number,z:number){
  const p=mappedPlan(c)
  if(!p)return false
  let cells=lines.get(c)
  const id=(i:number,j:number)=>i*65536+j
  if(!cells){
    lines.set(c,cells=new Map())
    for(let o=0,d=c.dir===1?p.a:p.z;(d-p.end)*c.dir<0;o+=4,d+=4*c.dir)for(const r of [...p.roads.map(r=>r.x),()=>0,(d:number)=>gapAt(c,d)]){
      const q=c.place(d,r(d)*c.layoutSign(d)),k=id(Math.floor(q.x/16),Math.floor(q.z/16))
      if(!cells.has(k))cells.set(k,[])
      cells.get(k)!.push([q.x,q.z])
    }
  }
  const i=Math.floor(x/16),j=Math.floor(z/16)
  for(let u=i-1;u<=i+1;u++)for(let v=j-1;v<=j+1;v++)
    if(cells.get(id(u,v))?.some(([a,b])=>(a-x)**2+(b-z)**2<9))return true
  return false
}
export function mappedCuts(c:Course):number[]{
  const p=mappedPlan(c)
  if(!p)return []
  return [c.dir===1?p.a:p.z,p.trough,p.end]
}

/** The roads beside the shuttle pair, on their own level, and the trough. */
export function drawMapped(b:Batch,a:number,z:number){
  const c=b.course,mid=(a+z)/2
  if(!onMap(c,mid))return
  const p=mappedPlan(c)!,trough=inTrough(c,mid),open=trough&&(mid-p.mouth)*c.dir<0
  for(const r of p.roads){
    // Leave out what the shuttle's own rails already are. The blades of the
    // points close the last centimetres.
    const clear=(d:number)=>Math.min(Math.abs(r.x(d)),Math.abs(r.x(d)-gapAt(c,d)))>.069
    const n=Math.max(1,Math.ceil((z-a)/2))
    let from=clear(a)?a:NaN
    const draw=(to:number)=>b.raised(r.rise,()=>rails(b,from,to,true,0,r.x))
    for(let i=1;i<=n;i++){
      const d=a+(z-a)*i/n,on=clear(d)
      if(on&&Number.isNaN(from))from=d
      else if(!on&&!Number.isNaN(from)){draw(d);from=NaN}
    }
    if(!Number.isNaN(from))draw(z)
  }
  const memo=new Map<number,[number,number]>()
  const edges=(d:number)=>{
    let e=memo.get(d)
    if(!e){const all=[0,gapAt(c,d),...p.roads.map(r=>r.x(d))];memo.set(d,e=[Math.min(...all),Math.max(...all)])}
    return e
  }
  const lo:Axis=d=>edges(d)[0],hi:Axis=d=>edges(d)[1],rise=p.roads[1].rise
  // Gravel between the roads, open over the trough.
  const fill=(left:Axis,right:Axis)=>b.sweep(ballast(b.kit),a,z,[[-.5,-.45],[.5,-.45]],0xb9b2a4,1.48,2,
    d=>(left(d)+right(d))/2,undefined,false,d=>Math.max(.01,right(d)-left(d)))
  if(!trough){fill(lo,hi);return}
  const near:Axis=d=>-wallAt(c,d,-1),far:Axis=d=>gapAt(c,d)+wallAt(c,d,1)
  b.raised(rise,()=>{
    if(open){fill(lo,near);fill(far,hi)}else fill(lo,hi)
    for(const side of [-1,1]){
      const edge=side<0?lo:hi
      const bank:ProfilePoint[]=[[1.6,-.33,.6],[2.6,-.5],[3.2,-.6],[5.2,-2.4,.6]]
      b.sweep('stone',a,z,(side<0?bank.map(([x,y,k])=>[-x,y,k] as ProfilePoint).reverse():bank),0x988b75,2.15,2.5,edge)
      for(const y of [-.3,.18,.64])b.sweep('steel',a,z,[[0,y-.019],[0,y+.019],[side*.03,y+.019]],0x888782,1,2,d=>edge(d)+side*4)
      for(let d=Math.ceil(a/3.2)*3.2;d<z-1e-5;d+=3.2)b.box('steel',d,edge(d)+side*4,-.4,.07,2.2,.07,0x767971)
    }
    supports(a,z,d=>{
      const x=p.roads.map(r=>r.x(d)).sort((p,q)=>p-q)
      support(b,d,x.slice(0,2),x[0]-2.41,x[1]+2.2)
      support(b,d,x.slice(2),x[2]-2.2,x[3]+2.41)
    })
  })
  if(!open)return
  b.sweep('cement',a,z,[[-.5,-.45],[.5,-.45]],0xacaaa2,2,3,d=>gapAt(c,d)/2,undefined,false,d=>far(d)-near(d))
  for(const x of [near,far]){
    // From the floor of the trough to a low coping over the gravel.
    const top=(d:number,_x:number,y:number)=>y>-.9?y+rise(d):y
    b.sweep('cement',a,z,[[-.15,-1],[-.15,-.12],[-.21,-.12],[-.21,.02],[.21,.02],[.21,-.12],[.15,-.12],[.15,-1]],
      0x9b958a,2.4,2,x,undefined,false,undefined,0,top)
  }
  supports(a,z,d=>support(b,d,[0,gapAt(c,d)],near(d)+.2,far(d)-.2))
}
// Halfway to the next road where that is close, and no further than the
// retaining walls of other cuts.
function wallAt(c:Course,d:number,side:number){
  const own=side<0?0:gapAt(c,d)
  const next=Math.min(...mappedAxes(c,d).map(x=>(x-own)*side).filter(x=>x>1))
  return Math.min(2.83,next/2)
}
export function mappedPoints(b:Batch,a:number,z:number){
  for(const p of mappedPlan(b.course)?.points??[])if(p.toe>=a&&p.toe<z)junction(b,p.toe,p.end,p.main,p.branch)
}
