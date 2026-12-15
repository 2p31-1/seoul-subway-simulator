import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Simulation} from '../src/simulation.ts'
import {Course} from '../src/course.ts'

function locked(key='K2',dir=1){
  const start=dir===1?0:db[key==='K9X'?'K9':key].stops.length-1
  const {plan,tracks}=departure(db,key,start,dir)
  const s=new Simulation(new Course(plan.line,dir,tracks),plan,'drive')
  s.useDoor()
  s.step(4.5)
  assert.ok(s.canDispatch)
  return s
}

test('Changing from ATO standby to passenger mode still respects departure across midnight',()=>{
  const s=locked('K5')
  s.plan.service={start:86390,times:{[s.current.i]:[s.current.i,86390,86410]}}
  s.operateATO()
  s.step(8)
  assert.ok(s.ato)
  s.switchMode()
  assert.ok(!s.ato)
  s.step(7)
  assert.equal(s.phase,'closed')
  assert.equal(s.position,s.current.d)
  s.step(2)
  assert.equal(s.phase,'driving')
  assert.ok(s.speed>0)
})

test('Reopening the doors cancels the dispatch request, including after relocking',()=>{
  const s=locked()
  s.operateATO()
  s.useDoor()
  assert.ok(!s.ato)
  s.step(3)
  s.useDoor()
  s.step(10)
  assert.ok(s.canDispatch&&!s.ato)
  assert.equal(s.position,s.current.d)
})

test('Taking control during ATO braking clears the automatic brake indication immediately',()=>{
  for(const notch of [null,0,-1,-9]){
    const s=locked()
    s.operateATO()
    while(!s.autoBraking&&s.elapsed<180)s.step(.1)
    assert.ok(s.ato&&s.autoBraking)
    const speed=s.speed
    if(notch===null)s.operateATO()
    else s.setNotch(notch)
    assert.ok(!s.ato&&!s.autoBraking)
    assert.equal(s.notch,notch??0)
    assert.equal(s.speed,speed)
    s.operateATO()
    assert.ok(!s.ato)
  }
})

test('ATO finishes braking at the next call in both directions before handing back',()=>{
  for(const key of ['K2','K2S','K2D','K5M','K9X','KjD','Kp'])for(const dir of [1,-1]){
    const s=locked(key,dir),target=s.target,origin=s.position
    s.operateATO()
    let speed
    while(!s.results.length&&s.elapsed<360){
      speed=s.speed
      s.step(1/60)
    }
    const leg=key+' '+dir
    assert.equal(s.phase,'stopped',leg)
    assert.equal(s.current,target,leg)
    assert.ok(speed<.06,leg)
    assert.ok(Math.abs(s.lastError)<.005,leg)
    assert.ok(Math.abs(s.distanceTravelled-(target.d-origin))<.005,leg)
    assert.ok(s.results[0].automatic&&!s.results[0].corrected,leg)
    s.step(15)
    assert.equal(s.phase,'stopped',leg)
    assert.ok(!s.ato&&!s.autoBraking&&!s.notch&&!s.doors,leg)
  }
})
