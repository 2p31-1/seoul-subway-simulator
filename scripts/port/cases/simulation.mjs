// simulation.ts: 사람의 조작과 무작위 조작으로 달리며 매 틱의 모든 상태를 기록한다.
// input.controls의 [틱, 이름, 인자…]를 Rust에서 그대로 되풀이한다.
import fs from 'node:fs'
import {departure} from '../../../src/seoul/network.ts'
import {departures,readRuns} from '../../../src/seoul/service.ts'
import {loadDynamics} from '../../../src/seoul/dynamics.ts'
import {Simulation,notchLabel} from '../../../src/simulation.ts'
import {Course} from '../../../src/course.ts'
import {data,network} from '../fixture.mjs'
import {control} from './seoul/operations.mjs'

const db=await data(),net=await network()
if(await loadDynamics(fs.readFileSync(new URL('../../../public/wasm/rail_core.wasm',import.meta.url)))!=='wasm')throw Error('rail_core.wasm')
const random=seed=>()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/2**32}
const phases=['open','closing','closed','driving','stopped','opening','missed','derailed','end']
const vehicle=t=>({id:t.id,line:t.line,from:t.from,to:t.to,dir:t.dir,destinationIndex:t.destinationIndex,updatedAt:t.updatedAt,
  progress:t.progress,segmentSeconds:t.segmentSeconds,basis:t.basis,stopIndices:t.stopIndices})
export const written=({start,dir,stopIndices,service:s,train:t})=>({start,dir,stopIndices:stopIndices??null,train:t?vehicle(t):null,
  service:s?{start:s.start,day:s.day,runs:false,times:Object.entries(s.times),passTimes:null}:null})
// 천천히 정지 위치를 지나치거나, 절연구간에서 멈춘 뒤 구원을 부른다.
function special(sim,way,k){
  const driving=sim.phase==='driving'
  if(way==='runaway')return driving?sim.notch===5?undefined:['setNotch',5]:control(sim,'reckless',k)
  if(way==='creep'){
    if(sim.phase==='missed'&&!sim.brakes)return ['recover']
    return driving?['setNotch',sim.velocity<30?3:0]:control(sim,'reckless',k)
  }
  const c=sim.changeover
  if(way==='stranded'&&driving&&c?.distance<200&&!c.neutral&&sim.velocity>18)return ['setNotch',-6]
  if(way==='stranded'&&driving&&c?.neutral){
    if(sim.speed>0&&!sim.towing)return ['setNotch',-8]
    return sim.towing?undefined:c.canSwitchPower?['switchPower']:['setNotch',1]
  }
  if(way==='stubborn'&&(c?.canSwitchPower||c?.canSwitchSignal)&&k%400<300)return ['setNotch',k%2?3:0]
  return control(sim,sim.mode==='ride'?'ride':['ato','reckless'].includes(way)?way:'manual',k)
}
export const row=s=>{
  const c=s.changeover,t=s.terminalSignal,b=s.brakes
  return [s.position,s.speed,s.accel,s.notch,phases.indexOf(s.phase),s.mode==='drive',s.stage,s.elapsed,s.doors,s.dwell,s.buzzer,s.reverser,
    s.current.index,s.target.index,s.ato,s.autoDoors,s.autoBraking,s.overLimit,s.distanceTravelled,s.lastError,s.following,s.referenceAge,s.derailRisk,
    s.velocity,s.lineSpeed,s.derailLimit,s.remaining,s.stopped,s.score,s.progress,s.brakingDistance,s.reference,s.left,s.right,s.serviceTime,
    s.departureTime??-1,s.arrivalTime??-1,s.atoAvailable,s.tractionReady,s.canDispatch,s.atReverseBoundary,
    s.maximum,s.sped,s.corrected,s.manual,s.legTime,s.followError,s.referenceHold,s.towing,s.reverseBoundary,s.announcer,
    t?t.limit:-1,t?t.braking:false,t?.system==='ATS',
    c?c.power==='DC':-1,c?c.signal==='ATC':-1,c?c.neutral:-1,c?c.tractionBlocked:-1,c?c.distance:-1,
    b?b.regen:-1,b?b.air:-1,b?b.cars[0].mr:-1,s.derailment?s.derailment.elapsed:-1,s.derailment?s.derailment.position:-1]
}
// [이름, 노선, 방향, 역 비율, 운전 방식, 선택 사항]
const trips=[
  ['ride booked','K3',1,.3,'ride',{day:0}],['ride booked 1','K1',1,.2,'ride',{day:0,long:true}],['ride free','K8',-1,.6,'ride',{}],
  ['ride express','K9X',1,0,'ride',{long:true}],['ride 4','K4',-1,0,'ride',{long:true}],['switching','K4',1,.25,'manual',{day:0,long:true}],
  ['missed changeover','K4',-1,.28,'stubborn',{long:true}],['missed changeover 1','K1',1,.3,'stubborn',{long:true}],
  ['ato','K5',1,.4,'ato',{}],['assist','K2',-1,.5,'assisted',{}],['terminus 7','K7',-1,1,'reckless',{}],
  ['terminus 1','K1',1,1,'reckless',{}],['buffer 9','K9',-1,1,'runaway',{}],['buffer Kk','Kk',-1,1,'runaway',{}],
  ['buffer Kd','Kd',1,1,'runaway',{}],['overspeed','K6',1,.1,'reckless',{}],['overspeed 2','K3',1,.35,'reckless',{}],
  ['tokyo ride','K5',1,.4,'ride',{code:'G'}],['tokyo drive','K6',1,.3,'manual',{code:'M'}],['tokyo run past','K6',1,.3,'reckless',{code:'M'}],
  ['under way','K7',1,.3,'ride',{live:.6}],['under way drive','K2',1,.3,'manual',{live:.2}],
  ['creep 9','K9',-1,1,'creep',{}],['creep Kk','Kk',-1,1,'creep',{}],['creep 1','K1',1,1,'creep',{}],['creep tokyo','K6',1,.3,'creep',{code:'M'}],
  ['stranded','K1',1,'서울역','stranded',{}],['stranded 4','K4',-1,'선바위','stranded',{}],['stubborn 4','K4',1,'남태령','stubborn',{}],
  ...Array.from({length:14},(_,i)=>['random '+i,['K1','K2','K3','K4','K5','K7','K9','Kd','K4','K1','K6','Kk','K5','K3'][i],i%2?1:-1,.15+.055*i,
    'random',{seed:97+i*7919,live:i%3?undefined:.3,code:i>11?'T':undefined,day:i===2?0:undefined}])
]
async function operate([name,key,dir,at,way,{day,long,live,code,seed=5}]){
  const n=db[key==='K9X'?'K9':key].stops.length-Number(key==='K9X')
  // 1이면 종점 바로 앞 역이다.
  let index=typeof at==='string'?net[key].stops.findIndex(s=>s.name===at):at===1?dir===1?n-2:1:Math.floor((dir===1?at:1-at)*(n-1)),booking
  if(day!==undefined){
    const runs=await readRuns(key,day)
    for(const i of Array.from({length:n},(_,j)=>j).sort((a,b)=>Math.abs(a-index)-Math.abs(b-index))){
      const list=departures(runs,key,i,dir,day).filter(b=>b.at<b.run[4].length-4)
      booking=list[Math.floor(list.length*.4)]
      if(booking){index=i;break}
    }
    if(!booking)throw Error(name+': 열차 없음')
  }
  let {plan,tracks}=departure(db,key,index,dir,booking)
  if(code){plan.line={...plan.line,code};tracks={[code]:tracks[key]}}
  const course=new Course(plan.line,dir,tracks),last=course.stations.at(-1).i
  const next=course.stations[course.travelIndex(plan.start)+1].i
  if(live)plan.train={id:'A1',number:'A1',line:plan.line.code,from:plan.start,to:next,dir,destination:'',type:'',delay:null,updatedAt:0,
    progress:live,segmentSeconds:110,destinationIndex:last,basis:'live',stopIndices:[]}
  const r=random(seed),pick=a=>a[Math.floor(r()*a.length)]
  const controls=[],events=[],results=[],notices=[],rows=[]
  let tick=-1
  const started=written(plan)
  const listen=s=>{s.events=e=>events.push([tick,e,s.elapsed]);s.environmentStart=0;return s}
  let sim=listen(new Simulation(course,plan,way==='ride'?'ride':'drive'))
  function call(name,...args){
    controls.push([tick,name,...args])
    switch(name){
      case 'driverAssist':case 'followEnabled':sim[name]=args[0];return
      case 'observe':sim.observe(args[0]??undefined,...args.slice(1));return
      case 'continue':{
        // 같은 열차로 이 역에서 새로 떠난다.
        const previous=sim
        if(previous.current.index>=previous.final.index)return
        sim=listen(new Simulation(course,{...plan,start:previous.current.i,train:undefined},args[0]))
        sim.results=previous.results.slice();sim.distanceTravelled=previous.distanceTravelled;sim.elapsed=previous.elapsed
        sim.continueAtStation(previous);return
      }
      default:sim[name](...args)
    }
  }
  if(way==='assisted')call('driverAssist',true)
  const steps=[.5,1/60,.1,1/30,.25],dts=[]
  const ticks=long?4200:2200
  for(tick=0;tick<ticks&&sim.phase!=='end';tick++){
    const human=way==='ride'?undefined:special(sim,way,tick)
    if(human)call(...human)
    if(way==='ride'&&live&&tick%25===0)observe()
    if(way==='random'&&r()<.12){
      const a=pick(['notch','notch','door','auto','ato','mode','up','reverser','power','signal','regen','assist','observe','recover','derail','continue','follow'])
      switch(a){
        case 'notch':call('setNotch',Math.floor(r()*15)-9);break
        case 'door':call('useDoor');break
        case 'auto':call('toggleAutoDoors');break
        case 'ato':call('operateATO');break
        case 'mode':if(r()<.3)call('switchMode');break
        case 'up':call('moveReverser',pick([1,-1]));break
        case 'reverser':call('selectReverser',pick([1,0,-1]));break
        case 'power':call('switchPower');break
        case 'signal':call('switchSignal');break
        case 'regen':call('toggleRegen');break
        case 'assist':call('driverAssist',r()<.5);break
        case 'follow':call('followEnabled',r()<.8);break
        case 'recover':call('recover');break
        case 'observe':observe();break
        case 'continue':if(sim.stopped&&sim.phase!=='end'&&r()<.5)call('continue',pick(['drive','ride']));break
        case 'derail':if(tick>1500)call('derail','collision',Math.floor(r()*4),pick([1,-1]));break
      }
    }
    function observe(){
      const now=1e6+tick*500,far=r()<.1,gone=r()<.1
      const from=course.stations[Math.max(0,Math.min(course.stations.length-2,sim.current.index+pick([0,0,0,1])))]
      const to=r()<.2?null:course.stations[from.index+1].i
      const span=sim.target.d-sim.current.d
      const progress=far?r():Math.max(0,Math.min(1,(sim.position-sim.current.d+(r()-.5)*300)/span))
      const v={id:plan.train?.id??'A1',line:plan.line.code,from:from.i,to,dir,destinationIndex:last,updatedAt:now-(gone?130000:r()*60000),
        progress,segmentSeconds:60+r()*90,basis:r()<.9?'live':'pattern',stopIndices:[]}
      call('observe',r()<.05?null:v,now-r()*45000,now,r()<.9?1:2)
    }
    const dt=way==='random'?pick(steps):tick%160<20?1/60:.5
    dts.push(dt)
    sim.step(dt)
    rows.push(row(sim))
    const said=sim.changeover?.notice??''
    if(said!==notices.at(-1)?.[1])notices.push([tick,said])
  }
  for(const x of sim.results)results.push([x.name,x.error,x.corrected,x.time,x.maxSpeed,x.score,x.automatic])
  const d=sim.derailment
  return {
    input:{line:plan.line,dir,track:(({service,...rest})=>rest)(course.track),plan:started,mode:way==='ride'?'ride':'drive',controls,dts:Float64Array.from(dts)},
    output:{calls:sim.calls.map(p=>p.index),destination:sim.destination,rows:Float64Array.from(rows.flat(),Number),events,results,notices,
      label:notchLabel(sim.notch),derailment:d?[d.cause,d.speed,d.limit,d.side,d.car]:null}
  }
}
export default Object.fromEntries(trips.map(spec=>[spec.slice(0,4).join(' '),()=>operate(spec)]))
