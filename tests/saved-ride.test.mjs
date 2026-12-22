import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {departures,readRuns} from '../src/seoul/service.ts'
import {Simulation} from '../src/simulation.ts'
import {Unfit,findBooking,forget,keep,kept,place,read,restore,settle,when,write} from '../src/seoul/saved.ts'

const net=seoulNetwork(db)
const look={view:'cab',car:0,sitting:false}
globalThis.fetch=async file=>new Response(readFileSync(new URL('../public/'+file.replace('./',''),import.meta.url)))

function begin(key,station,dir,mode,booking){
  const index=net[key].stops.findIndex(s=>s.name===station)
  const choice={key,index,dir,vehicle:'312025',booking}
  const {plan,tracks}=departure(db,key,index,dir,booking,choice.vehicle)
  const sim=new Simulation(new Course(plan.line,plan.dir,tracks),plan,mode)
  sim.environmentStart=1.7e12
  return {sim,choice}
}
function again(text){
  const saved=read(text,net)
  assert.ok(saved,'읽을 수 있음')
  return saved
}
/** What a player does, by the time of the trip. */
const hands={
  drive(s){
    const t=Math.round(s.elapsed*10)
    if(s.phase==='open'&&s.stage>3)s.useDoor()
    if(s.phase==='closed'&&!s.buzzer&&s.stage>1)s.setNotch(4)
    if(s.phase==='driving'){
      if(s.changeover?.canSwitchPower)s.switchPower()
      if(s.changeover?.canSwitchSignal)s.switchSignal()
      s.setNotch(s.remaining<s.speed**2/1.35+6?-6:s.velocity<Math.min(55,s.derailLimit-5)?4:t%70<20?-2:0)
    }
    if(s.phase==='stopped'&&s.stage>1)s.useDoor()
    if(s.phase==='missed')s.setNotch(0)
  },
  reverse(s){
    if(s.phase==='open')s.useDoor()
    if(s.phase==='closed'&&!s.buzzer&&s.reverser===1&&s.position<s.current.d+1)s.setNotch(5)
    if(s.phase==='driving'&&s.reverser===1){
      if(s.speed>9||s.notch<0)s.setNotch(-7)
      if(!s.speed){s.setNotch(0);s.selectReverser(-1)}
    }else if(s.reverser===-1&&s.phase!=='closed')s.setNotch(s.velocity<14?3:0)
  },
  ride(){},
  ato(s){
    if(s.phase==='open'&&s.stage>3)s.useDoor()
    if(s.canDispatch)s.operateATO()
    if(s.phase==='stopped'&&s.stage>1)s.useDoor()
  }
}
/** All that a trip consists of, apart from its line. */
function state(s){
  const {course,plan,events,scheduleLoss,calls,current,target,final,changeover,brakes,...rest}=s
  return structuredClone({...rest,current:current.index,target:target.index,brakes:{...brakes},
    changeover:changeover&&{...changeover}})
}
const trips=[
  ['K1','종로5가','drive',1],['K4','사당','drive',1],['K4','경마공원','drive',-1],['K3','옥수','ride',1],['K2','강남','ride',-1],
  ['K7','자양','ato',1],['K9X','당산','ride',1],['K6','응암','ride',1],['K1','시청','reverse',1]
]
for(const [key,station,hand,dir] of trips)test(key+' '+station+' '+hand+': 이어 달린 것과 저장했다 이은 것이 끝까지 같다',()=>{
  const {sim:whole,choice}=begin(key,station,dir,hand==='ride'?'ride':'drive')
  const phases=new Set(),copies=[]
  for(let frame=0;frame<18000;frame++){
    if(frame%1523===61||!phases.has(whole.phase)&&whole.stage>.3){
      phases.add(whole.phase)
      const text=write(whole,choice,look,'real',1.76e12)
      assert.ok(text.length<20000)
      const saved=again(text)
      const {sim}=begin(key,station,dir,whole.mode)
      restore(sim,saved)
      const events=[]
      sim.events=name=>events.push(name)
      assert.deepEqual(state(sim),state(whole))
      assert.equal(events.length,0,'되살리는 동안 소리를 내지 않는다')
      copies.push(sim)
      if(copies.length>4)copies.shift()
    }
    for(const s of [whole,...copies]){
      hands[hand](s)
      s.step(1/60)
    }
    if(frame%600===599)for(const s of copies)assert.deepEqual(state(s),state(whole))
  }
  assert.ok(phases.has('driving')&&phases.has('closed'))
  for(const s of copies)assert.deepEqual(state(s),state(whole))
})

test('시간표 열차는 같은 열차와 예정 시각으로 이어진다',async()=>{
  const runs=await readRuns('K3',1),index=net.K3.stops.findIndex(s=>s.name==='옥수')
  const booking=departures(runs,'K3',index,1,1)[40]
  const {sim,choice}=begin('K3','옥수',1,'ride',booking)
  sim.step(200)
  const saved=again(write(sim,choice,look,'real',1.76e12))
  const found=await findBooking(saved)
  assert.deepEqual([found.run[0],found.at,found.day],[booking.run[0],booking.at,1])
  const {sim:next}=begin('K3','옥수',1,'ride',found)
  restore(next,saved)
  assert.equal(next.arrivalTime,sim.arrivalTime)
  for(let i=0;i<9000;i++){sim.step(1/60);next.step(1/60)}
  assert.deepEqual(state(next),state(sim))
  assert.ok(next.results.length>1)
  await assert.rejects(findBooking({...saved,train:{...saved.train,number:'없음'}}),Unfit)
})

test('읽을 수 없는 저장분은 조용히 버린다',()=>{
  const {sim,choice}=begin('K1','시청',1,'drive')
  hands.drive(sim);sim.step(30)
  const text=write(sim,choice,look,'real',1.76e12),good=JSON.parse(text)
  assert.ok(read(text,net))
  const change=(edit)=>{const r=structuredClone(good);edit(r);return JSON.stringify(r)}
  const broken=[null,'','{','null','[]','7','{}',text.slice(0,300),
    change(r=>r.version=0),change(r=>r.version=2),change(r=>r.key='K99'),change(r=>r.key='toString'),
    change(r=>r.index=400),change(r=>r.index=-1),change(r=>r.origin='없는역'),change(r=>r.dir=0),change(r=>r.look.view='scene'),
    change(r=>r.look.car=30),change(r=>delete r.sim),change(r=>r.sim.phase='derailed'),change(r=>r.sim.phase='end'),
    change(r=>delete r.sim.position),change(r=>r.sim.speed='빠름'),change(r=>r.sim.speed=null),change(r=>r.sim.notch=2.5),
    change(r=>r.sim.results=[{}]),change(r=>r.sim.changeover.power='DCC'),change(r=>r.sim.brakes=null),
    change(r=>r.sim.brakes.cars[0]=[1]),change(r=>r.train={day:3})]
  for(const text of broken)assert.equal(read(text,net),undefined,String(text).slice(0,80))
  const unfit=[r=>r.sim.current=90,r=>r.sim.target=0,r=>r.from='다른역',r=>r.sim.position=9e7,r=>r.sim.brakes.cars.pop(),
    r=>delete r.sim.changeover,r=>{r.sim.changeover.next=8}]
  for(const edit of unfit){
    const saved=again(change(edit))
    assert.throws(()=>restore(begin('K1','시청',1,'drive').sim,saved),Unfit)
  }
})

test('선로를 새로 재어 역이 옮겨져도 두 역 사이의 같은 곳에 선다',()=>{
  const {sim,choice}=begin('K3','옥수',1,'ride')
  sim.step(60)
  assert.equal(sim.phase,'driving')
  const saved=again(write(sim,choice,look,'real',1.76e12))
  // The same trip on a line that began 500 m earlier and had shorter legs.
  const old=d=>(d-sim.current.d)*.9+sim.current.d+500
  saved.sim.marks=saved.sim.marks.map(old)
  saved.sim.position=old(saved.sim.position)
  const {sim:next}=begin('K3','옥수',1,'ride')
  restore(next,saved)
  assert.ok(Math.abs(next.position-sim.position)<1e-6)
})

test('시각을 새로 고르지 않았으면 게임의 시각이 이어진다',()=>{
  const {sim,choice}=begin('K3','옥수',1,'ride')
  sim.step(60)
  const saved=again(write(sim,choice,look,'real',1.76e12))
  settle(sim,saved,{time:'',light:'real'},sim.plan)
  assert.equal(sim.environmentStart,1.7e12)
  settle(sim,saved,{time:'06:30',light:'real'},sim.plan)
  assert.match(new Date(sim.environmentStart+sim.elapsed*1000+9*3600000).toISOString(),/T06:30/)
})

test('첫 화면의 글과 보관',()=>{
  const {sim,choice}=begin('K2','강남',-1,'ride')
  let saved=again(write(sim,choice,look,'real',Date.parse('2026-12-22T11:41:00Z')))
  assert.equal(saved.bound,'외선순환')
  assert.equal(place(saved),'강남 정차 중')
  assert.equal(when(saved.saved,Date.parse('2026-12-22T14:59:00Z')),'20:41 저장')
  assert.equal(when(saved.saved,Date.parse('2026-12-22T15:01:00Z')),'12월 22일 20:41 저장')
  sim.step(40)
  saved=again(write(sim,choice,look,'real',0))
  assert.equal(place(saved),'강남 → 역삼'.replace('역삼',sim.target.stop.name))
  const box=new Map()
  globalThis.localStorage={getItem:k=>box.get(k)??null,setItem:(k,v)=>box.set(k,v),removeItem:k=>box.delete(k)}
  assert.equal(kept(net),undefined)
  keep(write(sim,choice,look,'real',5))
  assert.equal(kept(net).saved,5)
  keep('{"version":1')
  assert.equal(kept(net),undefined)
  assert.equal(box.size,0,'깨진 것은 지운다')
  keep('x');forget()
  assert.equal(box.size,0)
})
