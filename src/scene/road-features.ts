import * as T from 'three'
import {unzip} from '../city.ts'
import type {Batch} from './geometry.ts'
import {marking,painted} from './street-finish.ts'

export type Control='uncontrolled'|'signal'|'junction'
type Kind=Control|'hump'|'table'|'bump'|'cushion'|'rumble_strip'|'zebra'
type Feature=[edge:number[],kind:Kind,t:number,node:number]
const features=new Map<string,Feature[]>()
let loading:Promise<void>|undefined
export function loadRoadFeatures(){
  return loading??=unzip('./data/seoul-road-features.bin').then(bytes=>{
    const rows:Feature[]=JSON.parse(new TextDecoder().decode(bytes))
    for(const row of rows){
      const key=row[0].join(',')
      if(!features.has(key))features.set(key,[])
      features.get(key)!.push(row)
    }
  })
}

// MOLIT 도로안전시설 설치 및 관리 지침, 과속방지턱. Circular profile,
// 3.6 m chord, 100 mm rise. Clip the alternating yellow and white bands
// to both kerbs. One pair of shared meshes per road width and design.
const shapes=new Map<string,T.BufferGeometry[]>()
export function hump(width:number,length=3.6,height=.1,flat=0){
  const key=[width,length,height,flat].join(',')
  const cached=shapes.get(key)
  if(cached)return cached
  const radius=length*length/(8*height)+height*.5
  const rise=(s:number)=>flat?height*Math.min(1,(length*.5-Math.abs(s))/((length-flat)*.5)):
    height-s*s/(radius+Math.sqrt(radius*radius-s*s))
  const bands:number[][]=[[],[]]
  const stripe=.59
  for(let j=0;j<16;j++){
    const a=length*(j/16-.5),b=a+length/16
    const half=width*.5
    for(let i=Math.floor((-half+a)/stripe);i*stripe<half+b;i++){
      const edge=(s:number,k:number)=>Math.max(-half,Math.min(half,k*stripe-s))
      const x=edge(a,i),u=edge(a,i+1),z=edge(b,i),v=edge(b,i+1)
      if(x===u&&z===v&&x===z)continue
      const y=rise(a),h=rise(b)
      bands[i&1].push(x,y,a,z,h,b,v,h,b,x,y,a,v,h,b,u,y,a)
    }
  }
  const result=bands.map(vertices=>{
    const geometry=new T.BufferGeometry()
    geometry.setAttribute('position',new T.Float32BufferAttribute(vertices,3))
    geometry.computeVertexNormals()
    return geometry
  })
  shapes.set(key,result)
  return result
}

const bar=new T.BoxGeometry()
export function roadFeatures(batch:Batch,row:number[],a:number,b:number):Control|undefined{
  if(!features.size||row[5]||row[8])return
  const [x,z,u,v,w]=row
  const hits=features.get(Math.round(x*10)+','+Math.round(z*10)+','+Math.round(u*10)+','+Math.round(v*10))
  if(!hits)return
  let control:Control|undefined
  for(const [,kind,t] of hits){
    if(kind==='signal'||kind==='junction'||kind==='uncontrolled'){
      control=kind
      continue
    }
    const length=Math.hypot(u-x,v-z)
    const dx=(u-x)/length,dz=(v-z)/length,grade=(b-a)/length
    const forward=new T.Vector3(dx,grade,dz).normalize(),side=new T.Vector3(dz,0,-dx)
    const basis=new T.Matrix4().makeBasis(side,new T.Vector3().crossVectors(forward,side),forward)
    const place=(s:number,q:number,h:number)=>{
      const d=t*.1+s
      return basis.clone().setPosition(x+dx*d+dz*q,a+grade*d+h,z+dz*d-dx*q)
    }
    const zebra=(height:number)=>{
      for(let q=-w*.5+.67;q<w*.5-.43;q+=.9)
        batch.add(marking,painted,place(0,q,height).scale(new T.Vector3(.478,1,kind==='zebra'?3:4)),0xf4f3e7)
    }
    if(kind==='zebra'){
      zebra(.052)
      continue
    }
    if(kind==='rumble_strip'){
      for(let j=-3;j<=3;j++)
        batch.add(bar,'base',place(j*.31,0,.026).scale(new T.Vector3(w-.46,.041,.114)),0xe5e3d7)
      continue
    }
    // OSM distinguishes short bumps, raised crosswalks, and individual
    // wheel cushions. Their precise dimensions aren't in the node data.
    const width=Math.round((w-.34)*10)/10
    const pieces=kind==='table'?hump(width,6.4,.10,4):
      kind==='cushion'?hump(1.75,2.7,.076,1.35):
      kind==='bump'?hump(width,.86,.078):hump(width)
    const count=kind==='cushion'?Math.max(1,(row[6]+row[7])||1):1
    for(let i=0;i<count;i++){
      const mat=place(0,((i+.5)/count-.5)*width,.012)
      for(let k=0;k<2;k++)batch.add(pieces[k],'base',mat,k?0xf4ad12:0xf2efe3)
    }
    if(kind==='table'){
      batch.add(marking,painted,place(0,0,.119).scale(new T.Vector3(width,1,4.02)),0x535556)
      zebra(.128)
    }
  }
  return control
}
