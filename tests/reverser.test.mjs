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
  s.useDoor();s.step(4.5)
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
  // Only a power notch locks the reverser. A held brake does not.
  s.setNotch(-3)
  assert.ok(s.moveReverser(-1)&&s.moveReverser(1))
  s.setNotch(-9)
  assert.ok(s.selectReverser(0)&&s.selectReverser(1))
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

for(const dir of [1,-1])test('후진은 해당 운행 구간 안에서 실제 선형을 따라 25km/h로 제한된다 '+dir,()=>{
  const s=locked('K4',dir,'한대앞'),{current,target}=s
  s.setNotch(5);s.step(20);s.setNotch(0)
  assert.ok(!s.moveReverser(-1))
  s.setNotch(-9);s.step(20)
  const {position,distanceTravelled}=s
  assert.ok(position-current.d>120)
  reverse(s)
  s.driverAssist=true
  s.setNotch(5)
  let top=0
  for(let i=0;i<40;i++){s.step(.25);top=Math.max(top,s.velocity)}
  assert.equal(top,25)
  assert.equal(s.velocity,25)
  assert.ok(s.position<position-25)
  assert.ok(Math.abs(s.distanceTravelled-distanceTravelled-(position-s.position))<1e-6)
  assert.equal(s.current,current)
  assert.equal(s.target,target)
  s.setNotch(0)
  assert.ok(!s.moveReverser(1))
  s.switchMode();s.useDoor();s.operateATO()
  assert.equal(s.mode,'drive')
  assert.equal(s.doors,0)
  assert.equal(s.ato,false)
  s.setNotch(-9);s.step(8)
  assert.equal(s.speed,0)
  assert.ok(s.position>current.d)
  s.setNotch(5);s.step(120)
  assert.ok(s.atReverseBoundary)
  assert.equal(s.position,current.d)
  assert.equal(s.speed,0)
  assert.equal(s.notch,5)
  assert.equal(s.results.length,0)
  s.setNotch(-5);s.step(.25)
  assert.ok(s.moveReverser(1)&&s.moveReverser(-1))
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

test('초과 후 직접 후진해 제동한 위치를 기록하고 역전기와 제동을 유지한다',()=>{
  const s=locked(),events=[],{target}=s
  s.events=name=>events.push(name)
  s.setNotch(4)
  s.position=target.d-2
  s.speed=5
  s.step(12)
  assert.equal(s.phase,'missed')
  assert.ok(!s.moveReverser(-1))
  s.setNotch(5)
  assert.equal(s.notch,4)
  s.recover();s.useDoor()
  assert.equal(s.phase,'missed')
  reverse(s)
  const {position,distanceTravelled}=s
  s.setNotch(5);s.step(1/60);s.recover();s.step(2)
  assert.ok(s.position<position&&s.position>target.d)
  s.setNotch(-8);s.step(4)
  assert.equal(s.phase,'missed')
  s.setNotch(1)
  for(let i=0;i<300&&s.position>target.d+1.8;i++)s.step(.1)
  assert.equal(s.phase,'driving')
  s.setNotch(-8);s.step(5)
  assert.equal(s.phase,'stopped')
  assert.ok(s.position<target.d&&s.position>target.d-1.25)
  assert.equal(s.notch,-8)
  assert.equal(s.reverser,-1)
  assert.equal(s.current,target)
  assert.ok(Math.abs(s.distanceTravelled-distanceTravelled-(position-s.position))<1e-6)
  assert.equal(s.results.length,1)
  assert.ok(!s.results[0].corrected&&!s.results[0].automatic)
  assert.equal(s.results[0].error,s.position-target.d)
  assert.deepEqual(events.filter(e=>['depart','miss','arrival'].includes(e)),['depart','miss','arrival'])
  s.useDoor();s.step(3);s.useDoor();s.step(4.5);s.setNotch(5)
  assert.equal(s.phase,'closed')
  assert.ok(s.atReverseBoundary)
  assert.equal(s.notch,-8)
  s.setNotch(0)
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

test('출발 부저가 끝나기 전에는 역행과 ATO를 예약할 수 없고 재개방하면 취소된다',()=>{
  const s=locked(),events=[]
  s.events=name=>events.push(name)
  s.useDoor();s.step(3)
  s.useDoor();s.step(3.7)
  assert.deepEqual(events,['unlock','opened','close','lock','buzzer'])
  assert.ok(s.buzzer>.6&&!s.canDispatch&&!s.tractionReady)
  s.setNotch(4);s.operateATO()
  assert.ok(!s.ato&&!s.notch)
  s.useDoor()
  assert.equal(s.buzzer,0)
  s.step(3);s.useDoor();s.step(4.3)
  s.setNotch(1);s.operateATO();s.step(2)
  assert.ok(!s.ato&&!s.notch&&s.canDispatch)
  assert.equal(s.phase,'closed')
  assert.ok(s.selectReverser(-1)&&s.selectReverser(0))
  s.setNotch(2)
  assert.equal(s.notch,0)
  assert.ok(s.selectReverser(1))
  s.setNotch(2);s.step(1)
  assert.ok(s.speed>0)
})

for(const auto of [true,false])for(const brake of [-3,-9])test('정차와 문 개폐 후 실제 위치 및 제동 유지 '+[auto,brake],()=>{
  const s=locked(),target=s.target
  if(auto)s.toggleAutoDoors()
  s.setNotch(1)
  s.position=target.d-.72
  s.speed=.24
  s.setNotch(brake)
  s.step(1)
  const d=s.position
  assert.ok(d>target.d-.72&&d<target.d-.4)
  assert.equal(s.current,target)
  assert.equal(s.lastError,d-target.d)
  if(!auto)s.useDoor()
  s.step(3)
  assert.equal(s.phase,'open')
  assert.equal(s.notch,brake)
  if(!auto)s.useDoor()
  s.step(24)
  assert.equal(s.phase,'closed')
  assert.equal(s.position,d)
  assert.equal(s.speed,0)
  assert.equal(s.notch,brake)
  assert.equal(s.reverser,1)
  assert.ok(s.selectReverser(0)&&s.selectReverser(1))
  s.useDoor();s.step(20)
  assert.ok(!s.autoDoors&&s.phase==='open')
  assert.equal(s.notch,brake)
})

test('정차 범위 밖에서는 문 조작으로 이동할 수 없고 후진 중 정차점도 그대로 지난다',()=>{
  const s=locked(),marker=s.target.d
  s.setNotch(1);s.setNotch(-5)
  s.position=marker-2
  s.step(1);s.recover();s.useDoor()
  assert.equal(s.position,marker-2)
  assert.equal(s.phase,'driving')
  s.position=marker+4;s.step(1)
  assert.equal(s.phase,'missed')
  assert.equal(s.notch,-5)
  reverse(s)
  s.setNotch(4);s.step(8)
  assert.ok(s.speed>0&&s.position<marker-2)
  s.setNotch(-4);s.step(12)
  assert.equal(s.speed,0)
  assert.equal(s.phase,'driving')
  assert.equal(s.results.length,0)
  s.setNotch(0);assert.ok(s.selectReverser(1))
  s.setNotch(2);s.step(1)
  assert.ok(s.speed>0)
})

test('제동 보조가 정차시킨 뒤에는 역행 노치를 낮춰도 재출발하지 않는다',()=>{
  const s=locked()
  s.driverAssist=true
  s.toggleAutoDoors()
  s.setNotch(5);s.step(240)
  assert.equal(s.phase,'closed')
  assert.equal(s.notch,5)
  const d=s.position
  assert.equal(d-s.current.d,s.lastError)
  assert.ok(Math.abs(s.lastError)<.25)
  s.setNotch(4);s.step(1)
  assert.equal(s.notch,4)
  assert.equal(s.position,d)
  s.setNotch(0);s.setNotch(2);s.step(1)
  assert.ok(s.position>d)
})
