import {ExtrudeGeometry,Path,Shape,ShapeGeometry,Vector2} from 'three'
import type {Course} from '../course.ts'
import {PI,type Batch} from './geometry.ts'

// Tunnel sections read off cab video at five-second steps. The fractions run
// between station centres and carry about 2% of error, since they are timed
// rather than measured. Stretches not listed keep the box with centre piers.
// See docs/seoul-shinbundang-platforms.md and docs/seoul-gtx-platforms.md.
//   arch     both roads under one vault
//   divided  a continuous wall between the roads
//   ring     each road in a round bore of its own
export type BoreForm='arch'|'divided'|'ring'
type Row=readonly [route:string,from:string,to:string,start:number,end:number,form:BoreForm]
const rows:readonly Row[]=[
  // te6Zs1Dt26g
  ['Kg','신사','논현',0,.42,'arch'],
  ['Kg','신사','논현',.42,1,'divided'],
  ['Kg','논현','신논현',0,.83,'divided'],
  ['Kg','신논현','강남',.01,.8,'arch'],
  ['Kg','강남','양재',.015,.88,'arch'],
  ['Kg','양재','양재시민의숲',.03,.89,'arch'],
  ['Kg','양재시민의숲','청계산입구',.01,.95,'arch'],
  ['Kg','청계산입구','판교',.003,.89,'arch'],
  ['Kg','청계산입구','판교',.955,.978,'arch'],
  ['Kg','판교','정자',.3,.91,'arch'],
  ['Kg','정자','미금',.035,.23,'arch'],
  ['Kg','정자','미금',.23,.28,'divided'],
  ['Kg','정자','미금',.28,.94,'arch'],
  ['Kg','미금','동천',0,.94,'arch'],
  ['Kg','동천','수지구청',0,.92,'arch'],
  ['Kg','수지구청','성복',0,.94,'arch'],
  ['Kg','성복','상현',0,.95,'arch'],
  ['Kg','상현','광교중앙',.003,.63,'arch'],
  ['Kg','광교중앙','광교',.26,.49,'arch'],
  // SkpbnbSmwIE
  ['KoS','동탄','구성',.13,.97,'arch'],
  ['KoS','구성','성남',.03,.77,'arch'],
  ['KoS','구성','성남',.77,1,'ring']
]
export type Bore={a:number,z:number,form:BoreForm}
const cache=new WeakMap<Course,Bore[]>()
const none:Bore[]=[]
export function surveyedBores(c:Course):Bore[]{
  if(c.line.code!=='Kg'&&c.line.code!=='KoS')return none
  let out=cache.get(c)
  if(out)return out
  out=[]
  for(const [route,from,to,start,end,form] of rows){
    if(route!==c.line.code)continue
    const p=c.stations.find(s=>s.stop.name===from),q=c.stations.find(s=>s.stop.name===to)
    if(!p||!q)continue
    const u=p.d+(q.d-p.d)*start,v=p.d+(q.d-p.d)*end
    const [near,far]=p.d<q.d?[p,q]:[q,p]
    // The platforms keep their own boxes, with a short concourse end wall.
    const a=Math.max(Math.min(u,v),near.d+near.half+14),z=Math.min(Math.max(u,v),far.d-far.half-14)
    if(z>a)out.push({a,z,form})
  }
  out.sort((x,y)=>x.a-y.a)
  cache.set(c,out)
  return out
}
export function boreForm(c:Course,d:number):BoreForm|undefined{
  return surveyedBores(c).find(p=>d>=p.a&&d<p.z)?.form
}
export function boreEnds(c:Course){
  return surveyedBores(c).flatMap(p=>[p.a,p.z])
}
/** Block track cast into a level slab, as on both lines' cab footage. */
export function slabTrack(c:Course){
  return c.line.code==='Kg'||c.line.code.startsWith('Ko')
}
/** Low wall lamps under two open cable shelves, scaled from the rail gauge. */
export function lowFittings(c:Course){
  return c.line.code==='Kg'?{lamp:1.65,pitch:8}:c.line.code==='KoS'?{lamp:1.9,pitch:16}:undefined
}
export function wallFittings(b:Batch,a:number,z:number,sign:number,edge:(d:number)=>number,lean:number,fit:{lamp:number,pitch:number}){
  const each=(pitch:number,offset:number,draw:(d:number)=>void)=>{
    for(let i=Math.ceil((a-offset)/pitch);i*pitch+offset<z-1e-5;i++)draw(i*pitch+offset)
  }
  const line=(x:number,y:number,r:number,color:number)=>b.sweep('rubber',a,z,
    [[-sign*x-r,y],[-sign*x,y+r],[-sign*x+r,y],[-sign*x,y-r],[-sign*x-r,y]],color,1,3,edge)
  line(lean+.12,2.14,.045,0x2d2d2e)
  line(lean+.22,2.14,.036,0x3a3a3a)
  line(lean+.12,2.72,.045,0x2d2d2e)
  each(3,0,d=>{
    const x=edge(d)
    for(const y of [2.08,2.66])b.box('steel',d,x-sign*(lean+.15),y,.3,.044,.058,0x8c8a72)
  })
  each(fit.pitch,1.25,d=>{
    const x=edge(d)-sign*(lean+.07)
    b.box('steel',d,x,fit.lamp,.1,.15,1.3,0x555659)
    b.box('lamp',d,x-sign*.066,fit.lamp,.05,.092,1.2,0xe9eef5)
  })
}

type Plates={wall:ExtrudeGeometry,dark:ShapeGeometry}
const plates=new Map<string,Plates>()
function ringPlates(gap:number,side:number,r:number,cy:number):Plates{
  const key=[gap,side,r,cy].map(v=>v.toFixed(2)).join()
  let out=plates.get(key)
  if(out)return out
  const face=new Shape([[-side-.3,-.45],[gap+side+.3,-.45],[gap+side+.3,7],[-side-.3,7]].map(([x,y])=>new Vector2(x,y)))
  const low=Math.asin((cy+.38)/r),mouth=new Path()
  mouth.absarc(0,cy,r,-low,PI+low,false)
  mouth.closePath()
  face.holes.push(mouth)
  // The neighbouring mouth is a dark crescent clear of the player's rim.
  const rim=r+.24,crescent:Vector2[]=[]
  // The two rims cross at half the track spacing (equal radii within .24 m).
  const cut=Math.acos(Math.max(-1,Math.min(1,(rim*rim-gap*gap-r*r)/(2*gap*r))))
  const top=Math.min(cut,PI+low),at=(t:number,x:number,q:number)=>new Vector2(x+q*Math.cos(t),cy+q*Math.sin(t))
  for(let i=0;i<=28;i++)crescent.push(at(-low+(top+low)*i/28,gap,r))
  if(cut<PI){
    const e=crescent[crescent.length-1],turn=Math.atan2(e.y-cy,e.x),base=2*PI-cut
    for(let i=1;i<=16;i++)crescent.push(at(turn-2*turn*i/16,0,rim))
    if(base<PI+low)for(let i=1;i<=6;i++)crescent.push(at(base+(PI+low-base)*i/6,gap,r))
  }
  out={wall:new ExtrudeGeometry(face,{depth:.4,curveSegments:28,bevelEnabled:false}).translate(0,0,-.2),
    dark:new ShapeGeometry(new Shape(crescent))}
  plates.set(key,out)
  return out
}
/** The wall where the common box or vault divides into two round bores. */
export function ringWall(b:Batch,d:number,out:number,gap:number,side:number,r:number,cy:number){
  const {wall,dark}=ringPlates(gap,side,r,cy),p=b.frame(d),q=b.coord(d,0,0),u=b.coord(d,1,0)
  const hand=(u.x-q.x)*Math.cos(p.yaw)-(u.z-q.z)*Math.sin(p.yaw)<0?-1:1
  b.place(wall,'cement',d,0,0,hand,1,1,0x8f8c84)
  b.place(dark,'rubber',d+out*.215,0,0,hand,1,1,0x090b0d)
}
