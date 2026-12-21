import assert from 'node:assert/strict'
import {test} from 'node:test'
import {Quaternion,Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Wreck,battery,mains} from '../src/scene/derailment.ts'

const open={ground:()=>NaN,roof:()=>-Infinity}
const course=(key,name,dir=1)=>{
  const {plan,tracks}=departure(db,key,db[key].stops.findIndex(s=>s[1]===name),dir)
  return new Course(plan.line,dir,tracks)
}
const line=course('K1','동두천중앙'),station=name=>line.stations.find(s=>s.stop.name===name).d
const wreck=(changes={},around=open,c=line,at=station('동두천중앙')+600)=>
  new Wreck(c,{cause:'overspeed',speed:110,limit:100,position:at,side:1,elapsed:0,duration:3.6,car:0,...changes},around)
const pose=(w,i,t)=>w.pose(i,t,3.12,{position:new Vector3(),rotation:new Quaternion()})
const end=(p,z)=>new Vector3(0,0,z).applyQuaternion(p.rotation).add(p.position)
const cars=line.line.train.count,half=line.lengthOfCar/2
/** Largest angle between two neighbouring cars, and how far a car strays. */
function shape(w,t=99,c=line,at=station('동두천중앙')+600){
  let bend=0,stray=0,off=0
  const heads=Array.from({length:cars},(_,i)=>new Vector3(0,0,-1).applyQuaternion(pose(w,i,t).rotation).setY(0).normalize())
  for(let i=1;i<cars;i++)if(i!==w.broken&&i-1!==w.broken)bend=Math.max(bend,heads[i].angleTo(heads[i-1]))
  for(let i=0;i<cars;i++){
    const p=pose(w,i,t).position
    let d=at,q
    for(let k=0;k<8;k++){q=c.frame(d);d+=(p.x-q.x)*q.dx+(p.z-q.z)*q.dz}
    const lateral=Math.abs((p.z-q.z)*q.dx-(p.x-q.x)*q.dz)
    stray=Math.max(stray,lateral);off+=lateral>.6
  }
  return {bend,stray,off}
}

test('the same derailment is the same to the last bit, at any moment and in any order',()=>{
  const a=wreck(),b=wreck()
  for(const t of [3,.4,99,1.7])for(let i=0;i<=cars;i++)assert.deepEqual(pose(a,i,t),pose(b,i,t))
  assert.deepEqual(a.impacts,b.impacts)
  assert.deepEqual(a.damage,b.damage)
})
test('the cars start where they ran, and couplers stay together until the end',()=>{
  for(const cause of ['overspeed','collision','buffer'])for(const speed of [38,72,112])for(const side of [-1,1]){
    const w=wreck({cause,speed,side})
    for(let i=0;i<cars;i++){
      const p=line.coach(station('동두천중앙')+600+line.halfTrain-line.lengthOfCar*(i+.5)),q=pose(w,i,0)
      assert.ok(q.position.distanceTo(new Vector3(p.x,p.y,p.z))<1e-6)
    }
    for(let t=.6;t<w.duration;t+=.4)for(let i=1;i<cars;i++){
      if(i===w.broken||i-1===w.broken)continue
      const gap=end(pose(w,i-1,t),half).sub(end(pose(w,i,t),-half))
      // Ends give way by up to 1.2 m, and a car on its side lies higher.
      assert.ok(Math.hypot(gap.x,gap.z)<1.7,[cause,speed,t,i,gap.x,gap.z].join(' '))
    }
  }
})
test('a slow train barely leaves the rails, a fast one folds into a zigzag',()=>{
  const slow=wreck({speed:36}),fast=wreck({speed:114})
  const a=shape(slow),b=shape(fast)
  assert.ok(a.off<=3&&a.stray<4,JSON.stringify(a))
  assert.ok(b.off>=5&&b.stray>4&&b.bend>.55,JSON.stringify(b))
  assert.equal(slow.broken,-1)
  assert.ok(fast.broken>0)
  assert.ok(fast.duration>slow.duration)
  assert.ok(Math.max(...fast.damage.map(d=>d.force))>Math.max(...slow.damage.map(d=>d.force)))
})
test('walls, parapets and other trains hold the cars back',()=>{
  const c=course('K1','종로3가'),at=c.stations.find(s=>s.stop.name==='종로3가').d+300
  const tunnel=wreck({speed:90},open,c,at)
  assert.ok(tunnel.closed)
  assert.ok(shape(tunnel,99,c,at).stray<.5)
  const beside=wreck({speed:112},{...open,beside:(_,side)=>side>0?.8:Infinity})
  for(let i=0;i<=cars;i++)for(const t of [1,3,99]){
    if(i===cars&&beside.broken<0)continue
    const p=pose(beside,i,t).position
    let d=station('동두천중앙')+600,q
    for(let k=0;k<8;k++){q=line.frame(d);d+=(p.x-q.x)*q.dx+(p.z-q.z)*q.dz}
    assert.ok((p.z-q.z)*q.dx-(p.x-q.x)*q.dz<.95)
  }
})
test('blows come in order and end before the train rests',()=>{
  for(const cause of ['overspeed','collision','buffer']){
    const w=wreck({cause,speed:90})
    assert.ok(w.impacts.length>3)
    w.impacts.forEach((k,i)=>assert.ok(k.force>0&&k.force<=1&&k.at<w.duration&&(!i||k.at>=w.impacts[i-1].at)))
    assert.ok(w.duration>=3.6&&w.duration<=11.4)
  }
})
test('the lights flicker, go out, and leave the battery lamps',()=>{
  assert.equal(mains(0),1)
  const seen=new Set(Array.from({length:60},(_,i)=>mains(i/40)))
  assert.ok(seen.size>8)
  assert.equal(mains(1.6),0)
  assert.equal(battery(1.5),0)
  assert.equal(battery(3),1)
})
