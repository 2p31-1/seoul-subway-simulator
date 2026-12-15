import test from 'node:test'
import assert from 'node:assert/strict'
import rail from '../public/data/rail.json' with {type:'json'}
import courses from '../public/data/courses.json' with {type:'json'}
import db from '../public/data/seoul.json' with {type:'json'}
import {networkFrom} from '../src/lines.ts'
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {changeoverSections} from '../src/seoul/changeover.ts'
import {Simulation} from '../src/simulation.ts'

function locked(key='K2',dir=1,station){
  const stops=db[key].stops
  const start=station?stops.findIndex(s=>s[1]===station):dir===1?0:stops.length-1
  const {plan,tracks}=departure(db,key,start,dir)
  const s=new Simulation(new Course(plan.line,dir,tracks),plan,'drive')
  s.useDoor();s.step(4)
  assert.equal(s.phase,'closed')
  return s
}
function reverse(s){
  s.setNotch(0)
  assert.ok(s.moveReverser(-1))
  assert.equal(s.reverser,0)
  assert.ok(s.moveReverser(-1))
  assert.equal(s.reverser,-1)
}

test('서울 운전실 방향기는 한 칸씩 전환하며 전진에서만 출발과 ATO를 허용한다',()=>{
  const s=locked()
  assert.equal(s.reverser,1)
  assert.equal(s.headlight,true)
  assert.equal(s.foglight,false)
  assert.ok(!s.moveReverser(1))
  s.setNotch(-3)
  assert.ok(!s.moveReverser(-1))
  s.setNotch(0)
  for(const direction of [0,-1]){
    assert.ok(s.moveReverser(-1))
    assert.equal(s.reverser,direction)
    assert.equal(s.atReverseBoundary,direction===-1)
    assert.ok(!s.canDispatch)
    s.operateATO();s.setNotch(5);s.step(3)
    assert.equal(s.ato,false)
    assert.equal(s.notch,0)
    assert.equal(s.phase,'closed')
    assert.equal(s.position,s.current.d)
  }
  assert.ok(!s.moveReverser(-1))
  assert.ok(s.moveReverser(1)&&s.moveReverser(1))
  assert.ok(s.canDispatch)
  s.operateATO()
  assert.ok(!s.moveReverser(-1))
  s.step(8)
  assert.ok(s.ato&&s.velocity>0&&s.position>s.current.d)
})

for(const dir of [1,-1])test('후진은 해당 운행 구간 안에서 실제 선형을 따라 5km/h로 제한된다 '+dir,()=>{
  const s=locked('K4',dir,'한대앞'),{current,target}=s
  s.setNotch(5);s.step(9);s.setNotch(0)
  assert.ok(!s.moveReverser(-1))
  s.setNotch(-9);s.step(12)
  const {position,distanceTravelled}=s
  reverse(s)
  s.driverAssist=true
  s.setNotch(5);s.step(6)
  assert.equal(s.velocity,5)
  assert.ok(s.position<position-4)
  assert.ok(Math.abs(s.distanceTravelled-distanceTravelled-(position-s.position))<1e-6)
  assert.equal(s.current,current)
  assert.equal(s.target,target)
  s.setNotch(0)
  assert.ok(!s.moveReverser(1))
  s.switchMode();s.useDoor();s.operateATO()
  assert.equal(s.mode,'drive')
  assert.equal(s.doors,0)
  assert.equal(s.ato,false)
  s.setNotch(-9);s.step(4)
  assert.equal(s.speed,0)
  assert.ok(s.position>current.d)
  s.setNotch(5);s.step(120)
  assert.ok(s.atReverseBoundary)
  assert.equal(s.position,current.d)
  assert.equal(s.speed,0)
  assert.equal(s.notch,0)
  assert.equal(s.results.length,0)
  s.setNotch(-5);s.step(.25)
  assert.ok(!s.moveReverser(1))
  s.setNotch(0)
  assert.ok(s.moveReverser(1))
  s.setNotch(5);s.step(3)
  assert.equal(s.position,current.d)
  assert.equal(s.notch,0)
  s.switchMode();s.step(4)
  assert.equal(s.reverser,1)
  assert.equal(s.mode,'ride')
  assert.ok(s.position>current.d)
})

test('통과한 정차점까지 후진하면 출발과 도착 이벤트를 중복하지 않고 보정 처리한다',()=>{
  const s=locked(),events=[],{target}=s
  s.events=name=>events.push(name)
  s.setNotch(4)
  s.position=target.d-2
  s.speed=5
  s.step(12)
  assert.equal(s.phase,'missed')
  assert.ok(!s.moveReverser(-1))
  s.setNotch(5)
  assert.equal(s.notch,-9)
  reverse(s)
  const {position,distanceTravelled}=s
  s.setNotch(5);s.step(1/60);s.recover();s.step(2)
  assert.ok(s.position<position&&s.position>target.d)
  s.setNotch(-8);s.step(4)
  assert.equal(s.phase,'missed')
  s.setNotch(5);s.step(30)
  assert.equal(s.phase,'stopped')
  assert.equal(s.position,target.d)
  assert.equal(s.current,target)
  assert.ok(Math.abs(s.distanceTravelled-distanceTravelled-(position-target.d))<1e-6)
  assert.equal(s.results.length,1)
  assert.ok(s.results[0].corrected&&!s.results[0].automatic)
  assert.equal(s.results[0].score,0)
  assert.deepEqual(events.filter(e=>['depart','miss','arrival'].includes(e)),['depart','miss','arrival'])
  s.useDoor();s.step(3);s.useDoor();s.step(4);s.setNotch(5)
  assert.equal(s.phase,'closed')
  assert.ok(s.atReverseBoundary)
  assert.ok(s.moveReverser(1)&&s.moveReverser(1))
  assert.ok(s.canDispatch)
})

test('절연구간 구원은 전진 전용이며 완료된 전원 전환을 거슬러 진입하지 않는다',()=>{
  const s=locked('K1',1,'서울역')
  const cut=changeoverSections(s.course).find(c=>c.start>s.position)
  s.setNotch(5)
  s.position=cut.end-2
  s.setNotch(-9);s.step(1);s.switchPower();s.step(1)
  assert.match(s.changeover.notice,/W 구원/)
  const {position}=s
  reverse(s)
  s.setNotch(5);s.step(4)
  assert.equal(s.position,position)
  assert.ok(s.moveReverser(1)&&s.moveReverser(1))
  s.setNotch(1)
  assert.ok(!s.moveReverser(-1))
  s.step(5);s.setNotch(-9);s.step(4)
  assert.ok(s.position>cut.end)
  reverse(s)
  s.setNotch(5);s.step(20)
  assert.equal(s.position,cut.end)
  assert.ok(s.atReverseBoundary&&!s.changeover.neutral)
})

test('승객 모드, 탈선, 도쿄 운전은 방향 전환 대상에서 제외한다',()=>{
  const s=locked()
  s.switchMode()
  assert.ok(!s.moveReverser(-1))
  s.switchMode();s.setNotch(1);s.setNotch(0);s.derail('collision',0,1)
  assert.ok(!s.moveReverser(-1))
  const line=networkFrom(rail).G
  const tokyo=new Simulation(new Course(line,1,courses),{line,start:0,dir:1},'drive')
  assert.ok(!tokyo.moveReverser(-1))
})
