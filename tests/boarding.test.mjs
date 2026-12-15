import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {Boarding} from '../src/scene/boarding.ts'
import {Passengers} from '../src/scene/passengers.ts'

function setup(){
  const st={i:3,index:3,d:0,edge:1.7,half:99,stop:{transfers:['K3']}}
  const s={phase:'open',stage:0,doors:1,current:st,speed:0,plan:{service:{}},serviceTime:8*3600,position:0}
  const flow=new Boarding()
  const update=()=>flow.update(s,st,8,.71)
  update()
  return {s,st,flow,update}
}

test('Exchange requires a full opening at the current stop, and alighters clear the doorway first',()=>{
  const {s,st,flow,update}=setup()
  s.stage=1.25
  for(const override of [{doors:.92},{phase:'stopped'},{phase:'opening'},{speed:2},{current:{index:1}}]){
    const saved={...s}
    Object.assign(s,override)
    assert.equal(update(),0)
    Object.assign(s,saved)
  }
  const pair=flow.doors.find(d=>d.leaving&&d.entering)
  assert.ok(pair)
  const revision=update()
  assert.ok(pair.out>0&&pair.out<1)
  assert.equal(pair.into,0)
  assert.equal(update(),revision)
  s.stage=5
  update()
  assert.equal(pair.out,1)
  assert.equal(pair.into,1)
  const riders=flow.doors.map(d=>d.entering??(d.leaving?undefined:d.aboard))
  s.phase='driving'
  const next={...st,index:4,i:4}
  flow.update(s,next,8,.71)
  assert.deepEqual(flow.doors.map(d=>d.aboard),riders)
  assert.ok(flow.doors.every(d=>!d.out&&!d.into))
})

test('Early closure clears walkers, holds the queue and does not repeat a trip on reopening',()=>{
  const {s,flow,update}=setup()
  const pair=flow.doors.find(d=>d.leaving&&d.entering)
  s.stage=1
  update()
  s.phase='closing'
  s.stage=1.45
  update()
  assert.equal(pair.out,1)
  assert.equal(pair.into,0)
  s.phase='closed'
  s.doors=0
  update()
  s.phase='open'
  s.doors=1
  s.stage=0
  update()
  assert.equal(pair.out,1)
  assert.equal(pair.into,0)
  s.stage=5
  const done=update()
  assert.equal(pair.into,1)
  s.phase='closing'
  update()
  s.phase='open'
  s.stage=0
  assert.equal(update(),done)
})

test('At the final stop all standing riders leave and no one boards',()=>{
  const {s,st,flow}=setup()
  s.current=s.final={...st,index:4,i:4}
  s.phase='end'
  flow.update(s,s.current,8,.71)
  assert.ok(flow.doors.some(d=>d.aboard))
  assert.ok(flow.doors.every(d=>(!d.aboard||d.out===1)&&!d.entering&&!d.waiting))
})

for(const sign of [-1,1])test('Walkers cross only the open side '+sign+' and settle in the current coach',()=>{
  const {s,st}=setup()
  const scene=new T.Scene(),car=new T.Group()
  scene.add(car)
  const people=new Passengers(scene)
  const train={cars:[car],doors:[-7.5,-2.5,2.5,7.5],width:3.1,floor:1.1,length:20}
  s.course={line:{train:{code:'K2',doorWidth:1.3}},halfTrain:10,nearest:()=>st,
    doorSide:()=>sign,place:(d,x,y)=>({x,y,z:-d,yaw:0})}
  const draw=(stage,on=true)=>{
    s.stage=stage
    people.update(train,s,0,new T.Vector3(0,2.5,0),on)
  }
  draw(0)
  const world=()=>scene.children.filter(m=>m.isInstancedMesh&&m.visible)
  const positions=()=>world().flatMap(m=>Array.from({length:m.count},(_,i)=>{
    const matrix=new T.Matrix4()
    m.getMatrixAt(i,matrix)
    return new T.Vector3().setFromMatrixPosition(matrix)
  }))
  const aboard=()=>car.children.filter(m=>m.name==='입석 승객'&&m.visible).reduce((n,m)=>n+m.count,0)
  const initial=aboard()
  assert.ok(positions().every(p=>p.x*sign>st.edge))
  draw(1.25)
  assert.ok(positions().every(p=>p.x*sign>0))
  assert.ok(positions().some(p=>Math.abs(p.x)<st.edge&&train.doors.some(z=>Math.abs(z-p.z)<.28)))
  assert.ok(world().some(m=>m.morphTexture?.image.data.some(v=>v<0)))
  draw(3,false)
  assert.equal(world().length,0)
  draw(5)
  assert.ok(positions().every(p=>p.x*sign>st.edge))
  assert.ok(aboard()>initial)
  people.dispose()
  assert.equal(scene.children.length,1)
  assert.equal(car.children.length,0)
})

test('A skipped door warning cannot leave riders on the threshold in motion',()=>{
  const {s,flow,update}=setup()
  s.stage=1.3
  update()
  assert.ok(flow.doors.some(d=>d.out>0&&d.out<1))
  s.phase='driving'
  s.speed=2
  s.doors=0
  update()
  assert.ok(flow.doors.every(d=>Number.isInteger(d.out)&&Number.isInteger(d.into)))
})

test('Line 1 seat positions follow the six- and seven-place benches',()=>{
  for(const [number,count,pitch] of [['312025',6,.48],['311047',7,.45]]){
    const {s,st}=setup()
    const scene=new T.Scene(),car=new T.Group()
    scene.add(car)
    const people=new Passengers(scene)
    const train={cars:[car],doors:[-7.5,-2.5,2.5,7.5],width:3.1,floor:1.1,length:20}
    s.course={line:{train:{code:'K1',doorWidth:1.3,number}},halfTrain:10,nearest:()=>st,
      doorSide:()=>1,place:(d,x,y)=>({x,y,z:-d,yaw:0})}
    people.update(train,s,0,new T.Vector3(0,2.5,0),true)
    const positions=[]
    for(const mesh of car.children.filter(m=>m.name==='객실 승객'))for(let i=0;i<mesh.count;i++){
      const matrix=new T.Matrix4()
      mesh.getMatrixAt(i,matrix)
      const z=matrix.elements[14]
      positions.push(z-5*Math.round(z/5))
    }
    const expected=Array.from({length:count},(_,i)=>(i-(count-1)/2)*pitch)
    assert.ok(positions.length>0)
    assert.ok(positions.every(z=>expected.some(v=>Math.abs(z-v)<1e-5)))
    people.dispose()
  }
})
