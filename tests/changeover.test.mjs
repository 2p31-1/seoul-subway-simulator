import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {changeoverSections,changeoverWarning} from '../src/seoul/changeover.ts'
import {Simulation} from '../src/simulation.ts'
import {Course} from '../src/course.ts'
import {waysidePlan} from '../src/scene/waysidePlan.ts'

function start(key,dir,station,mode='drive'){
  const stops=db[key].stops
  const i=station?stops.findIndex(s=>s[1]===station):dir===1?0:stops.length-1
  const {plan,tracks}=departure(db,key,i,dir)
  return new Simulation(new Course(plan.line,dir,tracks),plan,mode)
}
function depart(s){
  s.useDoor();s.step(4.5);s.setNotch(5)
  assert.equal(s.phase,'driving')
}
function until(s,done){
  for(let i=0;i<2400&&!done();i++)s.step(.1)
  assert.ok(done(),s.current.stop.name+' '+s.phase+' '+s.position)
}

test('The two Line 1 sections follow the physical route in each direction',()=>{
  for(const key of ['K1','K1S','K1D'])for(const dir of [1,-1]){
    const s=start(key,dir)
    const cuts=changeoverSections(s.course)
    assert.deepEqual(cuts.map(c=>c.location),dir>0?['회기–청량리','서울역–남영']:['남영–서울역','청량리–회기'])
    assert.deepEqual(cuts.map(c=>c.power),['DC','AC'])
    assert.ok(cuts.every(c=>Math.abs(c.end-c.start-66)<.001))
  }
  for(const key of ['K1G','K2','K3'])assert.equal(start(key,1).changeover,undefined)
})

test('The cab passes each trackside board at the corresponding changeover event',()=>{
  for(const key of ['K1','K4'])for(const dir of [1,-1]){
    const {course}=start(key,dir)
    const boards=waysidePlan(course).filter(m=>m.kind==='power'||m.kind==='transition')
    const expected=changeoverSections(course).flatMap(s=>s.signal?
      [[s.start-changeoverWarning,s.signal.toLowerCase()]]:
      [[s.start-changeoverWarning,'warning'],[s.start,'coast'],[s.end,'resume']])
    assert.deepEqual(boards.map(m=>[m.d,m.action??m.to]),expected.map(([d,name])=>[d+course.halfTrain,name]))
  }
})

test('Power can be selected at the warning but traction drops only inside the gap',()=>{
  for(const [key,dir,name,initial,target] of [
    ['K1',1,'서울역','DC','AC'],['K1',-1,'남영','AC','DC'],
    ['K1S',1,'회기','AC','DC'],['K1D',-1,'청량리','DC','AC'],
    ['K4',1,'남태령','DC','AC'],['K4',-1,'선바위','AC','DC']
  ]){
    const s=start(key,dir,name),state=s.changeover
    s.switchPower()
    assert.equal(state.power,initial)
    assert.equal(state.notice,'')
    depart(s)
    until(s,()=>state.canSwitchPower)
    assert.ok(state.distance<=changeoverWarning&&state.distance>changeoverWarning-4)
    assert.equal(state.requiredPower,target)
    s.switchPower()
    assert.equal(state.power,target)
    assert.ok(!state.canSwitchPower&&!state.tractionBlocked)
    assert.equal(s.notch,5)
    until(s,()=>state.neutral)
    assert.ok(state.tractionBlocked)
    s.setNotch(5);s.step(.2)
    assert.equal(s.notch,0)
    assert.ok(s.accel<=-s.course.grade(s.position)*9.806+.01)
    until(s,()=>!state.neutral)
    assert.ok(!state.tractionBlocked)
    assert.equal(state.distance,Infinity)
    s.setNotch(3)
    assert.equal(s.notch,3)
  }
})

test('Missing the power change inhibits traction until corrected, without disabling braking',()=>{
  const s=start('K1',1,'서울역'),state=s.changeover
  depart(s)
  until(s,()=>state.tractionBlocked&&!state.neutral)
  assert.equal(state.requiredPower,'AC')
  s.setNotch(3)
  assert.equal(s.notch,0)
  s.setNotch(-3)
  assert.equal(s.notch,-3)
  s.switchPower()
  assert.ok(!state.tractionBlocked)
  assert.equal(s.notch,-3)
  s.setNotch(3)
  assert.equal(s.notch,3)
})

test('Geumjeong signal change is independent of the power gap and required to depart',()=>{
  for(const [dir,origin,initial,target] of [[1,'범계','ATC','ATS'],[-1,'산본','ATS','ATC']]){
    const s=start('K4',dir,origin),state=s.changeover
    assert.equal(state.signal,initial)
    s.driverAssist=true
    depart(s)
    until(s,()=>state.canSwitchSignal)
    assert.ok(!state.neutral&&!state.tractionBlocked)
    until(s,()=>s.phase==='stopped')
    assert.equal(s.current.stop.name,'금정')
    assert.equal(state.power,'AC')
    assert.equal(state.requiredSignal,target)
    assert.ok(state.tractionBlocked)
    s.useDoor();s.step(3);s.useDoor();s.step(4.5);s.setNotch(5)
    assert.equal(s.phase,'closed')
    s.switchSignal()
    assert.equal(state.signal,target)
    assert.ok(!state.tractionBlocked)
    s.setNotch(5)
    assert.equal(s.phase,'driving')
    assert.equal(start('K4',dir,'금정').changeover.signal,target)
  }
})

test('A stranded train can be towed through a neutral section after power selection',()=>{
  const s=start('K1',-1,'청량리'),state=s.changeover
  depart(s)
  const cut=changeoverSections(s.course).find(c=>c.start>s.position)
  s.position=cut.start+2
  s.setNotch(-9);s.step(1)
  assert.equal(s.speed,0)
  assert.ok(state.neutral)
  s.switchPower()
  s.setNotch(1)
  until(s,()=>!state.neutral)
  assert.ok(!state.tractionBlocked&&s.speed<=1.6)
  assert.equal(s.notch,0)
})

test('Passenger mode resolves a pending switch and handles both changeovers on through trips',()=>{
  const s=start('K1',1,'서울역')
  depart(s)
  until(s,()=>s.changeover.tractionBlocked&&!s.changeover.neutral)
  s.switchMode()
  assert.ok(!s.changeover.tractionBlocked&&s.changeover.automatic)
  assert.equal(s.changeover.power,'AC')
  for(const key of ['K1','K4'])for(const dir of [1,-1]){
    const ride=start(key,dir,null,'ride'),state=ride.changeover
    const warnings=new Set()
    while(ride.phase!=='end'&&ride.elapsed<15000){
      ride.step(1)
      if(state.location)warnings.add(state.location)
      assert.ok(!state.canSwitchPower&&!state.canSwitchSignal)
    }
    assert.equal(warnings.size,2)
    assert.equal(ride.phase,'end')
    assert.equal(ride.results.length,ride.calls.length-1)
    assert.ok(ride.results.every(r=>!r.corrected))
  }
})
