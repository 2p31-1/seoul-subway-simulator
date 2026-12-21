import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Simulation} from '../src/simulation.ts'
import {bufferStop} from '../src/scene/buffer-stop.ts'

function start(key,name,dir=1){
  const {plan,tracks}=departure(db,key,db[key].stops.findIndex(s=>s[1]===name),dir)
  const sim=new Simulation(new Course(plan.line,dir,tracks),plan,'drive')
  sim.useDoor()
  sim.step(4.5)
  assert.equal(sim.phase,'closed')
  sim.setNotch(5)
  return sim
}

for(const [key,name,dir] of [['K1','청산',1],['K7','장암',1],['Kk','강남대',-1]]){
  test(key+' sustained excessive speed ends a manual run without marking an arrival',()=>{
    const sim=start(key,name,dir),events=[]
    sim.events=e=>events.push(e)
    for(let i=0;i<1200&&!sim.derailment;i++)sim.step(.1)
    const incident=sim.derailment
    assert.equal(incident?.cause,'overspeed')
    assert.ok(incident.speed>incident.limit)
    assert.equal(sim.phase,'derailed')
    sim.step(1)
    assert.ok(sim.position>incident.position&&sim.velocity<incident.speed)
    sim.recover();sim.useDoor();sim.switchMode();sim.operateATO();sim.setNotch(5)
    assert.equal(sim.mode,'drive')
    assert.equal(sim.notch,-9)
    assert.equal(sim.doors,0)
    sim.step(5)
    assert.equal(sim.phase,'end')
    assert.equal(sim.speed,0)
    assert.equal(sim.results.length,0)
    assert.equal(events.filter(e=>e==='derail').length,1)
    assert.ok(!events.includes('arrival'))
    const stopped=sim.elapsed
    sim.step(1)
    assert.equal(sim.elapsed,stopped)
  })
  test(key+' braking as the warning builds can avert derailment',()=>{
    const sim=start(key,name,dir)
    for(let i=0;i<1200&&sim.derailRisk<.1;i++)sim.step(.1)
    assert.ok(sim.derailRisk>=.1&&sim.derailRisk<.3)
    sim.setNotch(-9)
    sim.step(40)
    assert.equal(sim.velocity,0)
    assert.equal(sim.derailRisk,0)
    assert.equal(sim.derailment,undefined)
  })
}
test('contact with the physical terminal stops a train at the actual buffer, even on a long frame',()=>{
  const s=start('KjD','탑석')
  s.step(90)
  assert.equal(s.derailment?.cause,'buffer')
  assert.equal(s.position,bufferStop(s.course))
  assert.ok(s.position>s.final.d)
  const {position,distanceTravelled}=s
  s.derail('collision',0,-1)
  s.step(5)
  assert.equal(s.derailment.cause,'buffer')
  assert.equal(s.distanceTravelled,distanceTravelled)
  assert.equal(s.position,position)
  assert.equal(s.phase,'end')
})
test('a single train impact records the first contact and never advances through the other train',()=>{
  const s=start('K7','장암')
  s.step(15)
  const {position,velocity}=s
  s.derail('collision',1,1)
  s.derail('collision',2,-1)
  const hit=s.derailment
  assert.equal(hit.car,1)
  assert.equal(hit.speed,velocity)
  s.step(1.25)
  assert.equal(s.position,position)
  assert.equal(s.velocity,0)
  s.step(3)
  assert.equal(s.phase,'end')
})
test('passenger mode and ATO never report an incident from generated traffic',()=>{
  for(const auto of [true,false]){
    const s=start('K7','장암')
    if(auto)s.ato=true
    else s.switchMode()
    s.derail('collision',0,-1)
    s.step(85)
    assert.equal(s.derailment,undefined)
    assert.equal(s.derailRisk,0)
  }
})
test('a speed incident cannot slide through the end wall',()=>{
  const s=start('Kd','신포')
  s.position=s.buffer-3
  s.speed=18
  s.derail('overspeed',0,1)
  s.step(1)
  assert.equal(s.position,s.buffer)
  assert.equal(s.speed,0)
  s.step(4)
  assert.equal(s.position,s.buffer)
})
for(const [key,from,dir,system] of [['K1','동인천',1,'ATS'],['Kd','신포',1,'ATS'],['K7','도봉산',-1,'ATC']]){
  test(key+' '+system+' protects the inbound terminal with assistance off',()=>{
    const sim=start(key,from,dir)
    sim.driverAssist=false
    assert.equal(sim.terminalSignal,undefined)
    let braking=false
    for(let i=0;i<2000&&sim.phase==='driving';i++){
      sim.step(.1)
      if(sim.terminalSignal?.braking){
        braking=true
        assert.ok(sim.autoBraking)
        assert.equal(sim.notch,5)
        assert.equal(sim.terminalSignal.system,system)
        sim.setNotch(5)
      }
    }
    assert.ok(braking)
    assert.equal(sim.phase,'stopped')
    assert.equal(sim.terminalSignal.limit,0)
    assert.equal(sim.terminalSignal.braking,false)
    assert.equal(sim.current,sim.final)
    assert.equal(sim.derailment,undefined)
    assert.ok(Math.abs(sim.results[0].error)<1.25)
    assert.equal(sim.velocity,0)
  })
  test(key+' departure has no incoming terminal restriction',()=>{
    const sim=start(key,key==='K7'?'장암':'인천',-dir)
    sim.step(2)
    assert.ok(sim.velocity>0)
    assert.equal(sim.terminalSignal,undefined)
  })
}

test('a trip can be taken up again some seconds before the derailment',()=>{
  const s=start('K7','장암')
  for(let i=0;i<120&&s.velocity<40;i++)s.step(.1)
  const kept=s.snapshot(),{position,speed,elapsed}=s,air=s.brakes.air
  for(let i=0;i<1200&&!s.derailment;i++)s.step(.1)
  assert.ok(s.derailment.began>elapsed)
  s.step(20)
  assert.equal(s.phase,'end')
  s.restore(kept)
  assert.deepEqual([s.position,s.speed,s.elapsed,s.phase,s.derailment,s.brakes.air],[position,speed,elapsed,'driving',undefined,air])
  s.step(1)
  // The copy stays as it was, for another try.
  assert.equal(kept.position,position)
  assert.equal(kept.brakes.air,air)
  s.setNotch(-9);s.step(40)
  assert.equal(s.velocity,0)
  assert.equal(s.derailment,undefined)
})
