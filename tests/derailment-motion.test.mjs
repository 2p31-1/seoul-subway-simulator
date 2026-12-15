import assert from 'node:assert/strict'
import {test} from 'node:test'
import {Object3D,Vector3} from 'three'
import {derailCar} from '../src/scene/derailment.ts'

const incident={cause:'overspeed',speed:110,limit:65,position:200,side:1,elapsed:3.6,duration:3.6,car:0}
const point=(car,z,y=.82)=>car.localToWorld(new Vector3(0,y,z))

function pose(i,changes={},tunnel=false,length=19.5){
  const car=new Object3D()
  car.position.z=i*length
  derailCar(car,i,length,{...incident,...changes},tunnel)
  return car
}

test('the leading end drops first and the disturbance travels down the train',()=>{
  const start=pose(0,{elapsed:0})
  assert.equal(start.position.length(),0)
  assert.equal(start.quaternion.w,1)
  const lead=pose(0,{elapsed:.2})
  assert.ok(point(lead,-9.75).x>0&&point(lead,-9.75).y<.82)
  assert.ok(Math.abs(point(lead,9.75).x)<1e-10)
  assert.equal(pose(4,{elapsed:.8}).position.x,0)
  const head=pose(0),middle=pose(4),tail=pose(9)
  assert.ok(head.position.x>2&&head.position.y<-.1)
  assert.ok(point(head,0,4).x>head.position.x+.4)
  assert.ok(head.position.x>middle.position.x&&middle.position.x>tail.position.x&&tail.position.x>0)
  assert.ok(pose(4,{car:4}).position.x>pose(0,{car:4}).position.x)
  const settled=pose(9,{elapsed:10})
  assert.deepEqual(settled.position,tail.position)
  assert.deepEqual(settled.quaternion.toArray(),tail.quaternion.toArray())
})

test('coupling points coincide through the slide in both travel directions on a graded straight',()=>{
  for(const length of [9,19.5])for(const side of [-1,1])for(const cause of ['overspeed','collision','buffer']){
    for(const car of [0,4])for(let frame=0;frame<=36;frame++){
      let rear
      for(let i=0;i<10;i++){
        const body=new Object3D()
        body.position.set(150,11,-60)
        body.rotation.set(.032,side>0?.41:.41+Math.PI,-.06,'YXZ')
        body.translateZ(length*i)
        derailCar(body,i,length,{...incident,side,car,cause,elapsed:frame/10},false)
        if(rear)assert.ok(rear.distanceTo(point(body,-length/2))<1e-9)
        rear=point(body,length/2)
      }
    }
  }
})

test('all ten cars settle with couplers aligned around a bend',()=>{
  for(const side of [-1,1]){
    const length=19.5,radius=165
    let ahead
    for(let i=0;i<10;i++){
      const angle=i*length/radius
      const body=new Object3D()
      body.position.set(side*radius*(1-Math.cos(angle)),0,radius*Math.sin(angle))
      body.rotation.y=side*angle
      derailCar(body,i,length,{...incident,side},false,ahead)
      if(ahead)assert.ok(point(ahead,length/2).distanceTo(point(body,-length/2))<1e-9)
      ahead=body
    }
  }
})

test('impacts leave the leading joint at the contact distance and scale with speed',()=>{
  for(const cause of ['collision','buffer']){
    for(let frame=0;frame<=36;frame++){
      const car=pose(0,{cause,elapsed:frame/10})
      assert.ok(Math.abs(point(car,-9.75).z+9.75)<1e-10)
    }
    assert.ok(pose(0,{cause,speed:10}).position.x<pose(0,{cause}).position.x)
    assert.ok(pose(0,{cause}).position.x<pose(0).position.x)
  }
})

test('restricted clearance limits both platform and roof displacement on either side',()=>{
  for(const side of [-1,1])for(let frame=0;frame<=36;frame++){
    const car=pose(0,{side,elapsed:frame/10},true)
    for(const end of [-9.75,9.75]){
      assert.ok(Math.abs(point(car,end,1.2).x)<.115)
      assert.ok(Math.abs(point(car,end,4.1).x)<.27)
    }
    if(frame===36)assert.ok(side*car.position.x>0&&side*point(car,0,4).x>.15)
  }
})
