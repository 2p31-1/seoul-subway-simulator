// seoul/main.ts의 play: 노선을 골라 떠나고, 분기역에서 다른 계통으로 이어 달리고, 다시 시작하거나 되돌아간다.
// play는 화면에 묶인 함수라 부를 수 없다. 그 안의 순서(departure → new Game → continueTrip)를 여기서 그대로 밟는다.
import {departures,readRuns} from '../../../src/seoul/service.ts'
import {departure} from '../../../src/seoul/network.ts'
import {branchOptions} from '../../../src/seoul/branches.ts'
import {defaults} from '../../../src/ui.ts'
import {data,network} from '../fixture.mjs'
import {control} from './seoul/operations.mjs'
import {row} from './simulation.mjs'
import './game.mjs' // 장면·HUD·소리의 대역을 건다.

const {Game}=await import('../../../src/game.ts')
const db=await data(),net=await network(),wall=Date.UTC(2026,11,18,3,0,0)
const listed=o=>[o.key,o.index,o.dir,o.junction,o.destination]

function options(){
  const asked=Object.keys(net).flatMap(key=>[...new Set(net[key].stops.map(s=>s.name))].flatMap(name=>[1,-1].map(dir=>[key,name,dir])))
  return {input:asked,output:asked.map(a=>branchOptions(net,...a).map(listed))}
}

// 정위치 60 m 앞부터는 시속 5 km 아래로 내려가지 않게 다가가 선다. control만으로는 조금 앞에 서서 멈춘다.
function creep(s){
  if(s.mode==='ride'||s.phase!=='driving')return
  // 너무 물러났으면 다시 앞으로 간다.
  if(s.reverser===-1&&s.speed===0&&s.remaining>1.2)return s.notch?['setNotch',0]:['moveReverser',1]
  if(s.reverser!==1||s.remaining>60||s.remaining<-1||s.changeover?.canSwitchPower||s.changeover?.canSwitchSignal)return
  const speed=Math.max(5,s.reference)
  const notch=s.remaining<1.2?-5:s.velocity<speed-3?4:s.velocity<speed-1?2:s.velocity>speed+2?-4:0
  return ['setNotch',notch]
}
const turns=[]
async function open(mode,pick,previous){
  const real={date:Date.now,window:globalThis.window}
  Object.assign(globalThis.portGame.prefs,defaults)
  try{
    Date.now=()=>wall
    globalThis.window={addEventListener(){}}
    const {plan,tracks}=departure(db,pick.key,pick.index,pick.dir,pick.booking,pick.vehicle)
    const game=new Game(net,plan,mode,{state:'running'},{tracks,message(){},vehicles:()=>({vehicles:[],now:0}),restart:(m,p)=>turns.push([m,p])})
    await game.open()
    if(previous)game.continueTrip(previous)
    game.stage='on'
    return game
  }finally{Date.now=real.date;globalThis.window=real.window}
}

/** steps: 'branch N'은 N번째 분기, 'restart'와 'turn'은 결과 화면의 단추. 각 뒤에 다음 역(또는 종점)까지 달린다. */
async function travel({key,index,dir,mode,steps,vehicle='312025',booked}){
  let pick={key,index,dir,vehicle}
  if(booked!==undefined){
    const runs=await readRuns(key,0),all=departures(runs,key,index,dir,0)
    pick.booking=all[booked]
    if(!pick.booking)throw Error('열차 없음 '+key)
  }
  const legs=[],out=[]
  let game=await open(mode,pick)
  for(let n=0;;n++){
    const sim=game.sim,controls=[],rows=[row(sim)],from=sim.current
    let ticks=0
    for(;ticks<900&&sim.phase!=='end'&&!(sim.phase==='open'&&sim.current!==from);ticks++){
      const c=creep(sim)??control(sim,mode==='ride'?'ride':'manual',ticks)
      if(c){controls.push([ticks,...c]);sim[c[0]](...c.slice(1))}
      sim.step(.5)
      if(ticks%10===0)rows.push(row(sim))
    }
    rows.push(row(sim))
    const standing=!sim.derailment&&(sim.phase==='end'||sim.phase==='open')
    const choices=pick.booking||!standing?[]:branchOptions(net,pick.key,sim.current.stop.name,pick.dir)
    const step=steps[n]
    legs.push({controls,ticks,step:step??null})
    out.push({line:sim.course.line.code,from:from.stop.name,at:sim.current.stop.name,destination:sim.destination,choices:choices.map(listed),
      results:sim.results.length,rows:Float64Array.from(rows.flat(),Number)})
    if(!step)break
    if(step.startsWith('branch')){
      const to=choices[Number(step.slice(7))%choices.length]
      if(!to)throw Error(`${key} ${index} ${dir} ${mode} ${ticks} ${sim.phase} ${sim.remaining} ${sim.current.stop.name}: 분기 없음`)
      pick={key:to.key,index:to.index,dir:to.dir,vehicle}
      game=await open(sim.mode,pick,sim)
    }else{
      turns.length=0;game.action(step)
      const [[m,p]]=turns
      pick={key:pick.key,index:pick.key==='K2'?pick.index:p.start,dir:p.dir,booking:p.service?pick.booking:undefined,vehicle}
      game=await open(m,pick)
    }
  }
  return {input:{key,index,dir,vehicle,mode,wall,booked:booked??null,legs},output:out}
}

// 분기를 고를 수 있는 역 가운데 고르게 뽑아, 한 정거장 앞에서 떠난다.
function junctions(){
  const all=[]
  for(const key of Object.keys(net)){
    const stops=net[key].stops
    const found=stops.flatMap((s,i)=>[1,-1].filter(dir=>stops[i-dir]&&branchOptions(net,key,s.name,dir).length).map(dir=>({key,index:i-dir,dir})))
    for(const at of [.1,.6])if(found.length)all.push(found[Math.floor(found.length*at)])
  }
  return [...new Map(all.map(t=>[JSON.stringify(t),t])).values()]
}
const at=(key,name)=>{
  const index=net[key].stops.findIndex(s=>s.name===name)
  if(index<0)throw Error(key+' '+name)
  return index
}
const trips=[
  ...junctions().map((t,i)=>({...t,mode:i%3?'drive':'ride',steps:['branch '+i%4,...i%2?['restart']:['turn']]})),
  {key:'K2',index:at('K2','강남'),dir:1,mode:'ride',steps:['restart','turn']},
  {key:'K2',index:at('K2','강남'),dir:-1,mode:'drive',steps:['restart']},
  {key:'K1',index:at('K1','용산'),dir:1,mode:'drive',vehicle:'5111',steps:['restart','turn']},
  {key:'K3',index:at('K3','옥수'),dir:1,mode:'ride',booked:40,steps:['restart','turn']},
  {key:'K4',index:at('K4','남태령'),dir:1,mode:'ride',booked:25,steps:['restart']}
]
export default {options,...Object.fromEntries(trips.map(t=>[[t.key,net[t.key].stops[t.index].name,t.dir,t.mode,...t.steps].join(' '),()=>travel(t)]))}
