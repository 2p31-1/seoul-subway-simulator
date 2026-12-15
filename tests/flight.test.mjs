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
