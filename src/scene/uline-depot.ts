import * as T from 'three'
import type {Course} from '../course.ts'
import {type Batch,random} from './geometry.ts'
import {tyreGuide} from './guideway.ts'
import {tree} from './seoul-facades.ts'
import {creeper,grassClump} from './verge.ts'
import {gapAt} from './way.ts'

// Yard of the U Line between the covered stop at the depot and the ramp up to
// the viaduct, from the front view BxtZRlTuhHQ 39-84 s (54968-54977). Metres
// run from the stop towards Tapseok and are read from the running time.
// Widths and heights are estimates.
const yard=[24,284]
const origin=(c:Course)=>c.line.code==='KjD'?c.stations.find(s=>s.stop.name==='차량기지임시승강장')?.d:undefined

/** The yard lies level with the track, without the parapets of the viaduct. */
export function onDepotYard(c:Course,d:number){
  const from=origin(c)
  if(from===undefined)return false
  const u=(from-d)*c.dir
  return u>yard[0]&&u<yard[1]
}

/** Ends of the yard, where the track sections are split. */
export const depotEnds=(c:Course)=>{
  const from=origin(c)
  return from===undefined?[]:yard.map(u=>from-c.dir*u)
}

export function ulineDepot(b:Batch,a:number,z:number){
  const c=b.course,from=origin(c)
  if(from===undefined)return
  const near=Math.max(yard[0],Math.min((from-a)*c.dir,(from-z)*c.dir)),far=Math.min(yard[1],Math.max((from-a)*c.dir,(from-z)*c.dir))
  if(far<=near)return
  const at=(u:number)=>from-c.dir*u,[lo,hi]=c.dir<0?[at(near),at(far)]:[at(far),at(near)]
  // 1 on the right of the journey towards Tapseok.
  const right=-c.dir*c.layoutSign((lo+hi)/2)
  const edge=(d:number,s:number)=>s*right>0?gapAt(c,d):0
  const strip=(key:string,s:number,points:[number,number][],color:number,tile=2.6)=>{
    const side=s*right,p=points.map(([x,y])=>[side*x,y] as [number,number])
    b.sweep(key,lo,hi,side>0?p:p.reverse(),color,tile,4,d=>edge(d,s),undefined,false,undefined,from)
  }
  if(typeof document!=='undefined')creeper(b)
  // Bank under the yard, paved on the left. On the right the paving carries
  // the lead from the sheds, then grass and two more roads on their own slab.
  strip('cement',-1,[[1.7,-.44],[2.9,-.44]],0xa7a49a)
  strip('creeper',-1,[[2.9,-.46],[8.6,-.46],[17,-7.4]],0xb0a97c,1.4)
  strip('cement',1,[[1.7,-.44],[7,-.44]],0xa7a49a)
  strip('creeper',1,[[7,-.46],[10.8,-.46]],0xb0a97c,1.4)
  strip('cement',1,[[10.8,-.44],[17.6,-.44]],0xa7a49a)
  strip('creeper',1,[[17.6,-.46],[19,-.46],[28,-7.4]],0xb0a97c,1.4)
  // The lead closes in on the running road ahead of the ramp (54971-54973).
  const road=(p:number,q:number,offset:(u:number)=>number)=>{
    const u=Math.max(p,near),v=Math.min(q,far)
    if(v<=u)return
    tyreGuide(b,Math.min(at(u),at(v)),Math.max(at(u),at(v)),d=>edge(d,1)+right*offset((from-d)*c.dir))
  }
  road(24,196,u=>4.6-1.2*(Math.max(0,u-150)/46)**2)
  for(const x of [12.5,16])road(24,250,()=>x)
  const fence=(s:number,offset:number,p:number,q:number,color:number)=>{
    const side=s*right,x=(d:number)=>edge(d,s)+side*offset
    const [u,v]=[Math.max(p,near),Math.min(q,far)]
    if(v<=u)return
    const [m,n]=c.dir<0?[at(u),at(v)]:[at(v),at(u)]
    for(const face of [1,-1]){
      const line:[number,number][]=[[0,-.44],[0,1.5]]
      b.sweep('Depot mesh',m,n,face>0?line:line.reverse(),0xffffff,2,2,x)
    }
    b.sweep('steel',m,n,[[-.02,1.48],[-.02,1.53],[.02,1.53],[.02,1.48]],color,2,2,x)
    for(let i=Math.ceil(u/2.4);i*2.4<v;i++)b.box('steel',at(i*2.4),x(at(i*2.4)),.53,.06,1.98,.06,color)
  }
  if(!b.kit.has('Depot mesh'))b.kit.set('Depot mesh',new T.MeshStandardMaterial({
    color:0x6f9a85,roughness:.6,transparent:true,depthWrite:false,opacity:.2}))
  // Green mesh beside the second track, dark pickets behind it, a second
  // mesh on the right just before the ramp.
  fence(-1,3.1,24,150,0x3f8f6c)
  fence(-1,5.6,60,284,0x6d7276)
  fence(1,2.7,236,284,0x9aa19c)
  fence(1,7.8,170,240,0x3f8f6c)
  // Bright bars between the walkway and the track.
  for(let i=Math.ceil(Math.max(near,122)/.24);i*.24<Math.min(far,168);i++){
    const d=at(i*.24),x=edge(d,1)+right*2.25
    if(i%8===0)b.box('steel',d,x,.8,.07,2.4,.07,0xc9cdcf)
    else b.box('steel',d,x,.8,.025,1.9,.025,0xc3c7c9)
  }
  for(const y of [-.12,1.76,1.98]){
    const p=Math.max(near,122),q=Math.min(far,168)
    if(q>p)b.box('steel',at((p+q)/2),edge(at((p+q)/2),1)+right*2.25,y,.06,.06,q-p,0xc9cdcf)
  }
  // Tall lighting masts with a ring of lamps.
  for(const [u,s,offset] of [[206,1,5.4],[262,-1,7.4]]){
    if(u<near||u>=far)continue
    const d=at(u),x=edge(d,s)+s*right*offset
    b.pole('steel',d,x,9.6,.19,20,0xb9bdbd)
    b.pole('steel',d,x,19.6,.95,.16,0x8d9294)
    for(let k=0;k<6;k++)b.box('steel',d+Math.sin(k*1.047)*1.05,x+Math.cos(k*1.047)*1.05,19.4,.42,.22,.42,0x5d6366)
  }
  if(!b.kit.has('Seoul foliage'))return
  // Pines behind the fence on the left, weeds on both sides.
  for(let i=Math.ceil(near/4.6);i*4.6<far;i++){
    const rng=random(Math.imul(i+91,2246822519)),d=at(i*4.6)
    if(i*4.6>70&&rng()<.9){
      const p=b.coord(d,edge(d,-1)-right*(7.2+rng()*1.1),-.5),h=3.8+rng()**2*3.4
      tree(b,p.x,p.y,p.z,h,rng,h*.55)
    }
    for(let k=0;k<4;k++)for(const s of [-1,1])
      grassClump(b,d+k*1.1,edge(d,s)+s*right*((s<0?3.4:4.9)+rng()*3.6),-.46,.12+rng()**3*.5,rng)
  }
}
