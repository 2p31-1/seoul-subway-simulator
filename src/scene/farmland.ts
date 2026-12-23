import * as T from 'three'
import {coverAt,type Cover} from '../seoul/cover.ts'
import {type Batch,random} from './geometry.ts'
import {onStreet} from './street-finish.ts'
import {fieldCos as c,fieldSin as s,cropIndex} from './fields.ts'
import {pavement} from './seoul-landmarks.ts'
import type {Clearance} from './clearance.ts'
import type {SeoulBlock} from './seoul-facades.ts'
import type {SeoulLand} from './seoul-land.ts'

// Ground contact for a small group of trees. A slope-aware footprint
// keeps shadows on the 32 m triangles, including at a tile boundary.
const shadow=new T.PlaneGeometry()
const matrix=new T.Matrix4()
export function soilShade(b:Batch,land:Pick<SeoulLand,'ground'>,x:number,y:number,z:number,size:number){
  const r=size*.36
  const sx=(pavement(land,x+r,z)-pavement(land,x-r,z))/(2*r)
  const sz=(pavement(land,x,z+r)-pavement(land,x,z-r))/(2*r)
  if(Math.abs(sx)+Math.abs(sz)>1)return
  if(!b.kit.has('Grove shade')){
    const material=b.kit.material('shadow').clone()
    material.opacity=.38
    b.kit.set('Grove shade',material)
  }
  matrix.set(size,0,0,x, sx*size,-sz*size,1,y+.035, 0,-size,0,z, 0,0,0,1)
  b.add(shadow,'Grove shade',matrix,0xffffff)
}

// A long hoop house made from one shared extrusion. Tubular bows, vent
// rails and end doors are instanced separately across a streamed tile.
function greenhouse(){
  const shape=new T.Shape()
  shape.moveTo(-3.25,-1.24);shape.lineTo(3.25,-1.24)
  shape.lineTo(3.25,1.42)
  shape.bezierCurveTo(3.25,4.23,-3.25,4.23,-3.25,1.42)
  shape.closePath()
  const shell=new T.ExtrudeGeometry(shape,{depth:1,bevelEnabled:false,curveSegments:9})
  return shell.translate(0,0,-.5)
}
const shed=greenhouse()
const seam=new T.BoxGeometry()
const beam=new T.Matrix4()
const direction=new T.Quaternion()
const point=new T.Vector3()
const scale=new T.Vector3()
export interface Farm {x:number;z:number;y:number;length:number;rows:number;pitch:number;style:number}

type Height=(x:number,z:number)=>number
type Clear=(x:number,z:number,radius:number)=>boolean

function* parcels(tiles:Cover,i:number,j:number){
  const x0=i*250,z0=j*250
  const min=c*x0-s*(z0+250),max=c*(x0+250)-s*z0
  const lo=Math.floor((s*x0+c*z0)/92),hi=Math.floor((s*(x0+250)+c*(z0+250))/92)
  for(let v=lo;v<=hi;v++)for(let u=Math.floor((min+13*v)/39);u<=(max+13*v)/39;u++){
    const a=(u+.5)*39-13*v,b=(v+.5)*92
    const x=c*a+s*b,z=-s*a+c*b
    if(x<x0||x>=x0+250||z<z0||z>=z0+250||coverAt(tiles,x,z)!==3)continue
    yield {u,v,x,z}
  }
}

// The cab views (vVKWyFbRGKY, 8810 s and xd6NO3G6Lh8, 1400 s)
// show open paddy blocks and groups of pale roofs nearer the settlements.
// Use the edges of the plain in Sentinel-2 tiles 1_-14, 2_-14 and 8_-4.
// The exact greenhouses and cultivars are procedural.
export function farmLots(tiles:Cover,i:number,j:number,height:Height,clear:Clear){
  const lots:Farm[]=[]
  for(const {x,z,u,v} of parcels(tiles,i,j)){
    if(cropIndex(u,v)<7)continue
    const rng=random(Math.imul(v,92989)^Math.imul(u,78571))
    const plain=z< -52100&&z> -59200&&x>7000&&x<9000
    const riverside=x>35200&&x<39200&&z< -13000&&z> -18600
    const fringe=plain&&(x<7610||x>8220||z> -52800||z< -57700)
    const density=fringe||riverside ? .22 : plain ? .075 : .105
    if(rng()>density)continue
    const rows=rng()<.32?3:rng()<.65?2:1,length=26+Math.floor(rng()*24)
    const r=length*.5
    const left=height(x-s*r,z-c*r),right=height(x+s*r,z+c*r)
    if(Math.abs(left-right)>length*.046)continue
    const y=(left+right)*.5,pitch=(right-left)/length
    let valid=true
    // Cover the complete footprint including the centre between two
    // tunnels. A single long house can span several DEM triangles.
    const steps=Math.ceil(length/8)
    check:for(let k=0;k<=rows*2;k++)for(let t=0;t<=steps;t++){
      const a=(k-rows)*4,b=t*length/steps-r
      const tx=x+a*c+b*s,tz=z-a*s+b*c
      if(coverAt(tiles,tx,tz)!==3||Math.abs(height(tx,tz)-y-pitch*b)>.52||!clear(tx,tz,5)){
        valid=false
        break check
      }
    }
    if(valid)lots.push({x,z,y,length,rows,pitch,style:rng()})
  }
  return lots
}

// Vinyl houses on the low fields north of the bank between Daegok and Hwajeong,
// cab view yHWBW80aEOk 207-240 s. The video shows blocks of long pale roofs
// from the fields up to the expressway. Each block is an estimate. The middle
// line of the belt runs beside the track, `reach` to either side of it.
const belt=[[-14420,-7390],[-14250,-7380],[-14120,-7420],[-14000,-7510],[-13900,-7630],[-13830,-7710]] as const,reach=88
export function daegokLots(tiles:Cover,i:number,j:number,height:Height,clear:Clear){
  const lots:Farm[]=[],x0=i*250,z0=j*250
  if(x0+250<-14520||x0>-13720||z0+250<-7820||z0>-7280)return lots
  const beside=(x:number,z:number)=>{
    let least=Infinity
    for(let n=1;n<belt.length;n++){
      const [p,q]=belt[n-1],[u,v]=belt[n],dx=u-p,dz=v-q,t=Math.max(0,Math.min(1,((x-p)*dx+(z-q)*dz)/(dx*dx+dz*dz)))
      least=Math.min(least,Math.hypot(x-p-dx*t,z-q-dz*t))
    }
    return least
  }
  const min=c*x0-s*(z0+250),max=c*(x0+250)-s*z0
  const lo=Math.floor((s*x0+c*z0)/70),hi=Math.floor((s*(x0+250)+c*(z0+250))/70)
  for(let v=lo;v<=hi;v++)for(let u=Math.floor(min/32);u<=max/32;u++){
    const a=(u+.5)*32,b=(v+.5)*70,x=c*a+s*b,z=-s*a+c*b
    if(x<x0||x>=x0+250||z<z0||z>=z0+250||beside(x,z)>reach)continue
    const rng=random(Math.imul(v,92989)^Math.imul(u,78571))
    if(rng()<.22)continue
    const rows=3,length=48+Math.floor(rng()*10),r=length/2,ends=[-1,1].map(e=>height(x+e*s*r,z+e*c*r))
    const y=(ends[0]+ends[1])/2,pitch=(ends[1]-ends[0])/length
    let valid=Math.abs(pitch)<.045
    for(let k=-1;valid&&k<=1;k++)for(let t=-3;t<=3;t++){
      const p=k*12,q=t*r/3,tx=x+p*c+q*s,tz=z-p*s+q*c
      if(Math.abs(height(tx,tz)-y-pitch*q)>.95||coverAt(tiles,tx,tz)===2||!clear(tx,tz,5)){valid=false;break}
    }
    if(valid)lots.push({x,z,y,length,rows,pitch,style:.2+rng()*.8})
  }
  return lots
}

// Eight low ridges per 12 m square. The 1.5 m spacing matches the rows
// drawn in the ground shader beyond the detailed scenery radius.
function vegetableBeds(){
  const vertices:number[]=[],indices:number[]=[]
  for(let row=0;row<8;row++){
    const x=(row-3.5)*1.5
    // Let the ends return to the soil. A road, a bank or a change of
    // slope can remove the next section and expose its open cross section.
    const inset=.52+.24*Math.cos(row*17)
    const stations=[-6,-6+inset,-2,2,6-inset,6]
    for(const [k,z] of stations.entries()){
      const p=vertices.length/3
      const h=Math.abs(z)===6 ? -.16 : .2+.045*Math.sin(row*36+k*13)
      vertices.push(x-.64,-.16,z,x,h,z,x+.64,-.16,z)
      if(k)indices.push(p-3,p,p-2,p-2,p,p+1,p-2,p+1,p-1,p-1,p+1,p+2)
    }
  }
  const beds=new T.BufferGeometry()
  beds.setAttribute('position',new T.Float32BufferAttribute(vertices,3))
  beds.setIndex(indices)
  beds.computeVertexNormals()
  return beds
}
const beds=vegetableBeds()

export function plantBeds(b:Batch,tiles:Cover,i:number,j:number,height:Height,clear:Clear){
  for(const {x,z,u,v} of parcels(tiles,i,j)){
    const kind=cropIndex(u,v)
    if(kind>=7)continue
    for(let a=-6;a<=6;a+=12)for(let d=-30;d<=30;d+=12){
      const tx=x+c*a+s*d,tz=z-s*a+c*d
      if(coverAt(tiles,tx,tz)!==3||!clear(tx,tz,8.5))continue
      const y=height(tx,tz)
      const sample=(p:number,q:number)=>height(tx+c*p+s*q,tz-s*p+c*q)
      const across=(sample(6,0)-sample(-6,0))/12,along=(sample(0,6)-sample(0,-6))/12
      if(Math.abs(across)+Math.abs(along)>.12)continue
      let valid=true
      for(const p of [-6,0,6])for(const q of [-6,0,6]){
        if(coverAt(tiles,tx+c*p+s*q,tz-s*p+c*q)!==3||
          Math.abs(sample(p,q)-y-across*p-along*q)>.065)valid=false
      }
      if(!valid)continue
      matrix.set(c,0,s,tx, across,1,along,y, -s,0,c,tz, 0,0,0,1)
      b.add(beds,'rubber',matrix,kind<3?0x54662f:kind<5?0x596a32:0x50612d)
    }
  }
}

export function farmStructures(b:Batch,land:SeoulLand,tiles:Cover,i:number,j:number,envelope:Clearance){
  const clear=(x:number,z:number,r:number)=>!onStreet(b.kit,x,z,r)&&!land.onTrack(x,z,2*r,2*r,0)
    &&envelope.floor(x,z,2*r,2*r,0)===-Infinity
  const height=(x:number,z:number)=>pavement(land,x,z)
  plantBeds(b,tiles,i,j,height,clear)
  const vinyl=daegokLots(tiles,i,j,height,clear)
  const lots=[...farmLots(tiles,i,j,height,clear).filter(p=>!vinyl.some(q=>Math.hypot(p.x-q.x,p.z-q.z)<62)),...vinyl]
  for(const {x,z,y,length,rows,pitch,style} of lots){
    direction.setFromEuler(new T.Euler(-Math.atan(pitch),Math.atan2(s,c),0,'YXZ'))
    const film=style<.18?0x596667:style<.55?0xc0cac8:0xd7d6c8
    for(let k=0;k<rows;k++){
      const offset=(k-(rows-1)*.5)*8.7
      const add=(a:number,d:number,h:number,w:number,t:number,l:number,col:number,body=false)=>{
        point.set(a,h,d).applyQuaternion(direction)
        point.x+=x+offset*c;point.y+=y;point.z+=z-offset*s
        beam.compose(point,direction,scale.set(w,t,l))
        b.add(body?shed:seam,body?'paint':'base',beam,col)
      }
      add(0,0,0,1,1,length,film,true)
      for(const sign of [-1,1]){
        add(3.25*sign,0,.94,.12,.28,length+.23,0x495b4f)
        add(3.24*sign,0,.14,.19,.65,length+.12,0x444334)
        add(0,sign*length*.5,.91,2.04,2.53,.17,0x556267)
        add(0,sign*length*.5,1.23,.072,2.09,.23,0xd1d1c8)
      }
      for(let d=1;d<length;d+=3.3)add(0,d-length*.5,0,1.025,1.015,.078,0x808a80,true)
    }
  }
}

// Pockets of roofs north of Jeongok, estimated from the July 2025
// Sentinel-2 tiles 1_-13 and 2_-13. Individual lots and heights are
// inferred. Leave the fields and the brownfield north of town intact.
const pockets=[
  [7656,-52105,2,2],[7740,-51980,5,3],[7795,-51897,5,3],
  [7490,-51778,4,3],[7738,-51741,5,4],[7810,-51629,6,4],
  [8030,-52041,3,2],[8175,-51931,6,4],[8388,-52078,4,3],
  [8360,-51841,6,4],[8165,-51689,5,5],[7976,-51690,3,4],
  [8498,-51899,4,4],[8293,-51582,4,3],[7840,-51530,6,3],
  // Smaller houses near the field edges, leaving the meadow unbuilt.
  [7654,-52238,3,4],[7621,-51931,4,3],[8077,-51984,5,3],
  [8110,-51807,5,4],[7972,-51772,4,3],[7880,-51642,4,4]
]
export function jeongokLots(tiles:Cover,roads:Record<string,number[][]>){
  const result:SeoulBlock[]=[]
  for(const [x0,z0,cols,rows] of pockets){
    const rng=random(x0*171+z0)
    const angle=(rng()-.6)*.53
    const small=x0<8100
    const spacing=small?21:25
    for(let i=0;i<cols;i++)for(let j=0;j<rows;j++){
      const x=Math.round(x0+(i-cols/2-j*angle)*spacing+rng()*7)
      const z=Math.round(z0+(j-rows/2+i*angle)*spacing+rng()*7)
      if(rng()<.12||coverAt(tiles,x,z)!==0||Math.hypot(x-7648,z+51480)<65)continue
      const w=(small?9:11)+Math.round(rng()*6),l=(small?8:10)+Math.round(rng()*6)
      const yaw=angle+rng()*.18-.09
      const c=Math.cos(yaw),s=Math.sin(yaw)
      if([-w/2,w/2].some(a=>[-l/2,l/2].some(b=>coverAt(tiles,x+a*c-b*s,z+a*s+b*c)!==0)))continue
      const radius=Math.hypot(w,l)*.5+2
      if(result.some(([a,b,u,v])=>Math.hypot(a-x,b-z)<radius+Math.hypot(u,v)*.5))continue
      let blocked=false
      const u=Math.floor(x/250),v=Math.floor(z/250)
      for(let a=u-1;a<=u+1;a++)for(let b=v-1;b<=v+1;b++){
        for(const [ox,oz,ex,ez,width] of roads[a+','+b]??[]){
          const dx=ex-ox,dz=ez-oz
          const t=Math.max(0,Math.min(1,((x-ox)*dx+(z-oz)*dz)/(dx*dx+dz*dz||1)))
          if(Math.hypot(x-ox-dx*t,z-oz-dz*t)<radius+width*.5)blocked=true
        }
      }
      if(blocked)continue
      const kind=rng()<.29?3:!small&&rng()<.16?2:0
      const height=kind===3?5:kind===2?10:rng()<(small?.84:.62)?4:7
      result.push([x,z,w,l,Math.round(yaw*1000),height,kind])
    }
  }
  return result
}
