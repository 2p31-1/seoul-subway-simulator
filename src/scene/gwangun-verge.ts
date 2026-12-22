import type {Course} from '../course.ts'
import {type Batch,random} from './geometry.ts'
import {tree} from './seoul-facades.ts'
import {vergeLand} from './verge.ts'
import {gapAt} from './way.ts'

// East side of the Gwangun University–Sangbong link, from the window view
// DRWXtPhUCZU 00:30–03:30. Metres run from Gwangun University and are read
// from the running time, so ends and offsets are estimates.
const shrubs=[[86,515],[665,708],[1545,2107]]
const pines=[[390,515],[1545,2107],[2445,2635]]
// Just short of the stream bridge, whose yellow rail follows it in the view.
const hut=985
// Louvres on the green sheds (04:09 in the video).
const vents=[2321,2323.4,2328.6,2331]

const origin=(c:Course)=>c.line.code==='KfG'?c.stations.find(s=>s.stop.name==='광운대')?.d:undefined

export function gwangunVerge(b:Batch,a:number,z:number){
  const c=b.course,from=origin(c)
  if(from===undefined)return
  const near=Math.min((a-from)*c.dir,(z-from)*c.dir),far=near+z-a
  if(far<shrubs[0][0]||near>pines[2][1]+5)return
  const land=vergeLand.get(c),side=(d:number)=>c.dir*c.layoutSign(d)
  const place=(u:number,offset:number)=>{
    const d=from+c.dir*u,s=side(d)
    return {d,x:(s>0?gapAt(c,d):0)+s*offset}
  }
  const plant=(u:number,offset:number,height:number,width:number,rng:()=>number,low:boolean)=>{
    const {d,x}=place(u,offset),p=b.coord(d,x,low?-.5:-.9)
    if(!low&&(land&&!land.plantingClear(p.x,p.z,width)||(land?.roofAt?.(p.x,p.z)??-Infinity)>-Infinity))return
    tree(b,p.x,low?p.y:land?.ground?.(p.x,p.z)??p.y,p.z,height,rng,width,low)
  }
  const inside=(rows:number[][],u:number)=>rows.some(([lo,hi])=>u>=lo&&u<=hi)
  // Clipped box and low brush in front of the screens. Slots are fixed so
  // that a reloaded section keeps the same plants.
  if(b.kit.has('Seoul foliage'))for(let i=Math.ceil(near/1.7);i*1.7<far;i++){
    const u=i*1.7,rng=random(Math.imul(i,1640531527)),wild=u>shrubs[2][0]
    if(inside(shrubs,u)){
      // A nearly closed row at knee height, with a bush as tall as the wall
      // every so often (01:06). Past Seokgye it grows out (02:12).
      for(const k of [0,.85])if(rng()<.93)
        plant(u+k,2.62+rng()*.12,(wild?1.5:1.15)+rng()*(wild?1.1:.4),1.25+rng()*.4,rng,true)
      if(rng()<(wild?.34:.13))plant(u,2.95+rng()*.15,2.9+rng()*1.3,2+rng()*.8,rng,true)
    }
    if(inside(pines,u)&&i%2===0)plant(u,5.6+rng()*1.5,6.4+rng()*2.8,3.6+rng()*1.4,rng,false)
  }
  for(const u of vents)if(near<=u&&far>u){
    const {d,x}=place(u,2.33)
    b.box('steel',d,x,1.72,.16,.62,.95,0x2a7c6e)
    for(let i=0;i<5;i++)b.box('steel',d,place(u,2.24).x,1.5+i*.11,.05,.05,.85,0x1d5c51)
  }
  if(near<=hut&&far>hut)equipment(b,place,(x,z)=>land?.ground?.(x,z))
  if(b.kit.has('Seoul foliage')&&near<=hut&&far>hut)for(const [u,offset,h] of [[-9,12.5,8.4],[-12.5,13.5,7.6],[-16,12.2,8.9]]){
    plant(hut+u,offset,h,h*.62,random(hut+u*7),false)
  }
}

// Pale green switchgear house beside the line, with cabinets and a wire
// fence before it (01:06 of the running time above).
function equipment(b:Batch,place:(u:number,offset:number)=>{d:number,x:number},ground:(x:number,z:number)=>number|undefined){
  const at=place(hut,6.9),p=b.coord(at.d,at.x,0)
  const base=Math.min(-.55,Math.max(-2.4,(ground(p.x,p.z)??p.y-.6)-p.y))
  const s=b.course.dir*b.course.layoutSign(at.d),front=at.x-s*1.45,green=0xb4c3a3,dir=b.course.dir
  b.box('cement',at.d,at.x,base-.4,3.3,1,11.4,0x9d9b93)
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
