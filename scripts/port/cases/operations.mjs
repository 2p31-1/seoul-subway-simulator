// seoul/{dispatch,drive-guide,brake-blend,calendar,branches,terminal}.ts: 실제로 운행하며 매 틱의 입력과 출력을 기록한다.
import fs from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {Course} from '../../../src/course.ts'
import {departure,routes,seoulNetwork} from '../../../src/seoul/network.ts'
import {corridorRuns,departures} from '../../../src/seoul/service.ts'
import {serviceClock} from '../../../src/seoul/calendar.ts'
import {branchOptions} from '../../../src/seoul/branches.ts'
import {terminalSystem} from '../../../src/seoul/terminal.ts'
import {Dispatch} from '../../../src/seoul/dispatch.ts'
import {DriveGuide} from '../../../src/seoul/drive-guide.ts'
import {loadDynamics} from '../../../src/seoul/dynamics.ts'
import {Simulation} from '../../../src/simulation.ts'

const root=new URL('../../../public/',import.meta.url)
const db=JSON.parse(fs.readFileSync(new URL('data/seoul.json',root)))
await loadDynamics(fs.readFileSync(new URL('wasm/rail_core.wasm',root)))
const net=seoulNetwork(db)
const read=(key,day)=>corridorRuns(JSON.parse(gunzipSync(fs.readFileSync(new URL('data/service/'+key.slice(0,2)+'-'+day+'.bin',root)))),key)
// 웹의 fetch를 파일로 대신한다(Dispatch.load의 무료 운행).
globalThis.fetch=async url=>{
  const file=new URL(String(url).replace(/^\.?\//,''),root)
  return fs.existsSync(file)?new Response(fs.readFileSync(file)):new Response(null,{status:404})
}

export const line=l=>({...l,path:[]})
export const journey=({service,train,line:_,...plan})=>({...plan,train:train??null,service:service?{
  ...service,runs:service.runs?true:null,times:Object.entries(service.times),passTimes:service.passTimes?Object.entries(service.passTimes):null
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
function trip([key,dir,at,when,way]){
  const base=db[key==='K9X'?'K9':key],n=base.stops.length-Number(key==='K9X')
  let index=Math.floor((dir===1?at:1-at)*(n-1)),booking
  if(when<2){
    const runs=read(key,when)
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
function control(sim,way,k){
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
export async function* operations(){
  for(const spec of trips){
    const {sim,plan,key,...head}=trip(spec)
    const c=sim.course
    const dispatch=/^K[2-8]/.test(plan.line.code)?new Dispatch(sim,net):undefined
    await dispatch?.load(sim)
    const guide=new DriveGuide(sim)
    const calls=[],update=sim.brakes.update
    sim.brakes.update=function(...args){update.apply(this,args);calls.push([this.cutOut,...args,this.regen,this.air,this.cars[0].bc,this.cars[0].mr,this.cars[1].bc,this.cars[1].mr,this.cars[1].regen])}
    const track=c.track,ticks=[]
    const dt=.5
    for(let k=0;k<3000&&sim.phase!=='end';k++){
      calls.length=0
      if(k===700)sim.toggleRegen()
      const input=control(sim,spec[4],k)
      if(input)sim[input[0]](...input.slice(1))
      sim.step(dt)
      const s=sim.terminalSignal
      const row={input:opt(input),
        sim:[sim.position,sim.speed,sim.elapsed,sim.current.index,sim.target.index,sim.stopped,sim.phase==='driving',sim.ato,sim.derailRisk,s?[s.system,s.limit,s.braking]:null],
        more:[sim.phase,sim.accel,sim.notch,sim.doors,sim.dwell,sim.buzzer,sim.reverser,sim.autoBraking,sim.distanceTravelled,sim.changeover?.notice??''],
        brakes:calls.map(a=>[...a])}
      const now=plan.service?sim.serviceTime:(sim.environmentStart/1000+32400+sim.elapsed)
      const g=guide.read(now)
      row.now=now
      row.guide=[g.limit,g.risk,g.pass?[g.pass.name,g.pass.distance,g.pass.time,g.pass.basis]:null,
        g.next?[g.next.kind,g.next.limit,g.next.distance,g.next.decelerate]:null]
      if(dispatch){
        const d=dispatch.update(sim)
        row.cab=[d.position,d.markerDir,d.callIndex,d.ato,d.now,d.stopped,opt(d.delaySeconds),d.others.length]
        if(k%40===0){
          row.others=d.others.map(o=>[o.number,o.position,o.dir,o.stopped])
          row.fixed=[d.stations,d.calls.map(x=>[x.name,x.arrival,x.departure]),d.number,d.itinerary]
        }
      }
      ticks.push(row)
    }
    const {service,...rest}=track
    yield {key,...head,dt,line:line(plan.line),track:rest,plan:journey(plan),system:opt(terminalSystem(c)),
      environmentStart:sim.environmentStart,calls:sim.calls.map(p=>p.index),last:sim.final.index,
      formation:sim.brakes.cars.map(x=>x.motor),ticks}
  }
}
export function branches(){
  return {
    net:Object.entries(net).map(([code,l])=>[code,l.stops.map(s=>s.name)]),
    options:Object.keys(net).flatMap(key=>net[key].stops.flatMap(s=>[1,-1].map(dir=>
      [key,s.name,dir,branchOptions(net,key,s.name,dir).map(b=>[b.key,b.index,b.dir,b.junction,b.destination])])))
  }
}
export function clocks(){
  const rows=[]
  for(let t=Date.UTC(2025,11,30)/1000;t<Date.UTC(2028,0,4)/1000;t+=3571.25){
    const {now,day}=serviceClock(t)
    rows.push([t,now,day])
  }
  return rows
}
// 구간마다 상대 노선의 종착이 다른 노선도 확인한다.
export const systems=()=>Object.keys(routes).flatMap(key=>[1,-1].map(dir=>{
  const n=(db[key==='K9X'?'K9':key]).stops.length-Number(key==='K9X')
  const {plan,tracks}=departure(db,key,dir===1?0:n-1,dir)
  return [key,dir,opt(terminalSystem(new Course(plan.line,dir,tracks)))]
}))
