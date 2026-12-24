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
  // Frames 58485 and 58486: an open vault over the crossover, then piers.
  ['Kg','판교','정자',0,.065,'arch'],
  ['Kg','판교','정자',.3,.91,'arch'],
  ['Kg','정자','미금',.035,.23,'arch'],
  ['Kg','정자','미금',.23,.28,'divided'],
  ['Kg','정자','미금',.28,.94,'arch'],
  ['Kg','미금','동천',0,.94,'arch'],
  ['Kg','동천','수지구청',0,.92,'arch'],
  ['Kg','수지구청','성복',0,.94,'arch'],
  ['Kg','성복','상현',0,.95,'arch'],
  ['Kg','상현','광교중앙',.003,.63,'arch'],
  // Frames 58664 to 58673: close wall piers, then an open crossover hall.
  ['Kg','광교중앙','광교',0,.13,'divided'],
  ['Kg','광교중앙','광교',.19,.49,'arch'],
  // Close buttresses up to the mouth (2460 to 2490 s) read as a wall.
  ['Kg','광교중앙','광교',.5,.657,'divided'],
  // cDKVLZ-aFDw, seen through a side window facing the opposite road. No pier
  // ever crosses the view; close walls and passing trains set the limits.
  ['Ko','운정중앙','킨텍스',.004,.93,'arch'],
  ['Ko','킨텍스','대곡',.008,.915,'arch'],
  ['Ko','킨텍스','대곡',.915,.97,'divided'],
  ['Ko','대곡','연신내',.006,.55,'arch'],
  ['Ko','대곡','연신내',.55,.585,'divided'],
  ['Ko','대곡','연신내',.585,.93,'arch'],
  ['Ko','연신내','서울역',.008,.935,'arch'],
  ['KoS','수서','성남',.015,.185,'arch'],
  ['KoS','수서','성남',.185,.345,'divided'],
  ['KoS','수서','성남',.345,.955,'arch'],
  ['KoS','수서','성남',.955,1,'ring'],
  // SkpbnbSmwIE and cDKVLZ-aFDw together. The first is timed evenly, so its
  // slow run into Seongnam is taken from the second.
  ['KoS','성남','구성',0,.055,'ring'],
  ['KoS','성남','구성',.055,.96,'arch'],
  ['KoS','구성','동탄',.03,.87,'arch']
]
export type Bore={a:number,z:number,form:BoreForm}
const cache=new WeakMap<Course,Bore[]>()
const none:Bore[]=[]
export function surveyedBores(c:Course):Bore[]{
  if(!rows.some(([route])=>route===c.line.code))return none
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
/** Sinsa to Gangnam opened in 2022: paler walls, and lamps at half the spacing
 * (cab frames 58319 to 58345 against 58493 to 58505). */
export function northernKg(c:Course,d:number){
  if(c.line.code!=='Kg')return false
  const p=c.stations.find(s=>s.stop.name==='신사'),q=c.stations.find(s=>s.stop.name==='강남')
  return !!p&&!!q&&(d-q.d)*(p.d-q.d)>0
}
/** Low wall lamps, with cable shelves above them where the footage has any. */
export type Fittings={lamp:number,pitch:number,shelves:boolean}
export function lowFittings(c:Course,d:number):Fittings|undefined{
  // Shinbundang heights are scaled from the rail gauge. The GTX pitches come
  // from how often a lamp falls inside the side window.
  if(c.line.code==='Kg')return {lamp:1.65,pitch:northernKg(c,d)?4:8,shelves:true}
  if(c.line.code==='Ko')return {lamp:1.65,pitch:20,shelves:true}
  if(c.line.code==='KoS')return {lamp:1.9,pitch:boreForm(c,d)==='arch'?48:16,shelves:false}
  return undefined
}
export function wallFittings(b:Batch,a:number,z:number,sign:number,edge:(d:number)=>number,lean:number,fit:Fittings){
  const each=(pitch:number,offset:number,draw:(d:number)=>void)=>{
    for(let i=Math.ceil((a-offset)/pitch);i*pitch+offset<z-1e-5;i++)draw(i*pitch+offset)
  }
  const line=(x:number,y:number,r:number,color:number)=>b.sweep('rubber',a,z,
    [[-sign*x-r,y],[-sign*x,y+r],[-sign*x+r,y],[-sign*x,y-r],[-sign*x-r,y]],color,1,3,edge)
  if(fit.shelves){
    line(lean+.12,2.14,.045,0x2d2d2e)
    line(lean+.22,2.14,.036,0x3a3a3a)
  }
  line(lean+.12,2.72,.045,0x2d2d2e)
  if(fit.shelves)each(3,0,d=>{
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
