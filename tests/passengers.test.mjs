import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {Passengers} from '../src/scene/passengers.ts'

test('Passengers keep their seats through body roll, car changes, camera moves and visibility toggles',()=>{
  const scene=new T.Scene(),car=new T.Group(),next=new T.Group()
  scene.add(car,next)
  const people=new Passengers(scene)
  const train={cars:[car,next],doors:[-7.5,-2.5,2.5,7.5],width:3.1,floor:1.1,length:20}
  const platform={i:4,index:4,d:0,half:99,edge:1.7}
  const sim={plan:{service:{}},serviceTime:8*3600,position:0,course:{
    line:{train:{code:'K1',doorWidth:1.3}},halfTrain:20,nearest:()=>platform,
    doorSide:()=>1,place:(d,x,y)=>({x,y,z:d,yaw:0})
  }}
  const eye=new T.Vector3(0,2.7,1)
  people.update(train,sim,0,eye,true)
  const rider=car.children.find(m=>m.count)
  assert.ok(rider)
  const platformCrowd=scene.children.filter(m=>m.isInstancedMesh)
  assert.ok(platformCrowd.length>0)
  const version=rider.instanceMatrix.version
  car.rotation.set(.02,.39,.074,'YXZ')
  car.position.set(320,14,520)
  const seated=car.localToWorld(eye.clone())
  people.update(train,sim,0,seated,true)
  assert.equal(rider.instanceMatrix.version,version)
  const first=new T.Matrix4()
  rider.getMatrixAt(0,first)
  const original=rider.count
  people.update(train,sim,0,car.localToWorld(new T.Vector3().setFromMatrixPosition(first)),true)
  assert.ok(rider.count<original)
  people.update(train,sim,1,eye,true)
  assert.ok(!car.children.some(m=>m.visible)&&next.children.some(m=>m.visible))
  people.update(train,sim,1,eye,false)
  assert.ok([...car.children,...next.children,...platformCrowd].every(m=>!m.visible))
  people.dispose()
  assert.equal(next.children.length+car.children.length,0)
  assert.equal(scene.children.length,2)
})
