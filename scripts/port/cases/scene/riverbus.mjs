// riverbus.ts·riverbus-route.ts: 배 위치, 선착장·배·부표의 형상, 프레임마다 바뀌는 값.
import * as T from 'three'
import {RiverBus} from '../../../../src/scene/riverbus.ts'
import {jamsilBuoys,piers,riverLines,riverSailings} from '../../../../src/scene/riverbus-route.ts'
import {random} from '../../../../src/scene/geometry.ts'
import {ops} from './city-kit.mjs'

const clocks=[-3600,0,36000,79200,79200.5,35999.9]
for(let t=36000;t<80000;t+=97.3)clocks.push(t)
// 출발 105초 전, 출발, 도착의 앞뒤.
for(const l of riverLines)for(const d of [-105.1,-105,-2,0,1e-9,60*19,60*18])clocks.push(l.first*60+d)
const rng=random(719),frames=[[0,1,0,40000,'day',false]]
for(const p of piers)for(const mode of ['day','dusk','night'])for(let k=0;k<6;k++)
  frames.push([p.x+(rng()-.5)*4000,12+rng()*90,p.z+(rng()-.5)*4000,39000+rng()*36000,mode,rng()<.3])
for(let h=0;h<24;h++){
  const t=40920+h*977.7,b=riverSailings(t)[0]
  if(b)frames.push([b.x+5,20,b.z-9,t,'day',h%5===0])
}
for(const l of riverLines)for(const d of [-60,-1.2,.4])frames.push([piers[l.from].x,20,piers[l.from].z,l.first*60+d,'night',false])

const bus=new RiverBus(new T.Scene()),eye=new T.Vector3()
const parts=g=>g.children.slice(0,3).map(m=>m.geometry)
function update([x,y,z,clock,mode,low]){
  bus.update(eye.set(x,y,z),clock,mode,low)
  if(!bus.root.visible)return null
  const channel=bus.channel?.mesh.visible??false
  const boats=bus.boats.filter(b=>b.visible)
  return {lights:bus.lights.color.r,signs:bus.signs.color.r,terminals:piers.map((p,i)=>bus.terminals[i]?.visible??false),channel,
    lamps:channel&&bus.channel.lamps.visible?bus.channel.colors.array.slice():null,
    foam:bus.spray?.material.color.r??null,
    boats:boats.map(b=>{
      const [,,,foam,bridge]=b.children
      for(const o of [b,foam,bridge])o.updateMatrix()
      return {name:b.name,hull:b.matrix.clone(),foam:foam.visible?foam.matrix.clone():null,bridge:bridge.visible?bridge.matrix.clone():null}
    })}
}
const shown=()=>{
  update([piers[7].x,20,piers[7].z,riverLines[3].first*60,'night',false])
  for(const p of piers)update([p.x,20,p.z,0,'day',false])
}
export default {
  sailings:()=>({input:clocks,output:clocks.map(c=>riverSailings(c).map(s=>[s.line,s.trip,s.section,s.x,s.z,s.heading,s.speed,s.boarding,s.at??null]))}),
  terminals:()=>(shown(),{input:null,output:bus.terminals.map(t=>({name:t.name,world:t.matrixWorld.identity().compose(t.position,t.quaternion,t.scale),parts:parts(t)}))}),
  boat:()=>(shown(),{input:null,output:[...parts(bus.boats[0]),bus.boats[0].children[3].geometry,bus.boats[0].children[4].geometry]}),
  channel:()=>(shown(),{input:null,output:{floats:bus.channel.mesh.geometry,lamps:bus.channel.lamps.geometry.attributes.position.array,count:jamsilBuoys.length}}),
  materials:()=>(shown(),{input:null,output:[bus.shell,bus.lights,bus.signs,bus.spray.material,bus.channel.lamps.material,
    {size:bus.channel.lamps.material.size,attenuated:bus.channel.lamps.material.sizeAttenuation}]}),
  frames:()=>(shown(),{input:frames,output:frames.map(update)}),
  drawings:()=>(shown(),{input:[bus.signs.map,bus.spray.material.map,bus.channel.lamps.material.map].map(ops),output:['same','same','same']})
}
