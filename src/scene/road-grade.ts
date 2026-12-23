import type {Course} from '../course.ts'
import type {Clearance} from './clearance.ts'
import type {SeoulLand} from './seoul-land.ts'
import {cheongdamRoad} from './cheongdam.ts'
import {banghwaDeck} from './magok.ts'
import {metroDeckLevel} from './seoul-bridges.ts'
import {donghoApproach,hallimLevel,hanDeckFloor} from './han-crossings.ts'
import {gyeyangOverpass} from './arex-road.ts'
import {gyeongwonOverpass} from './gyeongwon-road.ts'
import {oksuRoadLevel} from './oksu-bank.ts'
import {ttukseomRoadLevel} from './ttukseom.ts'
import {campusLinks} from './campus.ts'
import {surveyRoads} from './road-survey.ts'
import {tealDepth,tealSpan} from './teal-overpass.ts'

// The DEM is coarser than a carriageway. Account for the high side of a
// hillside and river-bank cuts. Use an isotropic sample at shared nodes so
// even across a change of heading the next segment starts at the same Y.
function roadLevel(land:SeoulLand,x:number,z:number,width:number,c:Course){
  const ground=(x:number,z:number)=>land.roadBase?.(x,z)??land.ground(x,z)
  const y=ground(x,z)
  if(width<6)return y+.16
  const r=width*.56+2.2
  const high=Math.max(y,ground(x-r,z),ground(x+r,z),ground(x,z-r),ground(x,z+r))
  const level=Math.min(y+3.4,high)+.29
  if(level>=6.21)return level
  // Only raise roads in a rendered river rectangle. Reclaimed land in
  // Incheon can be below the Han waterline without touching any river.
  for(const [start,end] of c.track.water??[]){
    const p=c.frame((start+end)/2)
    const dx=x-p.x,dz=z-p.z
    if(Math.abs(dx*p.dx+dz*p.dz)<(end-start)/2+550&&Math.abs(dz*p.dx-dx*p.dz)<1800)
      return Math.max(level,Math.min(6.21,c.frame(start).y-2.34,c.frame(end).y-2.34))
  }
  return level
}

// OSM 315423463/1506939316 (Ichon-ro) and 315423445 (Noryangjin-ro
// 17-gil). The DEM contains the rail cut. The generic 3.8 m lift leaves
// gaps when the centre segments are rejected by railway clearance.
// Estimate a shared deck height above the portals and taper to road grade
// using the existing ramp weights at each node, even across tile borders.
export function hanOverpass(c:Course,x:number,z:number,lift:number){
  // The road curves around the west corner of Yeongdeungpo station.
  // The ordinary 3.8 m uplift would send cars through the low islands.
  // Follow the two approach spans out to where the divided roads meet.
  if(lift&&x>=-6639&&x<=-6163&&z>=5625&&z<=5762&&c.line.code.startsWith('K1')){
    const level=25.9-.052*Math.max(0,x+6236,-6457-x)
    if(level>19.2)return level
  }
  const h=c.track.han
  if(!h||!lift)return
  // Start the descent beyond the outer running tracks, while still
  // on the long approach spans. Horizontal distances are map estimates.
  if(x>=-1840&&x<=-1680&&z>=4522&&z<=4658)
    return c.frame(h.north-c.dir*177).y+9.6-.14*Math.max(0,-1808-x,x+1751)
  if(x>=-3018&&x<=-2787&&z>=5603&&z<=5737)
    return c.frame(h.south+c.dir*350).y+9.6-.14*Math.max(0,-2960-x,x+2891)
}

export type Roads=Record<string,number[][]>
const surveyed=new WeakMap<number[][],number[][]>()
export function corrected(rows:number[][]){
  let result=surveyed.get(rows)
  if(!result){result=surveyRoads(rows);surveyed.set(rows,result)}
  return result
}

type Point={
  local:boolean,over?:boolean,base:number,cap:number,fixed?:number,floor:number,y:number,eased:number,queued:boolean,
  links:{to:Point,drop:number}[]
}
type Grade={a:number,b:number,upper:boolean,overpass:boolean,roof:number}
type Edge={first:Point,last:Point,initial:Grade,profile?:Grade}

const levels=new WeakMap<SeoulLand,RoadGrade>()
export function roadGrade(c:Course,land:SeoulLand,clearance:Clearance,roads:Roads){
  let grade=levels.get(land)
  if(!grade||grade.roads!==roads||grade.c!==c||grade.clearance!==clearance){
    grade=new RoadGrade(c,land,clearance,roads)
    levels.set(land,grade)
  }
  return grade
}

export class RoadGrade{
  readonly c:Course
  private land:SeoulLand
  readonly clearance:Clearance
  readonly roads:Roads
  private ready=false
  private cuts=new Map<number,number>()
  private points=new Map<string,Point>()
  private edges=new WeakMap<number[],Edge>()
  constructor(c:Course,land:SeoulLand,clearance:Clearance,roads:Roads){
    this.c=c;this.land=land;this.clearance=clearance;this.roads=roads
  }
  private node(x:number,z:number){
    const key=x+','+z
    let node=this.points.get(key)
    if(!node){
      node={local:true,base:-Infinity,cap:Infinity,floor:-Infinity,y:-Infinity,eased:0,queued:false,links:[]}
      this.points.set(key,node)
    }
    return node
  }
  private edge(r:number[]):Edge{
    const seen=this.edges.get(r)
    if(seen)return seen
    const [x,z,u,v,w,bridge,,,freeway]=r
    const c=this.c,land=this.land
    const first=this.node(x,z),last=this.node(u,v)
    const length=Math.hypot(u-x,v-z)
    let roof=this.clearance.floor((x+u)/2,(z+v)/2,w,length,-Math.atan2(u-x,v-z))
    const banghwa=c.line.code==='Ke'?banghwaDeck(r):undefined
    let upper=false,deck=0
    const initialLevel=(p:Point,i:number,x:number,z:number)=>{
      const lift=r[14+i]??0
      const level=roadLevel(land,x,z,w,c)
      const han=hanOverpass(c,x,z,lift)
      const box=cheongdamRoad(c,r,x,z,level+.1*lift)
      if(han!==undefined)deck++
      if(box!==undefined&&i===0)upper=true
      const local=box??(han===undefined?level+.1*lift:level+(han-level)*lift/38)
      const y=bridge?Math.max(local,hanDeckFloor(c,r,x,z)??local):local
      const metro=metroDeckLevel(c,r,x,z)??donghoApproach(c,r,x,z)??oksuRoadLevel(c,r,x,z)??ttukseomRoadLevel(c,r,x,z)
      if(metro!==undefined)roof=-Infinity
      const fixed=metro??hallimLevel(r,x,z)??(banghwa?(i?banghwa.end:banghwa.y):box!==undefined&&z>=3950&&z<=4780?box:undefined)
      if(fixed!==undefined){p.cap=Math.min(p.cap,fixed);p.fixed=fixed}
      if((bridge||han!==undefined)&&lift===38)p.floor=Math.max(p.floor,y)
      p.base=Math.max(p.base,fixed??y)
      return y
    }
    const a=initialLevel(first,0,x,z),b=initialLevel(last,1,u,v)
    const gyeyang=gyeyangOverpass(c,r),gw=gyeyang||gyeongwonOverpass(c,r)
    const overpass=!!bridge&&(deck===2||gw)
    if(roof!==-Infinity){
      // The wide street and its side roads east of Sinnae run over a
      // shallow tunnel. The low DEM south of the portal would otherwise
      // put the approach on the wrong side of the vault. Allow roughly
      // 12 m above rail level for the bore, soil cover and roadway slab.
      // OSM 1227652835 west of Maseok's east portal. In November 2025
      // the lane ran across the field above the bore, open to the sky.
      // https://map.kakao.com/?panoid=1202946488&pan=354.6&map_attribute=ROADVIEW
      const gyeongchun=c.line.code.startsWith('Kf')
      // The Gyeongui and Jungang mains keep to the ground. A road bridge
      // there spans the tracks unless they stand on a tall viaduct.
      const level=/^K[cf]/.test(c.line.code)
      const maseok=gyeongchun&&x===31118&&z===-10086&&u===31119&&v===-10112
      if(maseok||gyeongchun&&x>=11310&&x<=11460&&z>=-6188&&z<=-6020){
        const top=roof+(maseok?4:5.65)
        first.fixed=Math.max(first.fixed??-Infinity,top)
        last.fixed=Math.max(last.fixed??-Infinity,top)
        first.cap=first.fixed
        last.cap=last.fixed
      }else if(!gw&&!tealSpan(r)&&roof>=Math.max(a,b)+(bridge&&!overpass&&!upper?level?10.5:5.5:9.1)){
        // A road under a viaduct must not be promoted onto the tracks.
        first.cap=Math.min(first.cap,roof-9.1)
        last.cap=Math.min(last.cap,roof-9.1)
      }else if(bridge||Math.min(a,b)>=roof){
        const floor=roof+(gyeyang?4.2:overpass||upper?1.88:tealSpan(r)?tealDepth:.86)
        first.floor=Math.max(first.floor,floor)
        last.floor=Math.max(last.floor,floor)
        if(level&&bridge)first.over=last.over=true
      }
    }
    if(w>=6||bridge||roof!==-Infinity)first.local=last.local=false
    // Ease the climb where the narrow field lane levels off at the T.
    const crest=w===5&&x>=31100&&x<=31135&&z>=-10140&&z<=-10025&&c.line.code.startsWith('Kf')
    const rate=freeway?.055:bridge||w>=12||crest?.07:w>=6?.085:.115
    const drop=length*rate
    first.links.push({to:last,drop})
    last.links.push({to:first,drop})
    const edge={first,last,initial:{a,b,upper,overpass,roof}}
    this.edges.set(r,edge)
    return edge
  }
  private solve(){
    if(this.ready)return
    this.ready=true
    const c=this.c
    const cells=new Set<string>(),bridges=new Set<string>()
    if(c.length){
      // Only 5x5 cells are rendered at street level. Include a one-cell
      // margin for camera offsets and ramps beyond the visible boundary.
      let last=''
      for(let d=0;d<=c.length;d+=50){
        if(c.tunnel(d))continue
        const p=c.frame(d),u=Math.floor(p.x/250),v=Math.floor(p.z/250)
        if(last===u+','+v)continue
        last=u+','+v
        for(let i=u-3;i<=u+3;i++)for(let j=v-3;j<=v+3;j++)cells.add(i+','+j)
        for(let i=u-9;i<=u+9;i++)for(let j=v-9;j<=v+9;j++)bridges.add(i+','+j)
      }
    }else for(const key in this.roads)cells.add(key)
    for(const key of bridges){
      if(cells.has(key))continue
      const source=this.roads[key]
      if(!source)continue
      for(const row of source)if(row[5]&&row[4]>=7)this.edge(row)
    }
    for(const key of cells){
      const source=this.roads[key]
      if(!source)continue
      const rows=corrected(source)
      for(let n=0;n<rows.length;n++){
        if(campusLinks.has(rows[n]))continue
        const edge=this.edge(rows[n])
        if(rows[n]!==source[n])this.edges.set(source[n],edge)
      }
    }
    // Solve the two grade envelopes across the connected roads. Carry
    // ceilings down from underpasses first, then extend each climb from
    // the high end so it can never displace that ceiling further away.
    const queue=[...this.points.values()]
    for(const p of queue){
      p.queued=true
      // Local streets contour the hillside. A full arterial fill here
      // creates a false viaduct across every low point in a village.
      p.cap=Math.min(p.cap,Math.max(3,p.base,p.floor)+(p.local?.5:11))
      if(p.over)p.cap=Math.max(p.cap,p.floor)
    }
    for(let n=0;n<queue.length;n++){
      const p=queue[n]
      p.queued=false
      for(const {to,drop} of p.links){
        const cap=to.over?Math.max(p.cap+drop,to.floor):p.cap+drop
        if(to.cap<=cap)continue
        to.cap=cap
        if(!to.queued){queue.push(to);to.queued=true}
      }
    }
    queue.length=0
    for(const p of this.points.values()){
      p.queued=true
      p.y=p.fixed??Math.min(p.cap,Math.max(p.base,p.floor))
      queue.push(p)
    }
    for(let n=0;n<queue.length;n++){
      const p=queue[n]
      p.queued=false
      for(const {to,drop} of p.links)if(to.fixed===undefined&&to.y<p.y-drop){
        to.y=p.y-drop
        if(!to.queued){queue.push(to);to.queued=true}
      }
    }
    // Ease slope changes at shared nodes. Move at most halfway to a
    // feasible neighbour average so that moving both ends together
    // cannot exceed the grade limit. Keep surveyed deck anchors fixed.
    for(const p of this.points.values()){
      p.eased=p.y
      if(p.fixed!==undefined||p.links.length<2)continue
      let lo=p.floor,hi=p.cap,sum=0,weight=0
      for(const {to,drop} of p.links){
        lo=Math.max(lo,to.y-drop)
        hi=Math.min(hi,to.y+drop)
        const w=1/Math.max(.05,drop)
        sum+=w*to.y
        weight+=w
      }
      if(lo<hi)p.eased=.5*(p.y+Math.min(hi,Math.max(lo,sum/weight)))
    }
    for(const p of this.points.values())p.y=p.eased
  }
  original(row:number[]){return this.edge(row).initial}
  // A tilted road over the 32 m terrain triangles may intersect the
  // high side even with both endpoints above the sampled DEM. Cut only
  // the triangles touched by the lanes and never lift terrain to a deck.
  private cutCells=new Set<string>()
  private shaped=new Set<number>()
  private cutTile(i:number,j:number){
    const key=i+','+j
    if(this.cutCells.has(key))return
    this.cutCells.add(key)
    const rows=this.roads[key]
    if(!rows)return
    for(const row of corrected(rows)){
      if(!this.edges.has(row))continue
      const [x,z,u,v,w]=row
      const {a,b,roof}=this.profile(row)
      if(roof>Math.min(a,b)-.7&&roof<Math.max(a,b)+9.1-1e-6)continue
      const dx=u-x,dz=v-z,len=Math.hypot(dx,dz)
      if(len<1)continue
      const slope=(b-a)/(len*len),count=2*Math.ceil(len/16)
      for(let n=0;n<=count;n++)for(let side=-1;side<=1;side++){
        const t=n/count,r=side*w*.5/len
        const px=x+t*dx-r*dz,pz=z+t*dz+r*dx
        const i=Math.floor(px/32),j=Math.floor(pz/32)
        for(let k=i;k<=i+1;k++)for(let l=j;l<=j+1;l++){
          const cap=a+((k*32-x)*dx+(l*32-z)*dz)*slope-.12
          const index=k*65536+l
          if(cap<(this.cuts.get(index)??Infinity))this.cuts.set(index,cap)
        }
      }
    }
  }
  cut(x:number,z:number,base:number){
    const u=Math.floor(x/1024),v=Math.floor(z/1024),id=u*65536+v
    if(!this.shaped.has(id)){
      this.solve()
      this.shaped.add(id)
      // Include roads in the adjoining cell before any shared 32 m
      // vertex is cached. Each road tile is carved once per course.
      for(let i=Math.floor((u*1024-96)/250);i<=Math.floor((u*1024+1120)/250);i++)
        for(let j=Math.floor((v*1024-96)/250);j<=Math.floor((v*1024+1120)/250);j++)this.cutTile(i,j)
    }
    // Restore the field flattened by the coarse portal cut. Follow the
    // lane's maximum grade to either side, keeping the mouth exposed.
    // The same road ceiling as elsewhere trims the 32 m triangles.
    if(Math.abs(x-31119)<180&&Math.abs(z+10100)<180&&this.c.line.code.startsWith('Kf')){
      const field=95.5-.13*Math.max(0,Math.hypot(x-31119,z+10100)-30)
      const dx=x-31167,dz=z+10131
      const across=Math.abs(.588*dx+.809*dz),inside=.588*dz-.809*dx
      const mouth=76+.84*Math.max(0,Math.max(across,inside)-12)
      base=Math.max(base,Math.min(field,mouth))
    }
    const carved=Math.min(base,this.cuts.get(x/32*65536+z/32)??base)
    // Do not extend the adjacent hillside's street grade below the
    // six level Oksu apron vertices. It cuts a false trench up to 4 m
    // deep through the steps and through Hallimmal-gil itself.
    if(x>=3456&&x<=3520&&z>=2688&&z<=2752){
      const line=this.c.line.code
      if(x<=3488&&(line==='K3'||line==='Kc'))return Math.min(base,13.14)
      // The Line 3 cut reaches the east end of the street in two cells.
      if(x===3520&&z>=2720&&line==='K3')return Math.max(carved,12.45)
    }
    return carved
  }
  // A distant row may be outside the solved tiles. Looking it up must
  // never add a new edge to the already graded network.
  knownHeight(x:number,z:number){
    this.solve()
    const h=this.points.get(x+','+z)?.y
    return h!==-Infinity?h:undefined
  }
  known(row:number[]){
    this.solve()
    return this.edges.has(row)?this.profile(row):undefined
  }
  profile(row:number[]){
    this.solve()
    const e=this.edge(row)
    return e.profile??={...e.initial,a:e.first.y===-Infinity?e.initial.a:e.first.y,b:e.last.y===-Infinity?e.initial.b:e.last.y}
  }
}
