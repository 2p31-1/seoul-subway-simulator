import assert from 'node:assert/strict'
import {test} from 'node:test'
import {PerspectiveCamera,Vector3} from 'three'
import {Flight} from '../src/scene/flight.ts'

const course={
  length:2000, halfTrain:100,nearest:()=>({stop:{name:'A'},d:0}),
  frame:d=>({x:40,y:5,z:300-d,dx:0,dz:-1,yaw:0}),
  tunnel:d=>d>1300,
  place(d,l,y){const p=this.frame(d);return {...p,y:p.y+y,x:p.x+l}}
}
const held=(...keys)=>key=>keys.includes(key)
const close=(a,b)=>assert.ok(Math.abs(a-b)<1e-6,a+' vs '+b)

test('drone orbits the moving consist and hands off to a stationary free camera',()=>{
  const flight=new Flight(course,()=>3),camera=new PerspectiveCamera()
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

test('free flight moves by elapsed time, follows terrain and returns to the train on reset',()=>{
  const f=new Flight(course,()=>1)
  f.reset('free',200)
  const p=f.position.clone()
  f.move('free',.1,held('forward','left','up','fast'))
  close(f.position.distanceTo(p),4.2)
  f.update('free',200)
  assert.ok(f.position.y>p.y)
  for(let i=0;i<50;i++)f.move('free',.2,held('down'))
  f.update('free',200)
  close(f.position.y,1.6)
  f.reset('free',1000)
  close(f.distance,1101)
})

test('tunnel drone stays ahead of the cab even without a surface map',()=>{
  const f=new Flight(course,()=>Infinity)
  f.reset('drone',1400)
  assert.ok(f.distance>1500&&f.distance<=1518)
  assert.equal(f.sky,false)
  assert.ok(f.position.y>5&&f.position.y<9)
  f.reset('free',1400)
  f.move('free',.2,held('up','fast'))
  f.update('free',1400)
  assert.equal(f.sky,false)
  close(f.position.y,9.2)
})

test('Yongsan drone and reset view face the mall from beyond its south wall in both directions',()=>{
  for(const dir of [1,-1]){
    const local={...course,dir,nearest:()=>({stop:{name:'용산'},d:800}),
      frame:d=>({x:0,y:20,z:dir*(d-800),dx:0,dz:dir,yaw:dir===1?Math.PI:0})}
    const flight=new Flight(local,()=>18),camera=new PerspectiveCamera()
    for(const mode of ['drone','free']){
      flight.reset(mode,800)
      flight.place(camera,mode)
      assert.ok(camera.position.z>177.8)
      assert.ok(camera.getWorldDirection(new Vector3()).z<-.8)
    }
  }
})

test('missing surface tiles never send the camera to infinity',()=>{
  const f=new Flight(course,()=>Infinity)
  f.reset('drone',100)
  assert.ok(f.position.toArray().every(Number.isFinite))
})

function fly(f,seconds,keys=[],fps=60){
  for(let i=0;i<seconds*fps;i++){
    f.move('glide',1/fps,held(...keys))
    f.update('glide',1500)
  }
}

test('glide travels on momentum above a tunnel and can exchange speed for height',()=>{
  const flights=Array.from({length:3},()=>new Flight(course,()=>12))
  const [trim,climb,dive]=flights
  flights.forEach(f=>f.reset('glide',1400))
  const start=trim.position.clone()
  fly(trim,2)
  fly(climb,2,['up'])
  fly(dive,2,['down'])
  assert.ok(trim.sky&&trim.distance>1400&&trim.distance<1500)
  assert.ok(trim.position.z<start.z-45&&trim.position.y<start.y)
  assert.ok(climb.position.y>start.y&&climb.glide.speed<trim.glide.speed)
  assert.ok(dive.position.y<trim.position.y&&dive.glide.speed>trim.glide.speed)
  close(trim.glide.height,trim.position.y-12)
})

test('glider banks into a turn, levels off and follows the pointer',()=>{
  const f=new Flight(course,()=>0),camera=new PerspectiveCamera()
  for(const [key,side] of [['left',-1],['right',1]]){
    f.reset('glide',0)
    fly(f,1,[key])
    f.place(camera,'glide')
    assert.ok((camera.position.x-40)*side>3)
    assert.ok(camera.rotation.z*side<-.2)
    fly(f,2)
    f.place(camera,'glide')
    assert.ok(Math.abs(camera.rotation.z)<.01)
  }
  f.reset('glide',0)
  f.look('glide',160,90)
  f.place(camera,'glide')
  const look=camera.getWorldDirection(new Vector3())
  assert.ok(look.x>.5&&look.y<-.25)
  fly(f,1)
  assert.ok(f.position.x>45)
})

test('glide propulsion depletes, coasts and recharges for another burst',()=>{
  const f=new Flight(course,()=>0)
  f.reset('glide',0)
  fly(f,1,['fast'])
  assert.ok(f.glide.boosting&&f.glide.speed>45&&f.glide.boost<.25)
  fly(f,.5,['fast'])
  assert.equal(f.glide.boosting,false)
  close(f.glide.boost,0)
  fly(f,4)
  close(f.glide.boost,1)
  const speed=f.glide.speed
  assert.ok(speed>26)
  fly(f,.5,['fast'])
  assert.ok(f.glide.boosting&&f.glide.speed>speed+8)
  f.reset('glide',0)
  close(f.glide.boost,1)
  assert.equal(f.glide.boosting,false)
})

test('glide is frame-rate independent and keeps clearance over a ridge and missing tiles',()=>{
  const terrain=(x,z)=>z<220?Infinity:z<255?140:0
  const a=new Flight(course,terrain),b=new Flight(course,terrain)
  for(const [f,fps] of [[a,30],[b,120]]){
    f.reset('glide',0)
    for(let i=0;i<fps*4;i++){
      f.move('glide',1/fps,held('forward','down'))
      f.update('glide',0)
      assert.ok(f.position.toArray().every(Number.isFinite))
      assert.ok(f.glide.height>=9&&f.sky)
    }
    assert.ok(f.position.z<220)
  }
  close(a.position.distanceTo(b.position),0)
  close(a.glide.speed,b.glide.speed)
})

test('glide anticipates roofs with three probes per frame and measures altitude over ground',()=>{
  let probes=0
  const f=new Flight(course,()=>10,(x,z)=>{
    probes++
    return z<=270&&z>220?154:-Infinity
  })
  f.reset('glide',0)
  const start=f.position.y
  probes=0
  f.move('glide',.2,held())
  f.update('glide',0)
  assert.equal(probes,3)
  assert.ok(f.position.z>270&&f.position.y>start)
  fly(f,1.5)
  assert.ok(f.position.z<270&&f.position.z>220)
  assert.ok(f.position.y>=158)
  close(f.glide.height,f.position.y-10)
})
