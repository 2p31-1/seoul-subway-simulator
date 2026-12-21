// seoul/{dispatch,drive-guide,brake-blend,calendar,branches,terminal}.ts: 실제로 운행하며 매 틱의 상태와 각 모듈의 출력을 기록한다.
// input.state와 input.trajectory는 웹 Simulation의 궤적이다. 조작은 input.controls에 [틱, 함수 이름, 인자…]로 있다.
import fs from 'node:fs'
import {departure} from '../../../../src/seoul/network.ts'
import {departures,readRuns} from '../../../../src/seoul/service.ts'
import {serviceClock} from '../../../../src/seoul/calendar.ts'
import {branchOptions} from '../../../../src/seoul/branches.ts'
import {terminalSystem} from '../../../../src/seoul/terminal.ts'
import {Dispatch} from '../../../../src/seoul/dispatch.ts'
import {DriveGuide} from '../../../../src/seoul/drive-guide.ts'
import {loadDynamics} from '../../../../src/seoul/dynamics.ts'
import {Simulation} from '../../../../src/simulation.ts'
import {Course} from '../../../../src/course.ts'
import {data,network} from '../../fixture.mjs'

const db=await data(),net=await network()
if(await loadDynamics(fs.readFileSync(new URL('../../../../public/wasm/rail_core.wasm',import.meta.url)))!=='wasm')throw Error('rail_core.wasm')
const track=({service,...rest})=>rest
export const journey=({service,train,start,dir})=>({start,dir,train:train?{number:train.number}:null,service:service?{
  start:service.start,day:service.day,runs:!!service.runs,times:Object.entries(service.times),passTimes:service.passTimes?Object.entries(service.passTimes):null
}:null})
// [노선, 방향, 역 비율, 예약한 요일 또는 시작 시각(무료 운행), 운전 방식]
const trips=[
  ['K2',1,.3,0,'ride'],['K2',-1,.7,1,'ato'],['K2',1,0,Date.UTC(2026,9,4,17,20,0),'ato'],
  ['K3',1,.1,0,'ride'],['K3',-1,.5,Date.UTC(2026,11,18,23,30,0),'manual'],
  ['K4',1,.3,0,'manual'],['K4',-1,.8,1,'ride'],
  ['K5',1,.2,0,'ride'],['K5M',-1,0,0,'ato'],
  ['K6',1,0,0,'ride'],['K6',-1,.6,1,'ato'],['K6',-1,.8,0,'manual'],
  ['K7',-1,.9,0,'manual'],['K8',1,0,0,'ato'],
  ['K9X',1,0,0,'ride'],['K9X',-1,0,Date.UTC(2026,4,1,3,0,0),'manual'],['K9',-1,.2,0,'reckless'],
  ['K1',1,.85,0,'manual'],['Kd',1,.9,Date.UTC(2026,11,19,0,0,0),'manual'],['K3',1,.3,0,'reckless']
]
async function trip([key,dir,at,when,way]){
  const base=db[key==='K9X'?'K9':key],n=base.stops.length-Number(key==='K9X')
  let index=Math.floor((dir===1?at:1-at)*(n-1)),booking
  if(when<2){
    const runs=await readRuns(key,when)
    // 그 역에서 두 정거장 넘게 가는 열차가 없으면 옆 역에서 찾는다.
    for(const i of Array.from({length:n},(_,j)=>j).sort((a,b)=>Math.abs(a-index)-Math.abs(b-index))){
      const list=departures(runs,key,i,dir,when).filter(b=>b.at<b.run[4].length-2)
      booking=list[Math.floor(list.length*.4)]
      if(booking){index=i;break}
    }
  }
  const {plan,tracks}=departure(db,key,index,dir,booking)
  const sim=new Simulation(new Course(plan.line,dir,tracks),plan,way==='ride'?'ride':'drive')
  sim.environmentStart=when<2?Date.UTC(2026,11,18):when
  return {key,dir,index,day:when<2?when:null,way,plan,sim}
}
// 사람이 하는 조작을 흉내 낸다. 결과를 [이름, 인자]로 돌려주어 Simulation의 대조에도 쓸 수 있게 한다.
export function control(sim,way,k){
  if(way==='ride')return
  if(sim.phase==='stopped'||sim.phase==='open'&&sim.stage>=Math.min(sim.dwell,20))return ['useDoor']
  if(sim.phase==='opening'||sim.phase==='closing')return
  if(way==='ato')return sim.canDispatch&&!sim.ato?['operateATO']:undefined
  const change=sim.changeover
  if(change?.canSwitchPower&&change.neutral)return ['switchPower']
  if(change?.canSwitchSignal&&!change.neutral)return ['switchSignal']
  if(sim.reverser!==1){
    // 지나친 만큼 후진하고, 정차한 뒤 전진으로 돌린다.
    if(sim.reverser===-1&&(sim.phase==='driving'||sim.phase==='missed')){
      const notch=sim.remaining< -.9?1:-4
      return notch===sim.notch?undefined:['setNotch',notch]
    }
    return sim.notch?['setNotch',0]:['moveReverser',sim.phase==='missed'?-1:1]
  }
  if(sim.phase==='closed')return sim.tractionReady||sim.notch?sim.notch===4?undefined:['setNotch',4]:undefined
  if(sim.phase==='missed')return sim.notch?['setNotch',0]:['moveReverser',-1]
  if(sim.phase!=='driving')return
  if(way==='reckless')return sim.notch===5?undefined:['setNotch',5]
  const gap=sim.reference-sim.velocity+(k%97===0?-30:0)
  const notch=sim.remaining<1.2?-5:gap>6?4:gap>2?1:gap<-25?-9:gap<-3?-6:gap<0?-3:0
  return notch===sim.notch?undefined:['setNotch',notch]
}
const opt=v=>v===undefined?null:v
const systems=[undefined,'ATS','ATC'],bases=['목표','추정','예상'],kinds=['line','curve','stop']
const phases=['open','closing','closed','driving','stopped','opening','missed','derailed','end']
const columns=rows=>Float64Array.from(rows.flat(),Number)
async function operate(spec){
  const {key,day,plan,sim}=await trip(spec)
  const c=sim.course
  const dispatch=/^K[2-8]/.test(plan.line.code)?new Dispatch(sim,net):undefined
  await dispatch?.load(sim)
  const guide=new DriveGuide(sim)
  // 제동 혼합은 한 틱 안에서도 여러 번 갱신되므로 호출마다 기록한다.
  const asked=[],brakes=[],update=sim.brakes.update
  sim.brakes.update=function(...args){
    update.apply(this,args)
    const [a,b]=this.cars
    asked.push([this.cutOut,...args]);brakes.push([this.regen,this.air,a.bc,a.mr,b.bc,b.mr,b.regen,+this.compressor])
  }
  const formation=sim.brakes.cars.map(x=>x.motor)
  const controls=[],state=[],trajectory=[],guided=[],cab=[],others=[]
  let shown
  for(let k=0;k<3000&&sim.phase!=='end';k++){
    if(k===700){controls.push([k,'toggleRegen']);sim.toggleRegen()}
    const call=control(sim,spec[4],k)
    if(call){controls.push([k,...call]);sim[call[0]](...call.slice(1))}
    sim.step(.5)
    const s=sim.terminalSignal,now=plan.service?sim.serviceTime:sim.environmentStart/1000+32400+sim.elapsed
    state.push([sim.position,sim.speed,sim.elapsed,sim.current.index,sim.target.index,sim.stopped,sim.phase==='driving',sim.ato,sim.derailRisk,
      systems.indexOf(s?.system),s?.limit??0,s?.braking??false,now])
    trajectory.push([phases.indexOf(sim.phase),sim.accel,sim.notch,sim.doors,sim.dwell,sim.buzzer,sim.reverser,sim.autoBraking,sim.distanceTravelled,sim.stage])
    const {limit,risk,pass,next}=guide.read(now)
    guided.push([limit,risk,...pass?[c.stations.findIndex(x=>x.stop.name===pass.name),pass.distance,pass.time,bases.indexOf(pass.basis)]:[-1,0,0,0],
      ...next?[kinds.indexOf(next.kind),next.limit,next.distance,next.decelerate]:[-1,0,0,0]])
    if(dispatch){
      shown=dispatch.update(sim)
      cab.push([shown.position,shown.markerDir,shown.callIndex,shown.ato,shown.now,shown.stopped,shown.delaySeconds??-1,shown.others.length])
      if(k%40===0)others.push(shown.others.map(o=>[o.number,o.position,o.dir,o.stopped]))
    }
  }
  return {
    input:{line:plan.line,dir:plan.dir,track:track(c.track),plan:journey(plan),day,network:dispatch?net[plan.line.code].stops.map(x=>x.name):null,
      environmentStart:sim.environmentStart,calls:sim.calls.map(p=>p.index),last:sim.final.index,dt:.5,controls,state:columns(state),trajectory:columns(trajectory),
      brakes:columns(asked)},
    output:{formation,system:opt(terminalSystem(c)),guide:columns(guided),brakes:columns(brakes),cab:columns(cab),others,
      fixed:shown?[shown.stations,shown.calls.map(x=>[x.name,x.arrival,x.departure]),shown.number,shown.itinerary]:null}
  }
}
const days=()=>{
  const times=[],out=[]
  for(let t=Date.UTC(2025,11,30)/1000;t<Date.UTC(2028,0,4)/1000;t+=3571.25){
    const {now,day}=serviceClock(t)
    times.push(t);out.push([now,day])
  }
  return {input:Float64Array.from(times),output:columns(out)}
}
const branches=()=>{
  const asked=Object.keys(net).flatMap(key=>net[key].stops.flatMap(s=>[1,-1].map(dir=>[key,s.name,dir])))
  return {input:{net:Object.entries(net).map(([code,l])=>[code,l.stops.map(s=>s.name)]),asked},
    output:asked.map(([key,name,dir])=>branchOptions(net,key,name,dir).map(b=>[b.key,b.index,b.dir,b.junction,b.destination]))}
}
export default {
  ...Object.fromEntries(trips.map(spec=>[spec.slice(0,3).concat(spec[4]).join(' '),()=>operate(spec)])),
  days,branches
}
