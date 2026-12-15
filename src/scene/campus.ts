import * as T from 'three'
import {random,type Batch} from './geometry.ts'
import type {SeoulLand} from './seoul-land.ts'
import type {Clearance} from './clearance.ts'
import {asphalt,sidewalk} from './street-finish.ts'
import {streetTreeBase} from './street-trees.ts'
import {tree} from './seoul-facades.ts'
import {streetWalkers} from './street-walkers.ts'
import type {Roads} from './road-grade.ts'

type Way=[id:number,kind:string,width:number,...xy:number[]]
const cell=(x:number,z:number)=>Math.floor(x/250)+','+Math.floor(z/250)
export const campusLinks=new WeakSet<number[]>()
const stairs=new WeakSet<number[]>()
// Signed longitudinal shift per metre across the way at each endpoint.
const joins=new WeakMap<number[],{start?:number,end?:number}>()
function join(a:number[],b:number[]){
  const x=a[2]-a[0],z=a[3]-a[1],u=b[2]-b[0],v=b[3]-b[1]
  const l=Math.hypot(x,z),m=Math.hypot(u,v)
  const sum=l*m+x*u+z*v
  if(sum<.001)return
  const tangent=(x*v-z*u)/sum
  // Retain butt ends for hairpins and tiny legs instead of folding the strip.
  if(Math.abs(tangent)*a[4]>.9*Math.min(l,m))return
  joins.set(a,{...joins.get(a),end:-tangent})
  joins.set(b,{start:tangent})
}
const cache=new WeakMap<Roads,Promise<Roads>>()

// The ordinary street extraction excludes service aisles and walkways.
// Match parallel centre lines against the original map before filling in
// gaps. A perpendicular crossing must remain two distinct ways.
export function campusNetwork(source:Roads,ways:Way[]){
  // Other local overlays spread the road table. Preserve every original
  // cell as an own property and clone individual arrays only on write.
  const result:Roads={...source}
  const add=(r:number[])=>{
    const key=cell((r[0]+r[2])/2,(r[1]+r[3])/2)
    if(result[key]===source[key])result[key]=source[key]?.slice()??[]
    result[key].push(r)
    campusLinks.add(r)
  }
  for(const [,kind,width,...points] of ways){
    const path=kind==='footway'||kind==='pedestrian'||kind==='path'||kind==='steps'
    let previous:number[]|undefined
    for(let j=2;j<points.length;j+=2){
      const x=points[j-2],z=points[j-1],dx=points[j]-x,dz=points[j+1]-z
      const len=Math.hypot(dx,dz),count=Math.ceil(len/25)
      if(len<1)continue
      for(let i=0;i<count;i++){
        const px=x+dx*(i+.5)/count,pz=z+dz*(i+.5)/count
        let match=false
        for(let u=Math.floor((px-38)/250);u<=Math.floor((px+38)/250);u++)
          for(let v=Math.floor((pz-38)/250);v<=Math.floor((pz+38)/250);v++){
            const key=u+','+v,rows=result[key]
            if(!rows)continue
            for(let k=0;k<rows.length;k++){
              const r=rows[k],a=r[2]-r[0],b=r[3]-r[1],d=Math.hypot(a,b)
              if(r[5]||d<1||Math.abs(a*dx+b*dz)<.94*d*len)continue
              const t=((px-r[0])*a+(pz-r[1])*b)/(d*d)
              if(t<0||t>1)continue
              const offset=Math.abs((px-r[0])*b-(pz-r[1])*a)/d
              if(offset>(r[4]>=6?r[4]/2+(path?1.7:0):r[4]*.49))continue
              match=true
              // Keep public arteries and bus routes at full width.
              if(!path&&kind==='unclassified'&&r[4]===7&&offset<1&&!r[22]&&!r[8]&&!r[11]){
                if(rows===source[key])result[key]=rows.slice()
                result[key][k]=[...r.slice(0,4),Math.min(5.7,width),0,1,1,0]
                campusLinks.add(result[key][k])
              }
            }
          }
        if(match){previous=undefined;continue}
        const row=[x+dx*i/count,z+dz*i/count,x+dx*(i+1)/count,z+dz*(i+1)/count,
          path?Math.min(4,width):Math.min(5.8,width),0,path?0:1,path?0:1,0]
        add(row)
        if(kind==='steps')stairs.add(row)
        else{
          if(previous)join(previous,row)
          previous=row
        }
      }
    }
  }
  return result
}

export function campusRoads(source:Roads){
  let pending=cache.get(source)
  if(!pending){
    pending=fetch('./data/seoul-campus.json').then(r=>r.json()).then(ways=>campusNetwork(source,ways))
    cache.set(source,pending)
  }
  return pending
}

// Campus paths are on the terrain itself, including the sloping courts
// at Hanyang. Sample both edges instead of constructing a raised deck.
const triangle=new T.BufferGeometry().setFromPoints([
  new T.Vector3(),new T.Vector3(0,0,1),new T.Vector3(1,0,0)])
// Negative U selects map-space paving in street-finish. Clipped triangles
// have arbitrary side lengths, so their axes cannot represent lane width.
triangle.setAttribute('uv',new T.Float32BufferAttribute([-1,0,-1,0,-1,0],2))
triangle.computeVertexNormals()
const up=new T.Vector3(0,1,0)
export function campusSurface(batch:Batch,row:number[],land:SeoulLand,clearance:Clearance){
  const [x,z,u,v,w,,drive]=row
  const length=Math.hypot(u-x,v-z),dx=(u-x)/length,dz=(v-z)/length
  const roof=clearance.floor((x+u)/2,(z+v)/2,w,length,-Math.atan2(dx,dz))
  const at=(t:number,q:number)=>new T.Vector3(x+t*dx-q*dz,0,z+t*dz+q*dx)
  // Match the 32 m DEM triangles exactly. At an oblique hill crest a
  // straight chord even four metres long can pass underneath the field.
  const seam=joins.get(row)
  const start=(q:number)=>at(seam?.start===undefined?-.25:seam.start*q,q)
  const end=(q:number)=>at(length+(seam?.end===undefined ? .25 : seam.end*q),q)
  let pieces=[[start(w/2),end(w/2),end(-w/2),start(-w/2)]]
  for(const axis of [(p:T.Vector3)=>p.x,(p:T.Vector3)=>p.z,(p:T.Vector3)=>p.x+p.z]){
    const coordinates=pieces.flat().map(axis)
    const end=Math.max(...coordinates)
    for(let k=(Math.floor(Math.min(...coordinates)/32)+1)*32;k<end;k+=32){
      const parts:T.Vector3[][]=[]
      // The OSM centre line tells us where the stairs are. Approximate
  // granite treads from the available elevation, with a level landing
  // where the terrain model cannot resolve a difference in height.
  if(stairs.has(row)){
    const n=Math.ceil(length/.39),run=length/n
    for(let i=0;i<n;i++){
      const p=at((i+.5)*run,0)
      const a=at(i*run,0),b=at((i+1)*run,0)
      const top=Math.max(land.ground(a.x,a.z),land.ground(b.x,b.z))+.163
      if(roof>=top-.4&&roof<=top+9.1)continue
      batch.block('cement',p.x,top-.11,p.z,w,.22,run+.005,i%2?0xaba9a5:0xbcbab4,Math.atan2(dx,dz))
    }
    return
  }
  for(const polygon of pieces){
        const low:T.Vector3[]=[],high:T.Vector3[]=[]
        let a=polygon.at(-1)!
        for(const b of polygon){
          const s=axis(a)-k,t=axis(b)-k
          if(s*t<0){
            const p=a.clone().lerp(b,s/(s-t))
            low.push(p);high.push(p)
          }
          if(t<=0)low.push(b)
          if(t>=0)high.push(b)
          a=b
        }
        if(low.length>=3)parts.push(low)
        if(high.length>=3)parts.push(high)
      }
      pieces=parts
    }
  }
  // The OSM centre line tells us where the stairs are. Approximate
  // granite treads from the available elevation, with a level landing
  // where the terrain model cannot resolve a difference in height.
  if(stairs.has(row)){
    const n=Math.ceil(length/.39),run=length/n
    for(let i=0;i<n;i++){
      const p=at((i+.5)*run,0)
      const a=at(i*run,0),b=at((i+1)*run,0)
      const top=Math.max(land.ground(a.x,a.z),land.ground(b.x,b.z))+.163
      if(roof>=top-.4&&roof<=top+9.1)continue
      batch.block('cement',p.x,top-.11,p.z,w,.22,run+.005,i%2?0xaba9a5:0xbcbab4,Math.atan2(dx,dz))
    }
    return
  }
  for(const polygon of pieces){
    for(const p of polygon)p.y=land.ground(p.x,p.z)+(drive?.19:.115)
    const heights=polygon.map(p=>p.y)
    if(roof>=Math.min(...heights)-.25&&roof<=Math.max(...heights)+9.1)continue
    const a=polygon[0]
    for(let i=2;i<polygon.length;i++){
      const x=polygon[i].clone().sub(a),z=polygon[i-1].clone().sub(a)
      if(Math.abs(x.x*z.z-x.z*z.x)<.001)continue
      const mat=new T.Matrix4().makeBasis(x,up,z).setPosition(a)
      batch.add(triangle,drive?asphalt:sidewalk,mat,drive?0xe4e4e2:0xe7d6c4)
    }
  }
}

// Internal walks have no separate kerb. Follow their centre, stopping
// before access roads and retaining the full width of the mapped path.
export function campusVerge(grove:Batch,street:Batch,row:number[],land:SeoulLand,clearance:Clearance){
  const [x,z,u,v,width,,drive]=row
  const length=Math.hypot(u-x,v-z),dx=(u-x)/length,dz=(v-z)/length
  const at=(t:number,q:number,y:number)=>{
    const a=x+t*dx-q*dz,b=z+t*dz+q*dx
    return new T.Vector3(a,land.ground(a,b)+y,b)
  }
  const outside=(p:T.Vector3)=>(land.roofAt?.(p.x,p.z)??-Infinity)===-Infinity
  if(!drive&&!stairs.has(row))streetWalkers(street,land,row,{
    footpath:true,at,edge:0,sign:1,side:width,from:0,to:length,width,yaw:Math.atan2(dx,dz),
    lampAt:Infinity,crossingAt:Infinity,blocked:()=>false,
    clear:p=>land.railPierClear(p.x,p.z,1.1,true)&&!land.onTrack(p.x,p.z,2,2,0)&&outside(p)
  })
  if(!grove.kit.has('Seoul foliage')||length<5)return
  const rng=random(Math.round(x*107+z*331+u*733+v*47))
  const n=Math.max(1,Math.round(length/9))
  for(const side of [-1,1])for(let i=0;i<n;i++){
    if(!drive&&rng()<.47)continue
    const w=3.7+rng()*1.8,d=length*(i+.33+rng()*.34)/n
    const q=side*(width/2+.63*w+1+rng()*1.9)
    const p=at(d,q,0)
    if(!land.plantingClear(p.x,p.z,w)||!outside(p)||streetTreeBase(land,clearance,p,w)===undefined)continue
    tree(grove,p.x,p.y,p.z,5.6+rng()*3.6,rng,w)
    if(rng()<.55){
      const shrub=at(d+1.52,q-side*1.19,0)
      if(land.plantingClear(shrub.x,shrub.z,2.7)&&outside(shrub)&&streetTreeBase(land,clearance,shrub,2.7)!==undefined)
        tree(grove,shrub.x,shrub.y,shrub.z,1.4+rng()*.74,rng,2.7,true)
    }
  }
}
