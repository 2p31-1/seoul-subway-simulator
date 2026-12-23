import assert from 'node:assert/strict'
import {test} from 'node:test'
import {PerspectiveCamera,Vector3} from 'three'
import {Flight,flightKey} from '../src/scene/flight.ts'
import {Solids} from '../src/scene/solids.ts'

const around=(ground,shells=()=>[])=>({ground,open:()=>false,solids:new Solids(),ready:()=>true,stamp:()=>0,shells})
const line={train:{floor:1.1}}
const course={
  line,layoutSign:()=>1,
  length:2000, halfTrain:100,nearest:()=>({stop:{name:'A'},d:-900,half:80,side:1,edge:1.6}),
  frame:d=>({x:40,y:5,z:300-d,dx:0,dz:-1,yaw:0}),
  tunnel:d=>d>1300,
  place(d,l,y){const p=this.frame(d);return {...p,y:p.y+y,x:p.x+l}}
}
const held=(...keys)=>key=>keys.includes(key)
const close=(a,b)=>assert.ok(Math.abs(a-b)<1e-6,a+' vs '+b)

test('drone orbits the moving consist and hands off to a stationary free camera',()=>{
  const flight=new Flight(course,around(()=>3)),camera=new PerspectiveCamera()
  flight.reset('drone',100)
  const start=flight.position.clone()
  flight.update('drone',158)
  close(start.z-flight.position.z,58)
  flight.zoom(120)
  flight.look('drone',-80,45)
  flight.place(camera,'drone')
  const orientation=camera.getWorldDirection(new Vector3())
  close(orientation.distanceTo(new Vector3(40,7,142).sub(camera.position).normalize()),0)
  const saved=camera.position.clone()
  flight.reset('free',158,camera)
  flight.update('free',1100)
  flight.place(camera,'free')
  close(saved.distanceTo(camera.position),0)
  close(orientation.distanceTo(camera.getWorldDirection(new Vector3())),0)
  close(flight.distance,300-saved.z)
})

test('a walker falls onto the land, and returns to the train on reset',()=>{
  const f=new Flight(course,around(()=>1))
  f.reset('free',200)
  assert.ok(f.position.y>10)
  let mode='free'
  for(let i=0;i<120;i++){mode=f.move(mode,1/60,held());f.update(mode,200)}
  assert.equal(mode,'free')
  close(f.position.y,2.62)
  const p=f.position.clone()
  for(let i=0;i<60;i++)f.move('free',1/60,held('forward'))
  assert.ok(f.position.distanceTo(p)>3.5)
  f.reset('free',1000)
  close(f.distance,1101)
})

test('a double jump changes the mode, and landing changes it back',()=>{
  const f=new Flight(course,around(()=>1))
  f.reset('free',200)
  let mode='free'
  const run=(seconds,...keys)=>{for(let i=0;i<seconds*60;i++){mode=f.move(mode,1/60,held(...keys));f.update(mode,200)}}
  run(2);run(.1,'up');run(.05);run(.1,'up')
  assert.equal(mode,'glide')
  run(2,'up')
  assert.ok(f.position.y>14&&f.sky)
  run(4,'down');run(1)
  assert.equal(mode,'free')
  close(f.position.y,2.62)
})

test('0 starts high above the track, or goes on from another view in the air',()=>{
  const f=new Flight(course,around(()=>12)),camera=new PerspectiveCamera()
  f.reset('glide',1400)
  close(f.position.y,127)
  assert.ok(f.sky&&f.person.flying)
  f.reset('drone',100);f.place(camera,'drone')
  f.reset('glide',100,camera);f.place(camera,'glide')
  close(f.position.distanceTo(camera.position),0)
})

test('at a station the walk starts on the platform, clear of what stands on it',()=>{
  const deck=(x0,x1,y0,y1,z0,z1)=>[x1-x0,0,0,0,0,y1-y0,0,0,0,0,z1-z0,0,(x0+x1)/2,(y0+y1)/2,(z0+z1)/2,1]
  const at={...course,nearest:()=>({stop:{name:'A'},d:280,half:80,side:1,edge:1.6})}
  const position=[],index=[]
  for(const y of [-.5,.5])for(const z of [-.5,.5])for(const x of [-.5,.5])position.push(x,y,z)
  for(const [a,b,c,d] of [[0,1,3,2],[4,5,7,6],[0,1,5,4],[2,3,7,6],[0,2,6,4],[1,3,7,5]])index.push(a,b,c,a,c,d)
  // A platform beside the first car, z 14, and a column in the way.
  const matrices=[...deck(41.6,46,5.6,6.1,-60,100),...deck(42.6,43.2,6.1,9,13.7,14.3)]
  const f=new Flight(at,around(()=>1,()=>[{position,index,matrices,count:2,sphere:[0,0,0,.9]}]))
  f.reset('free',200)
  for(let i=0;i<60;i++)f.move('free',1/60,held())
  close(f.position.y,7.72)
  assert.ok(f.person.grounded&&Math.abs(f.position.z-14)>.5&&Math.abs(f.position.z-14)<3)
})

test('keys: the drone keeps its own, a person has jump, crouch and run',()=>{
  assert.equal(flightKey('drone','ShiftLeft'),'fast')
  assert.equal(flightKey('drone','Space'),undefined)
  for(const mode of ['free','glide']){
    assert.equal(flightKey(mode,'Space'),'up')
    assert.equal(flightKey(mode,'ShiftRight'),'down')
    assert.equal(flightKey(mode,'ControlLeft'),'fast')
    assert.equal(flightKey(mode,'KeyR'),undefined)
  }
  assert.equal(flightKey('free','constructor'),undefined)
})

test('tunnel drone stays ahead of the cab even without a surface map',()=>{
  const f=new Flight(course,around(()=>Infinity))
  f.reset('drone',1400)
  assert.ok(f.distance>1500&&f.distance<=1518)
  assert.equal(f.sky,false)
  assert.ok(f.position.y>5&&f.position.y<9)
  f.reset('free',1400)
  f.update('free',1400)
  assert.equal(f.sky,false)
  close(f.position.y,7.55)
})

test('Yongsan drone and reset view face the mall from beyond its south wall in both directions',()=>{
  for(const dir of [1,-1]){
    const local={...course,dir,nearest:()=>({stop:{name:'용산'},d:800,half:80}),
      frame:d=>({x:0,y:20,z:dir*(d-800),dx:0,dz:dir,yaw:dir===1?Math.PI:0})}
    const flight=new Flight(local,around(()=>18)),camera=new PerspectiveCamera()
    for(const mode of ['drone','free']){
      flight.reset(mode,800,mode==='free'?camera:undefined)
      flight.place(camera,mode)
      assert.ok(camera.position.z>177.8)
      assert.ok(camera.getWorldDirection(new Vector3()).z<-.8)
    }
  }
})

test('missing surface tiles never send the camera to infinity',()=>{
  const f=new Flight(course,around(()=>Infinity))
  f.reset('drone',100)
  assert.ok(f.position.toArray().every(Number.isFinite))
})
