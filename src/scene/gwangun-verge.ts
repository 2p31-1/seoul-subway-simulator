import type {Course} from '../course.ts'
import {ballast} from './ballast.ts'
import {type Batch,random} from './geometry.ts'
import {sangbongVillas} from './sangbong-villas.ts'
import {tree} from './seoul-facades.ts'
import {onStreet} from './street-finish.ts'
import {acousticPanel,vergeLand} from './verge.ts'
import {gapAt} from './way.ts'

// East side of the Gwangun University–Sangbong link, from the window view
// DRWXtPhUCZU 00:30–03:30. Metres run from Gwangun University and are read
// from the running time, so ends and offsets are estimates.
const shrubs=[[86,515],[665,708],[1150,1290],[1545,2107]]
const pines=[[390,515],[1545,2107],[2445,2635]]
// Just short of the stream bridge, whose yellow rail follows it in the view.
const hut=985
// Louvres on the green sheds (04:09 in the video).
const vents=[2321,2323.4,2328.6,2331]

// Teal frame over the road beside the line, with a screen along its back
// (02:24-02:45). It replaces the low wall of the cutting.
const cover=[1150,1470]
const origin=(c:Course)=>c.line.code==='KfG'?c.stations.find(s=>s.stop.name==='광운대')?.d:undefined

export function gwangunCover(c:Course,d:number,side:number){
  const from=origin(c)
  if(from===undefined||side!==c.dir*c.layoutSign(d))return false
  const u=(d-from)*c.dir
  // Nor does a wall stand before the switchgear house.
  return u>cover[0]&&u<cover[1]||Math.abs(u-hut)<24
}

function shed(b:Batch,from:number,near:number,far:number,side:number){
  const c=b.course,lo=Math.max(near,cover[0]),hi=Math.min(far,cover[1])
  if(hi<=lo)return
  const [a,z]=c.dir>0?[from+lo,from+hi]:[from-hi,from-lo]
  const edge=(d:number)=>side>0?gapAt(c,d):0
  const floor=(d:number)=>Math.max(-.5,c.surfaceLevel(d)-c.frame(d).y)
  // Profiles read outwards from the line, above the ground there.
  const strip=(key:string,points:[number,number][],color:number,tile=2.6)=>{
    const p=points.map(([x,y])=>[side*x,y] as [number,number])
    for(const q of [p,[...p].reverse()])b.sweep(key,a,z,q,color,tile,4,edge,undefined,false,undefined,from,
      (d,_,y)=>y===-9?-.6:floor(d)+y)
  }
  const teal=0x3f9c86
  // A siding on ballast runs below the roof (02:39), weeds grow along the
  // foot of the posts.
  strip('base',[[2.6,-9],[3.3,.06],[4.6,.06]],0x6f6d56)
  strip(typeof document==='undefined'?'base':ballast(b.kit),[[4.5,.06],[5,.3],[8.2,.3],[8.7,.06],[10,.06]],0xffffff)
  for(const x of [5.86,7.295])strip('steel',[[x-.035,.34],[x-.035,.5],[x+.035,.5],[x+.035,.34]],0x7a6a5c)
  strip(acousticPanel(b),[[9.5,.1],[9.5,3.2]],0xb7b39f,2.3)
  strip('steel',[[9.7,3.2],[9.7,6.3]],0x8f9a8c)
  strip('steel',[[3.2,6.15],[6.4,6.95],[9.9,6.3]],0x9aa79b)
  strip('steel',[[3.45,5.95],[3.45,6.2]],teal)
  for(const y of [3.25,4.8])strip('steel',[[9.6,y],[9.6,y+.12]],teal)
  for(let i=Math.ceil(lo/.65);i*.65<hi;i++){
    const d=from+c.dir*i*.65
    b.box('base',d,edge(d)+side*6.58,floor(d)+.29,2.4,.12,.24,0x8b867b)
  }
  for(let i=Math.ceil(lo/2.5);i*2.5<hi;i++){
    const d=from+c.dir*i*2.5,x=(o:number)=>edge(d)+side*o,y=floor(d)
    b.box('steel',d,x(9.4),y+1.65,.12,3.2,.14,0x8d9486)
    if(i%3)continue
    b.box('paint',d,x(3.45),y+3,.24,6.2,.24,teal)
    b.box('paint',d,x(9.55),y+4.7,.18,3.2,.2,teal)
    b.rod('paint',b.coord(d,x(3.45),y+6.05),b.coord(d,x(6.4),y+6.8),.09,teal)
    b.rod('paint',b.coord(d,x(6.4),y+6.8),b.coord(d,x(9.6),y+6.15),.09,teal)
    b.rod('paint',b.coord(d,x(3.45),y+5.1),b.coord(d,x(4.6),y+6.3),.06,teal)
  }
}

export function gwangunVerge(b:Batch,a:number,z:number){
  const c=b.course,from=origin(c)
  if(from===undefined)return
  const near=Math.min((a-from)*c.dir,(z-from)*c.dir),far=near+z-a
  if(far<shrubs[0][0]||near>3870)return
  const land=vergeLand.get(c),side=(d:number)=>c.dir*c.layoutSign(d)
  shed(b,from,near,far,side((a+z)/2))
  const place=(u:number,offset:number)=>{
    const d=from+c.dir*u,s=side(d)
    return {d,x:(s>0?gapAt(c,d):0)+s*offset}
  }
  if(far>3080)sangbongVillas(b,near,far,place,c.dir)
  const plant=(u:number,offset:number,height:number,width:number,rng:()=>number,low:boolean)=>{
    const {d,x}=place(u,offset),p=b.coord(d,x,low?-.5:-.9)
    // Tracks beside the line keep their clearance (window at 454 m).
    if(land?.yard?.(p.x,p.z))return
    if(!low&&(land&&!land.plantingClear(p.x,p.z,width)||(land?.roofAt?.(p.x,p.z)??-Infinity)>-Infinity))return
    tree(b,p.x,low?p.y:land?.ground?.(p.x,p.z)??p.y,p.z,height,rng,width,low)
  }
  const inside=(rows:number[][],u:number)=>rows.some(([lo,hi])=>u>=lo&&u<=hi)
  // Clipped box and low brush in front of the screens. Slots are fixed so
  // that a reloaded section keeps the same plants.
  if(b.kit.has('Seoul foliage'))for(let i=Math.ceil(near/1.7);i*1.7<far;i++){
    const u=i*1.7,rng=random(Math.imul(i,1640531527)),wild=u>shrubs[3][0]
    if(inside(shrubs,u)){
      // A nearly closed row at knee height, with a bush as tall as the wall
      // every so often (01:06). Past Seokgye it grows out (02:12).
      // The panels past Seokgye stand closer, so the crowns are slender there.
      for(const k of wild?[0,.55,1.1]:[0,.85])if(rng()<.93)
        plant(u+k,wild?2.24+rng()*.06:2.62+rng()*.12,(wild?1.5:1.15)+rng()*(wild?1.1:.4),wild?.78+rng()*.2:1.25+rng()*.4,rng,true)
      if(rng()<(wild?.34:.13))plant(u,wild?2.32:2.95+rng()*.15,2.9+rng()*1.3,wild?1.05:2+rng()*.8,rng,true)
    }
    if(inside(pines,u)&&i%2===0){
      // Between the screen and the street behind it, wherever there is room.
      // The pines close up above the wall, twice as high as it (56183-56191).
      const width=3.9+rng()*1.5,slim=(o:number)=>width*(o<5?.6:1)
      const spot=[5.6,4.8,4.1,6.6,7.8,9.4,11,12.8,14.6].find(o=>{
        const {d,x}=place(u,o),p=b.coord(d,x,0)
        return !onStreet(b.kit,p.x,p.z,.8)&&(!land||land.plantingClear(p.x,p.z,slim(o)))
      })
      if(spot)plant(u,spot+rng()*.2,8.6+rng()*3.2,slim(spot),rng,false)
    }
  }
  for(const u of vents)if(near<=u&&far>u){
    const {d,x}=place(u,2.33)
    b.box('steel',d,x,1.72,.16,.62,.95,0x2a7c6e)
    for(let i=0;i<5;i++)b.box('steel',d,place(u,2.24).x,1.5+i*.11,.05,.05,.85,0x1d5c51)
  }
  if(near<=hut&&far>hut)equipment(b,place)
  if(b.kit.has('Seoul foliage')&&near<=hut&&far>hut)for(const [u,offset,h] of [[-9,12.5,8.4],[-12.5,13.5,7.6],[-16,12.2,8.9]]){
    plant(hut+u,offset,h,h*.62,random(hut+u*7),false)
  }
}

// Pale green switchgear house beside the line, with cabinets and a wire
// fence before it (01:06 of the running time above).
function equipment(b:Batch,place:(u:number,offset:number)=>{d:number,x:number}){
  const at=place(hut,6.9)
  // Level with the ballast in the window view, on a deep footing.
  const base=-.5
  const s=b.course.dir*b.course.layoutSign(at.d),front=at.x-s*1.45,green=0xb4c3a3,dir=b.course.dir
  b.box('cement',at.d,at.x,base-1.4,3.9,3,13,0x9d9b93)
  b.box('paint',at.d,at.x,base+1.55,2.9,2.9,10.8,green)
  b.box('paint',at.d,at.x,base+3.06,3.2,.16,11.1,0xc9d0bd)
  for(let i=0;i<=9;i++)b.box('paint',at.d+(i/9-.5)*10.6,front-s*.03,base+1.55,.05,2.86,.07,0x98a688)
  for(const u of [-4.6,-.7,.5,4.4]){
    b.box('base',at.d+dir*u,front-s*.03,base+2,.05,.72,.4,0x545d55)
    b.box('steel',at.d+dir*u,front-s*.045,base+1.12,.05,.14,.1,0x3e4541)
  }
  for(const [u,h,w,color] of [[-4.5,1.25,.95,0x8c8f86],[-.6,1.75,.85,0x59646a],[7.4,2.1,1.4,0x57564c],[8.9,1.5,.9,0x9da09a]]){
    const q=place(hut+u,4.5)
    b.box('cement',q.d,q.x,base+.02,.8,.24,w+.16,0xa3a199)
    b.box('steel',q.d,q.x,base+h/2+.12,.62,h,w,color)
    b.box('steel',q.d,q.x,base+h+.15,.7,.07,w+.08,color)
  }
  const wire=0x5fbf5a
  for(let i=0;i<=5;i++){
    const q=place(hut-1.8+i*1.5,5.05)
    b.box('paint',q.d,q.x,base+.95,.05,1.95,.05,wire)
  }
  const mid=place(hut+1.95,5.05)
  for(let y=.2;y<1.9;y+=.24)b.box('paint',mid.d,mid.x,base+y,.02,.02,7.5,wire)
}
