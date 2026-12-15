import * as T from 'three'
import {coverAt,type Cover} from '../seoul/cover.ts'
import {type Batch,random} from './geometry.ts'
import {onStreet} from './street-finish.ts'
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
const c=.987117014,s=.16
export interface Farm {x:number;z:number;y:number;length:number;rows:number;pitch:number;style:number}

// A deterministic subset of the mapped cropland. Only the land use is
// measured; individual structures are plausible rather than surveyed.
export function farmLots(tiles:Cover,i:number,j:number,height:(x:number,z:number)=>number,
  clear:(x:number,z:number,radius:number)=>boolean){
  const lots:Farm[]=[]
  const x0=i*250,z0=j*250
  const min=c*x0-s*(z0+250),max=c*(x0+250)-s*z0
  const lo=Math.floor((s*x0+c*z0)/92),hi=Math.floor((s*(x0+250)+c*(z0+250))/92)
  for(let v=lo;v<=hi;v++)for(let u=Math.floor((min+13*v)/39);u<=(max+13*v)/39;u++){
    const a=(u+.5)*39-13*v,b=(v+.5)*92
    const x=c*a+s*b,z=-s*a+c*b
    if(x<x0||x>=x0+250||z<z0||z>=z0+250||coverAt(tiles,x,z)!==3)continue
    const rng=random(Math.imul(v,92989)^Math.imul(u,78571))
    if(rng()>.105)continue
    const rows=rng()<.32?3:rng()<.56?2:1,length=24+Math.floor(rng()*20)
    const r=length*.5
    const left=height(x-s*r,z-c*r),right=height(x+s*r,z+c*r)
    if(Math.abs(left-right)>length*.046)continue
    const y=(left+right)*.5,pitch=(right-left)/length
    let valid=true
    for(const u of [-1,0,1])for(const v of [-1,-.5,0,.5,1]){
      const a=u*rows*4,b=v*r
      const tx=x+a*c+b*s,tz=z-a*s+b*c
      if(coverAt(tiles,tx,tz)!==3||Math.abs(height(tx,tz)-y-pitch*b)>.72||!clear(tx,tz,6))valid=false
    }
    if(valid)lots.push({x,z,y,length,rows,pitch,style:rng()})
  }
  return lots
}

export function farmStructures(b:Batch,land:SeoulLand,tiles:Cover,i:number,j:number,envelope:Clearance){
  const clear=(x:number,z:number,r:number)=>!onStreet(b.kit,x,z,r)&&!land.onTrack(x,z,2*r,2*r,0)
    &&envelope.floor(x,z,2*r,2*r,0)===-Infinity
  const lots=farmLots(tiles,i,j,(x,z)=>pavement(land,x,z),clear)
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
  [8498,-51899,4,4],[8293,-51582,4,3],[7840,-51530,6,3]
]
export function jeongokLots(tiles:Cover,roads:Record<string,number[][]>){
  const result:SeoulBlock[]=[]
  for(const [x0,z0,cols,rows] of pockets){
    const rng=random(x0*171+z0)
    const angle=(rng()-.6)*.53
    for(let i=0;i<cols;i++)for(let j=0;j<rows;j++){
      const x=x0+(i-cols/2)*25-Math.round(j*angle*25)+Math.round(rng()*11)
      const z=z0+(j-rows/2)*24+Math.round(i*angle*25)+Math.round(rng()*11)
      if(rng()<.19||coverAt(tiles,x,z)!==0||Math.hypot(x-7648,z+51480)<65)continue
      const w=10+Math.round(rng()*8),l=9+Math.round(rng()*9)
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
      const kind=rng()<.29?3:rng()<.16?2:0
      const height=kind===3?5:kind===2?10:rng()<.62?4:7
      result.push([x,z,w,l,Math.round((angle+rng()*.29-.145)*1000),height,kind])
    }
  }
  return result
}
