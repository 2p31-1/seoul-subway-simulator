// wayside.ts·waysideBoards.ts: 구간마다 인스턴스 행렬·색의 CRC와 표지 캔버스 명령, 신호등 색을 기록한다.
import * as T from 'three'
import {crc32} from 'node:zlib'
import {Batch} from '../../../src/scene/geometry.ts'
import {wayside,updateWayside} from '../../../src/scene/wayside.ts'
import {Simulation} from '../../../src/simulation.ts'
import {courses} from './wayside-plan.mjs'

const crc=a=>crc32(new Uint8Array(a.buffer,a.byteOffset,a.byteLength))
// 캔버스에 한 일을 순서대로 적는 대역.
function recorder(log){
  return new Proxy({},{
    set:(_,k,v)=>{log.push(['='+k,v?.stops?['gradient',v.args,v.stops]:v]);return true},
    get:(_,k)=>(...args)=>{
      if(k==='createRadialGradient'){const g={args,stops:[],addColorStop(at,c){g.stops.push([at,c])}};return g}
      log.push([k,...args.map(a=>a instanceof Path2D?a.text:a)])
    }
  })
}
export function chunks(){
  globalThis.Path2D=class{constructor(text){this.text=text}}
  let log
  globalThis.document={createElement:()=>({getContext:()=>recorder(log=[])})}
  const signs={},out=[]
  class Kit{
    items=new Map()
    has(key){return this.items.has(key)}
    material(key){if(!this.has(key))this.items.set(key,Object.assign(new T.MeshBasicMaterial(),{name:key}));return this.items.get(key)}
    sign(key,texture,brightness){
      const {width,height}=texture.image
      signs[key]??={width,height,brightness,log}
      this.items.set(key,Object.assign(new T.MeshBasicMaterial(),{name:key}))
    }
    ownSign(){} dropSign(){}
  }
  for(const {key,dir,plan,course:c} of courses()){
    const kit=new Kit(),sim=new Simulation(c,plan,'drive'),step=key==='K1'?60:300
    for(let a=-180;a<c.length+180;a+=step){
      const b=new Batch(c,kit)
      wayside(b,a,a+step);b.finish()
      const draws=b.group.children.map(m=>{
        const n=m.count,from=m.instanceMatrix.array,x=new Float32Array(n*12)
        for(let i=0;i<n;i++)for(let j=0;j<12;j++)x[i*12+j]=from[i*16+(j/3|0)*4+j%3]
        return [m.material.name,n,crc(x),crc(m.instanceColor.array)]
      })
      const lamps=[],mesh=b.group.children.find(m=>m.geometry.type==='CircleGeometry')
      if(mesh)for(const k of [0,1,2,3]){
        sim.position=a+step*(k*.4-.5);sim.phase='driving'
        plan.service={start:100+k,times:{},opposing:[[[a+900,0,90],[a-900,130,130]]]}
        updateWayside(b,sim);lamps.push(crc(mesh.instanceColor.array))
      }
      if(draws.length)out.push({key,dir,a,step,draws,lamps})
    }
  }
  return {signs,chunks:out}
}
export function shapes(){
  return [new T.CircleGeometry(.5,24),new T.CylinderGeometry(.5,.5,1,32),new T.CylinderGeometry(.5,.61,1,24,1,true,-Math.PI/2,Math.PI)].map(g=>{
    const {position,normal,uv}=g.attributes,n=position.count,x=new Float32Array(n*8)
    for(let i=0;i<n;i++)x.set([...position.array.subarray(i*3,i*3+3),...normal.array.subarray(i*3,i*3+3),...uv.array.subarray(i*2,i*2+2)],i*8)
    return [n,crc(x),crc(new Uint32Array(g.index.array))]
  })
}
