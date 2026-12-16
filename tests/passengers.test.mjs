import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {Passengers} from '../src/scene/passengers.ts'
import {getTrainSpec} from '../src/train/fleet.ts'
import {saloonProfile,seatKind} from '../src/train/saloon-profile.ts'

test('Kg keeps both long-bank and short-bank priority riders as demand rises',()=>{
  const spec=getTrainSpec('Kg'),car=new T.Group(),people=new Passengers(new T.Scene())
  const train={...spec,cars:[car]},st={i:4,index:4,d:0,half:99,edge:1.7,stop:{name:'강남'}}
  const sim={plan:{service:{}},position:0,elapsed:0,course:{
    line:{train:spec},halfTrain:10,nearest:()=>st,doorSide:()=>1,place:(d,x,y)=>({x,y,z:d,yaw:0})
  }}
  const snapshot=(hour,dt=100)=>{
    sim.elapsed+=dt
    sim.serviceTime=hour*3600
    people.update(train,sim,0,new T.Vector3(),true)
    const riders=[]
    for(const m of car.children){
      if(m.name!=='객실 승객'&&!m.name.startsWith('교통약자석'))continue
      for(let i=0;i<m.count;i++){
        const matrix=new T.Matrix4()
        m.getMatrixAt(i,matrix)
        riders.push({mesh:m.id,priority:m.name!=='객실 승객',matrix:matrix.toArray()})
      }
    }
    return riders
  }
  const low=snapshot(12)
  assert.deepEqual(snapshot(8,0),low)
  const peak=snapshot(8)
  assert.deepEqual(snapshot(8,0),peak)
  const senior=peak.filter(r=>r.priority)
  assert.equal(peak.length-senior.length,30)
  assert.equal(senior.length,10)
  assert.equal(senior.filter(r=>Math.abs(r.matrix[14])<7).length,6)
  const {pitch}=saloonProfile(spec)
  for(const side of [-1,1])for(let j=1;j<spec.doors.length;j++){
    const mid=(spec.doors[j-1]+spec.doors[j])/2
    for(let k=0;k<7;k++){
      const kind=seatKind(spec,side,mid,k),z=mid+(k-3)*pitch
      const at=peak.filter(r=>Math.sign(r.matrix[12])===side&&Math.abs(r.matrix[14]-z)<.001)
      if(kind==='regular')assert.equal(at.length,1)
      if(kind==='maternity')assert.equal(at.length,0)
      assert.ok(at.every(r=>r.priority===(kind==='priority')))
    }
  }
  assert.ok(low.length>0&&low.length<peak.length)
  for(const r of low)assert.ok(peak.some(p=>p.mesh===r.mesh&&p.matrix.every((v,i)=>v===r.matrix[i])))
  people.dispose()
})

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
