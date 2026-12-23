import type {Course} from '../course.ts'
import {mix,smoothstep} from '../lines.ts'
import {ballast} from './ballast.ts'
import {aerial} from './catenary.ts'
import type {Batch} from './geometry.ts'
import {guroLayout} from './guro-yard.ts'
import {hanLayout} from './han.ts'
import {onMap} from './mapped-roads.ts'
import {bankFoot} from './rail-ground.ts'
import {railCentre} from './turnout.ts'
import {vergeLand} from './verge.ts'
import {roadAxes} from './wayside.ts'
import {yongsanNorthAxes} from './yongsan-north-yard.ts'

// Mapped sidings stop short of the player's formation, where the generic
// scenery would foul a passing train. Follow the map from the last piece that
// is drawn to the point where the siding joins a running road, or to where it
// moves clear again. The track is laid on the player's own centre line, so
// both ends meet.
export type Join={
  // Distance along the course and offset to the right of travel.
  points:[d:number,x:number][]
  // Height above the running rails at either end.
  rise:[number,number]
  side:number
  merges:boolean
}
export type Piece={x:number,z:number,u:number,v:number,y:number,h:number}
export interface YardMap{
  yards:Record<string,number[][]>
  // The scenery piece of a mapped row, unless something else replaces it.
  shown(row:number[]):Piece|undefined
  // Left out because of the player's own clearance, not for a model.
  fouls(row:number[]):boolean
}

// Yards with a model of their own bring all their roads together.
function modelled(c:Course,d:number){
  const st=c.nearest(d)
  return onMap(c,d)||!!hanLayout(c,d)||!!yongsanNorthAxes(c,d)||!!guroLayout(c,d)||
    c.line.code.startsWith('K1')&&st.stop.code==='139'&&Math.abs(d-st.d)<500
}
// The running road nearest to a siding on this side.
const outermost=(roads:number[],side:number)=>side<0?Math.min(...roads):Math.max(...roads)
const edgeRoad=(c:Course,d:number,side:number)=>outermost(roadAxes(c,d,false),side)
function around(map:YardMap,x:number,z:number){
  const out:number[][]=[]
  for(let i=Math.floor((x-10)/250);i<=Math.floor((x+10)/250);i++)
    for(let j=Math.floor((z-10)/250);j<=Math.floor((z+10)/250);j++)
      for(const row of map.yards[i+','+j]??[])if(row[0]===x&&row[1]===z||row[2]===x&&row[3]===z)out.push(row)
  return out
}
function project(c:Course,x:number,z:number,d:number){
  for(let i=0;i<5;i++){
    const p=c.frame(d)
    d+=(x-p.x)*p.dx+(z-p.z)*p.dz
  }
  const p=c.frame(d)
  return {d,x:((z-p.z)*p.dx-(x-p.x)*p.dz)*c.layoutSign(d),y:p.y}
}

/** Joins which leave the drawn sidings in one 250 m tile. `roads` gives the
 * centres of the running roads in a cross section. */
export function yardJoins(c:Course,map:YardMap,i:number,j:number,near:number,roads:(d:number)=>number[]):Join[]{
  const out:Join[]=[]
  for(const row of map.yards[i+','+j]??[]){
    const mid=project(c,(row[0]+row[2])/2,(row[1]+row[3])/2,near)
    if(mid.d<0||mid.d>c.length||Math.min(...roads(mid.d).map(x=>Math.abs(x-mid.x)))>17)continue
    const piece=map.shown(row)
    if(!piece)continue
    for(const end of [0,1]){
      const x=end?piece.u:piece.x,z=end?piece.v:piece.z,level=end?piece.h:piece.y
      const others=around(map,x,z).filter(r=>r!==row)
      if(!others.length||others.some(r=>map.shown(r)))continue
      const start=project(c,x,z,mid.d)
      if(Math.abs(level+.58-start.y)>1.6)continue
      if(modelled(c,start.d))continue
      const here=roads(start.d),first=here.reduce((p,q)=>Math.abs(q-start.x)<Math.abs(p-start.x)?q:p)
      const side=Math.sign(start.x-first)
      const heading=Math.sign(start.d-project(c,end?piece.x:piece.u,end?piece.z:piece.v,mid.d).d)
      // Only a siding outside of every road can be joined at the edge.
      if(!side||!heading||here.some(q=>(q-first)*side>.5))continue
      const outside=(d:number,x:number)=>(x-outermost(roads(d),side))*side
      const points:[number,number][]=[[start.d,start.x]]
      let from=row,at=[x,z],rise=0,merges=false,done=false
      for(let n=0;n<24&&!done;n++){
        const next=around(map,at[0],at[1]).filter(r=>r!==from&&map.fouls(r))
          .map(r=>({r,to:r[0]===at[0]&&r[1]===at[1]?[r[2],r[3]]:[r[0],r[1]]}))
          .map(o=>({...o,p:project(c,o.to[0],o.to[1],points.at(-1)![0])}))
          .filter(o=>(o.p.d-points.at(-1)![0])*heading>.5)
        if(!next.length||modelled(c,points.at(-1)![0]))break
        // At a switch take the leg towards the running road.
        const {r,to,p}=next.reduce((a,b)=>outside(b.p.d,b.p.x)<outside(a.p.d,a.p.x)?b:a)
        // Beside a platform the running road itself can swing out to meet it.
        const [d0,x0]=points.at(-1)!,steps=Math.ceil(Math.abs(p.d-d0)/2)
        let meet:number|undefined
        for(let k=1;k<=steps&&meet===undefined;k++){
          const d=d0+(p.d-d0)*k/steps
          if(outside(d,x0+(p.x-x0)*k/steps)<1.7)meet=d
        }
        if(meet!==undefined){
          // The last metre and a half closes at the angle of a turnout.
          const blade=meet+16*heading
          if(modelled(c,blade))break
          points.push([blade,outermost(roads(blade),side)]);merges=done=true
        }else{
          points.push([p.d,p.x])
          const again=around(map,to[0],to[1]).filter(q=>q!==r).map(q=>map.shown(q)).find(Boolean)
          if(again){
            rise=(again.x===to[0]&&again.z===to[1]?again.y:again.h)+.58-p.y
            done=true
          }
        }
        from=r;at=to
      }
      if(!done)continue
      // Two ends of the same stretch find each other. Keep the first.
      if(!merges&&heading<0)continue
      const lift=level+.58-start.y
      if(heading<0)points.reverse()
      out.push({points,rise:heading<0?[rise,lift]:[lift,rise],side,merges})
    }
  }
  return out
}

/** Offset of a join at d, on a smooth curve through the mapped points. */
export function joinOffset({points:p}:Join,d:number){
  const n=p.length
  if(d<=p[0][0])return p[0][1]
  if(d>=p[n-1][0])return p[n-1][1]
  let j=1
  while(p[j][0]<d)j++
  const [a,x]=p[j-1],[z,y]=p[j]
  const slope=(i:number)=>(p[i][1]-p[i-1][1])/(p[i][0]-p[i-1][0])
  const tangent=(i:number)=>i<=0?slope(1):i===n-1?slope(n-1):(slope(i)+slope(i+1))/2
  const u=(d-a)/(z-a),v=1-u
  return x+(y-x)*u*u*(3-2*u)+(z-a)*u*v*(v*tangent(j-1)-u*tangent(j))
}
const span=(j:Join)=>[j.points[0][0],j.points.at(-1)![0]] as const

// Where the 2 km from reach on comes closest to the middle of a tile. The
// answers must not depend on which section asks first.
function closest(c:Course,i:number,j:number,reach:number){
  let best=Infinity,at=0
  for(let n=0;n<=33;n++){
    const d=Math.min(c.length,reach*2000+n*60),p=c.frame(d)
    const r=(p.x-i*250-125)**2+(p.z-j*250-125)**2
    if(r<best){best=r;at=d}
  }
  return at
}
const cache=new WeakMap<Course,Map<string,Join[]>>()
/** Joins that touch the stretch from a to z. None before the land is loaded. */
export function joinsBetween(c:Course,a:number,z:number):Join[]{
  const land=vergeLand.get(c)
  if(!land?.joins)return []
  let tiles=cache.get(c)
  if(!tiles)cache.set(c,tiles=new Map())
  const out:Join[]=[],seen=new Set<string>()
  for(let n=Math.floor((a-330)/60);n*60<=z+330;n++){
    const d=n*60
    if(d<0||d>c.length||c.tunnel(d))continue
    const p=c.frame(d),u=Math.floor(p.x/250),v=Math.floor(p.z/250)
    for(let i=u-1;i<=u+1;i++)for(let j=v-1;j<=v+1;j++){
      // A line can come back to the same tile. Distances tell them apart.
      const reach=Math.floor(d/2000),id=i+','+j+'@'+reach
      if(seen.has(id))continue
      seen.add(id)
      let list=tiles.get(id)
      if(!list)tiles.set(id,list=land.joins(i,j,closest(c,i,j,reach)))
      for(const join of list){
        const [from,to]=span(join)
        if(from<z&&to>a&&!out.some(o=>Math.abs(o.points[0][0]-from)<.01&&o.side===join.side&&o.points.length===join.points.length))out.push(join)
      }
    }
  }
  return out
}
/** Offsets of the joins at d, as far as the blades of the points. */
export function joinAxes(c:Course,d:number){
  return joinsBetween(c,d,d+.01).filter(j=>Math.abs(joinOffset(j,d)-edgeRoad(c,d,j.side))>.05).map(j=>joinOffset(j,d))
}
const riseAt=(j:Join,d:number)=>mix(j.rise[0],j.rise[1],smoothstep(...span(j),d))
/** Widen a row of masts to take in the joins, with their own wires where
 * they are clear of the running road. */
export function withJoins(c:Course,d:number,rails:number[],left:number,right:number){
  for(const j of joinsBetween(c,d,d+.01)){
    // A siding that climbs away has wires at its own height.
    if(Math.abs(riseAt(j,d))>.4)continue
    const x=joinOffset(j,d)
    if(Math.abs(x-edgeRoad(c,d,j.side))>1.5)rails=[...rails,x]
    if(j.side<0)left=Math.min(left,x-2.5)
    else right=Math.max(right,x+2.5)
  }
  return {rails,left,right}
}
/** Where walls and fences on one side make room for a join. */
export function joinOpenings(c:Course,a:number,z:number,side:number):[number,number][]{
  return joinsBetween(c,a,z).filter(j=>j.side===side).map(span).map(([p,q])=>[Math.max(a,p-2),Math.min(z,q+2)])
}

export function drawJoins(b:Batch,a:number,z:number){
  const c=b.course,g=railCentre(c.line.train.gauge),stone=ballast(b.kit)
  for(const join of joinsBetween(c,a,z)){
    const [first,last]=span(join),from=Math.max(a,first),to=Math.min(z,last)
    if(to-from<.05)continue
    const x=(d:number)=>joinOffset(join,d)
    const rise=(d:number)=>riseAt(join,d)
    const height=(d:number,_x:number,y:number)=>y+rise(d)
    // One bed as far as the running road, on a bank or wall down to the ground.
    const edge=(d:number)=>x(d)+join.side*2.44,road=(d:number)=>edgeRoad(c,d,join.side),inner=(d:number)=>road(d)+join.side*1.6
    const centre=(d:number)=>(edge(d)+inner(d))/2,half=(d:number)=>Math.max(.02,Math.abs(edge(d)-inner(d))/2)
    b.sweep('stone',from,to,[[-1,-3.32],[-1,-.53],[1,-.53],[1,-3.32]],0x8b8069,1.54,1.6,
      centre,undefined,false,half,0,bankFoot(b,centre,half,3.32))
    b.sweep(stone,from,to,[[-2.13,-.56],[-1.41,-.258],[1.41,-.258],[2.13,-.56]],0xaba08f,1.8,1.28,x,undefined,false,undefined,0,height)
    for(const q of [-g,g]){
      b.sweep('grime',from,to,[[q-.067,-.163],[q-.014,-.14],[q-.014,-.018],[q+.014,-.018],[q+.014,-.14],[q+.067,-.163]],
        0x6e4632,1,1.25,x,undefined,false,undefined,0,height)
      b.sweep('chrome',from,to,[[q-.034,-.019],[q-.0335,0],[q+.0335,0],[q+.034,-.019]],
        0xcac8bb,1,1.25,x,undefined,false,undefined,0,height)
    }
    for(let i=Math.ceil(from/.625);i*.625<to;i++){
      const d=i*.625,q=x(d)
      if(Math.abs(q-road(d))<1.3)continue
      const yaw=Math.atan((x(d+.3)-x(d-.3))/.6)
      b.box('sleeper',d,q,-.215+rise(d),2.41,.121,.23,0x9b9489,-yaw)
    }
    if(Math.max(...join.rise.map(Math.abs))<=.4)aerial(b,from,to,x)
    else for(const y of [5.19,5.98])b.sweep('steel',from,to,[[-.02,y],[.02,y]],0x443d34,1,3,x,undefined,false,undefined,0,height)
  }
}
