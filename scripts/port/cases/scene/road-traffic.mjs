// 실제 도로에서 만든 차로 위의 차량과 횡단보도. 시각을 이어 가고, 칸을 바꾸고, 되돌리고, 건너뛴다.
import * as T from 'three'
import {lanes,eachVehicle,lanePosition,RoadTraffic} from '../../../../src/scene/road-traffic.ts'
import {corrected} from '../../../../src/scene/road-grade.ts'
import {streetLighting} from '../../../../src/scene/street-finish.ts'
import {walkerLocation,walking,secondsLeft,crossingPairs} from '../../../../src/scene/road-crossing.ts'
import {draws} from '../../encode.mjs'
import {surfaces} from '../../fixture.mjs'
import {countdown} from '../../../../src/scene/street-signals.ts'
import {streets,ground} from './roads.mjs'
/** RoadTile이 차로를 만드는 식에서 형상과 무관한 부분만 남긴 것. */
export function tile(roads,i,j,visible){
  const out=[]
  for(const row of corrected(roads[i+','+j]??[])){
    const [x,z,u,v,width,bridge,forward,back,freeway,salt,chain,crossing,begin=0,end=0]=row,length=Math.hypot(u-x,v-z)
    if(length<1||width<6||row.length<12)continue
    const a=ground(x,z)*.05,b=ground(u,v)*.05,dx=(u-x)/length,dz=(v-z)/length,first=out.length
    out.push(...lanes({x,z,a,b,length,dx,dz,width,forward,back,freeway:!!freeway,salt,entry:begin*.01,exit:end*.01,offset:chain*.1}))
    const site=crossing>0&&length>9?{x:(x+u)/2,y:(a+b)/2,z:(z+v)/2,dx,dz,width,forward,back,divided:!!row[24],control:['signal','junction',undefined][(salt+chain)%3],
      turns:row[20]??0,grade:(b-a)/length,axis:Number(Math.abs(dx)<Math.abs(dz)),visible}:undefined
    if(site)for(const lane of out.slice(first)){lane.crossing=site;lane.stop=lane.offset+(lane.sign>0?length*.5-4:length*.5+4)}
  }
  return out
}
// 실행하는 동안 처음 만든 순서를 따르지 않게 노선별 버스는 첫 행렬의 비트 순서로 늘어놓는다.
const bits=a=>[...new Uint32Array(a.buffer,a.byteOffset,12)]
const order=(a,b)=>{const u=bits(a),v=bits(b);for(let i=0;i<12;i++)if(u[i]!==v[i])return u[i]-v[i];return 0}
const pools=t=>{
  const list=o=>draws(o).filter(d=>d.instances.length&&d.visible).map(d=>d.instances)
  if(!t.group.visible)return []
  const named=o=>/^\S+ \S+$/.test(o.name)&&!/^(far|Vehicle)/.test(o.name)
  return [...t.group.children.filter(o=>!named(o)).flatMap(list),...t.group.children.filter(named).flatMap(list).sort(order)]
}
const packed=m=>{
  const a=m.instanceMatrix.array,c=m.instanceColor?.array,out=new Float32Array(m.count*15)
  for(let i=0;i<m.count;i++){for(let k=0;k<4;k++)for(let r=0;r<3;r++)out[i*15+k*3+r]=a[i*16+k*4+r];for(let r=0;r<3;r++)out[i*15+12+r]=c[i*3+r]}
  return out
}
export default {
  traffic:async()=>{
    const roads=await streets(),kit=await surfaces(),scene=new T.Scene(),output=[]
    const traffic=new RoadTraffic(scene,kit),visible={visible:true}
    const all=new Map(),load=(u,v)=>{
      for(const k of [...all.keys()]){const [i,j]=k.split(',').map(Number);if(Math.abs(i-u)>2||Math.abs(j-v)>2)all.delete(k)}
      for(let i=u-2;i<=u+2;i++)for(let j=v-2;j<=v+2;j++)if(!all.has(i+','+j))all.set(i+','+j,tile(roads,i,j,visible))
    }
    const steps=[]
    const add=(x,z,times,mode='day',extra={})=>times.forEach((time,n)=>steps.push({x,z,time,mode,shown:true,visible:true,...extra,n}))
    add(1500,-400,[30,30.1,31.7,45,52.4,70,78]);add(1760,-430,[78.1,84,92],'night');add(1760,-430,[130,131],'dusk')
    add(1990,-520,[131.4]);add(1990,-520,[90,90.5]);add(1990,-520,[91],'night',{visible:false});add(1990,-520,[93],'night',{shown:false});add(1990,-520,[94.2],'night')
    add(-3000,5800,[200,201.3,212,214,228.6,240.25,250],'night');add(6500,2300,[251,252,263,274],'dusk');add(3600,-6200,[300.5,311])
    // 잔여 시간 표시가 보이는 거리에서 한 주기를 지켜본다.
    const sites=Object.keys(roads).flatMap(k=>tile(roads,...k.split(',').map(Number),visible).map(l=>l.crossing)).filter(c=>c&&countdown(c))
    if(!sites.length)throw Error('잔여 시간 표시가 있는 횡단보도가 없음')
    for(const c of [sites[0],sites.at(-1)])add(c.x+4,c.z-7,Array.from({length:36},(_,i)=>400+i*3.7),'night')
    let last=''
    for(const s of steps){
      const u=Math.floor(s.x/250),v=Math.floor(s.z/250),key=u+','+v,force=key!==last
      if(force){load(u,v);last=key}
      s.force=force;visible.visible=s.shown;streetLighting(kit,s.mode)
      traffic.update(s.x,s.z,s.time,s.visible,all.values(),force)
      const {lights,leds,walkers}=traffic.crossings
      output.push({cars:pools(traffic),people:[lights,leds,walkers].map(packed)})
    }
    return {input:steps,output}
  },
  model:async()=>{const scene=new T.Scene();new RoadTraffic(scene,await surfaces())
    // 빈 인스턴스 그리기는 목록에서 빠지므로 하나씩 있는 것으로 한다.
    scene.traverse(o=>{if(o.isInstancedMesh)o.count=1})
    // 웹은 물체에만 이름을 붙인다. Rust는 그 이름을 재질에 쓴다.
    scene.traverse(o=>{if(o.isMesh&&!o.material.name)o.material.name=o.name})
    return {input:null,output:draws(scene).map(d=>({...d,instances:null,sphere:null,visible:true,material:undefined}))}},
  vehicles:async()=>{
    const roads=await streets(),lane=tile(roads,12,-2,{visible:true})[3],out=[]
    for(const t of [0,17.3,-400,1e5])eachVehicle(lane,t,(k,s)=>out.push([k,s,lanePosition(lane,s,new T.Vector3())]))
    return {input:null,output:out}
  },
  walking:()=>{
    const out=[]
    for(let t=40;t<100;t+=.7)for(let id=0;id<3;id++){const w=walking(t,14,id);out.push(w.active?[w.q,w.s,+w.walk]:null,secondsLeft(t))}
    return {input:null,output:out}
  }}
