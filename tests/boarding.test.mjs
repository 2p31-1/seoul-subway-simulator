import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {Boarding,exitWalk,platformLane,terminalQueue} from '../src/scene/boarding.ts'
import {Passengers} from '../src/scene/passengers.ts'
import {PlatformBatch,platformExits,underpassSteps} from '../src/scene/platform-access.ts'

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
  assert.ok(flow.doors.every(d=>!d.out))
  flow.update(s,s.current,8,.71,1.3)
  assert.ok(flow.doors.some(d=>d.out>0&&d.out<1))
  flow.update(s,s.current,8,.71,4)
  assert.ok(flow.doors.every(d=>(!d.aboard||d.out===1)&&!d.entering&&!d.waiting))
  assert.equal(flow.walkers.length,flow.doors.filter(d=>d.aboard).length)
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

test('A departing train leaves alighters walking down the original platform stairs',()=>{
  const {s,st}=setup()
  st.side=1
  const scene=new T.Scene(),car=new T.Group(),people=new Passengers(scene)
  scene.add(car)
  const train={cars:[car],doors:[-7.5,-2.5,2.5,7.5],width:3.1,floor:1.1,length:20}
  let nearest=st
  s.course={line:{train:{code:'K2',doorWidth:1.3,floor:train.floor}},halfTrain:10,
    nearest:()=>nearest,doorSide:()=>1,layoutSign:()=>1,
    frame:d=>({x:0,y:0,z:-d,dx:0,dz:-1,yaw:0}),place:(d,x,y)=>({x,y,z:-d,yaw:0})}
  const batch=new PlatformBatch(s.course,{material:()=>new T.MeshBasicMaterial()})
  underpassSteps(batch,7,5,train.floor-.026)
  batch.registerExits(st,12,[])
  const exits=platformExits(s.course,st)
  assert.ok(exits.some(e=>e.endY<0))
  const landing=[]
  for(let t=0;t<25;t+=.05){
    const p=exitWalk(exits,-1,3.4,1,t)
    if(p?.d>6.12&&p.d<7.16)landing.push(p.y)
  }
  assert.ok(landing.length>12)
  assert.ok(Math.max(...landing)-Math.min(...landing)<.01)
  function draw(time){
    s.elapsed=s.stage=time
    people.update(train,s,0,new T.Vector3(0,2.5,0),true)
    const below=[]
    for(const mesh of scene.children.filter(m=>m.isInstancedMesh&&m.visible)){
      for(let i=0;i<mesh.count;i++){
        const matrix=new T.Matrix4()
        mesh.getMatrixAt(i,matrix)
        if(matrix.elements[13]<.8)below.push(matrix.elements)
      }
    }
    return below
  }
  draw(0);draw(5)
  s.phase='driving';s.speed=8;s.position=110;s.doors=0
  car.position.z=-110
  nearest={...st,i:4,index:4,d:200}
  const descent=[]
  for(let t=6;t<36;t++)descent.push(...draw(t))
  assert.ok(descent.length>3)
  assert.ok(descent.every(p=>Math.abs(p[12]-5)<1&&p[14]<0&&p[14]>-14))
  assert.equal(draw(60).length,0)
  people.dispose()
})

test('Walkers choose the nearest entrance and turn before the railing on both platform sides',()=>{
  for(const side of [-1,1]){
    const e={d:12,x:5*side,y:1,endD:6,endX:5*side,endY:4,width:2,steps:20}
    const exits=[{...e,d:-40,endD:-46},e]
    const x=platformLane(exits,1.7,1)*side
    const start=exitWalk(exits,5,x,1,0)
    assert.equal(start.d,5)
    assert.equal(start.x,x)
    let climbed=false
    for(let t=.05;t<30;t+=.05){
      const p=exitWalk(exits,5,x,1,t)
      if(!p)break
      if(p.y>1){
        climbed=true
        assert.ok(p.d<=12&&p.d>=6&&Math.abs(p.x-e.x)<.01)
      }else if(p.d<11.9)assert.ok(Math.abs(p.x)<4)
    }
    assert.ok(climbed)
    assert.equal(exitWalk(exits,5,x,1,40),undefined)
  }
})

test('Priority benches have distinct older riders and pink places stay empty after cab reversal',()=>{
  const {s,st}=setup()
  const scene=new T.Scene(),people=new Passengers(scene)
  const cars=[new T.Group(),new T.Group(),new T.Group()]
  scene.add(...cars)
  const train={cars,doors:[-7.08,-2.36,2.36,7.08],width:3.1,floor:1.1,length:20}
  s.course={line:{train:{code:'K2',doorWidth:1.3,number:'2011'}},halfTrain:30,nearest:()=>st,
    doorSide:()=>1,place:(d,x,y)=>({x,y,z:-d,yaw:0})}
  const names=new Set()
  for(const car of [0,1,2]){
    people.update(train,s,car,new T.Vector3(0,2.5,0),true)
    const orientation=car===2?-1:1
    for(const mesh of cars[car].children.filter(m=>m.visible&&m.name!=='입석 승객')){
      for(let i=0;i<mesh.count;i++){
        const matrix=new T.Matrix4()
        mesh.getMatrixAt(i,matrix)
        const x=matrix.elements[12]*orientation,z=matrix.elements[14]*orientation
        if(Math.abs(z)>7.5){
          names.add(mesh.name)
          if(car!==1)assert.ok(z>0)
        }else{
          assert.equal(mesh.name,'객실 승객')
          if(x>0)assert.ok(Math.abs(Math.abs(z)-1.35)>.01)
        }
      }
    }
  }
  assert.deepEqual(names,new Set(['교통약자석 노년 남성','교통약자석 노년 여성']))
  people.dispose()
})

test('The nearest door takes riders in order from the ends of each bank, spaced through the aisle',()=>{
  const doors=[-7.08,-2.36,2.36,7.08]
  const seats=[-8.5,-6.4,-6,-5.4,-4.1,-3.2,-1.5,1,2.9,8.8]
    .map((z,id)=>({z,side:id%2?1:-1,id,height:1}))
  const queue=terminalQueue(seats,doors)
  assert.equal(queue.length,seats.length)
  const previous=new Map()
  for(const {door,rider,start,atDoor} of queue){
    const distance=Math.min(...doors.map(z=>Math.abs(z-rider.z)))
    assert.equal(Math.abs(rider.z-doors[door]),distance)
    assert.ok(start>=0)
    if(previous.has(door))assert.ok(atDoor-previous.get(door)>.9)
    previous.set(door,atDoor)
  }
})

test('Changing the next stop spreads a change in seated load across successive frames',()=>{
  const {s,st}=setup()
  const scene=new T.Scene(),car=new T.Group(),people=new Passengers(scene)
  scene.add(car)
  const train={cars:[car],doors:[-7.08,-2.36,2.36,7.08],width:3.1,floor:1.1,length:20}
  s.course={line:{train:{code:'K2',doorWidth:1.3,number:'2011'}},halfTrain:10,
    nearest:()=>st,doorSide:()=>1,place:(d,x,y)=>({x,y,z:-d,yaw:0})}
  s.elapsed=0;s.serviceTime=12*3600
  st.stop={name:'장암'}
  s.target={stop:{name:'강남',transfers:['K1','K4']}}
  const draw=time=>{
    s.elapsed=time
    people.update(train,s,0,new T.Vector3(0,2.7,14),true)
    return car.children.filter(m=>m.visible&&m.name==='객실 승객').reduce((n,m)=>n+m.count,0)
  }
  const before=draw(0)
  s.phase='driving';s.doors=0
  assert.equal(draw(0),before)
  const middle=draw(2)
  assert.ok(before<middle&&middle<draw(10))
  people.dispose()
})

for(const offset of [0,-.8,.8])test(`Terminal riders leave their seats and clear the train through the open doors at ${offset} m`,()=>{
  const {s,st}=setup()
  const scene=new T.Scene(),car=new T.Group(),people=new Passengers(scene)
  scene.add(car)
  const train={cars:[car],doors:[-7.08,-2.36,2.36,7.08],width:3.1,floor:1.1,length:20}
  s.course={line:{train:{code:'K2',doorWidth:1.3,number:'2011',floor:train.floor}},halfTrain:10,
    nearest:()=>st,doorSide:()=>-1,layoutSign:()=>1,
    frame:d=>({x:0,y:0,z:-d,dx:0,dz:-1,yaw:0}),place:(d,x,y)=>({x,y,z:-d,yaw:0})}
  st.side=-1
  const batch=new PlatformBatch(s.course,{material:()=>new T.MeshBasicMaterial()})
  underpassSteps(batch,7,-5,train.floor-.026)
  batch.registerExits(st,12,[])
  s.position=st.d+offset;car.position.z=-s.position
  s.final=st;s.elapsed=120;s.phase='stopped';s.doors=0
  const draw=seconds=>{
    people.update(train,s,0,new T.Vector3(0,2.7,14),true,seconds)
    return car.children.filter(m=>m.visible&&m.name!=='입석 승객').reduce((n,m)=>n+m.count,0)
  }
  const initial=draw(0)
  assert.ok(initial>20)
  s.phase='opening';s.doors=.7
  assert.equal(draw(0),initial)
  s.phase='end';s.doors=1
  assert.equal(draw(0),initial)
  let rising=false,aisle=false,crossed=false
  for(let t=.25;t<26;t+=.25){
    const n=draw(t)
    if(t===2)assert.ok(n>0&&n<initial)
    for(const m of scene.children.filter(m=>m.isInstancedMesh&&m.visible)){
      const weights=m.morphTexture.image.data
      for(let i=0;i<m.count;i++){
        const matrix=new T.Matrix4()
        m.getMatrixAt(i,matrix)
        const x=matrix.elements[12],z=matrix.elements[14]+offset
        if(weights[i*5+4]>0&&weights[i*5+4]<1)rising=true
        if(Math.abs(x)<.23&&train.doors.every(d=>Math.abs(d-z)>.9))aisle=true
        if(x< -1.35&&x> -1.6){
          assert.ok(train.doors.some(d=>Math.abs(d-z)<.1))
          crossed=true
        }
      }
    }
  }
  assert.ok(rising&&aisle&&crossed)
  assert.equal(draw(45),0)
  assert.ok(!car.children.some(m=>m.visible))
  assert.ok(!scene.children.some(m=>m.isInstancedMesh&&m.visible))
  people.dispose()
})
