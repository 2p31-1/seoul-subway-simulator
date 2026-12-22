// seoul/saved.ts: 운행을 적고, 그 글에서 되살려 이어 달린다. 앱도 같은 글을 읽고 쓰므로 서로의 저장분이 통한다.
import {Course} from '../../../src/course.ts'
import {Simulation} from '../../../src/simulation.ts'
import {departure} from '../../../src/seoul/network.ts'
import {departures,readRuns} from '../../../src/seoul/service.ts'
import {defaults} from '../../../src/ui.ts'
import {findBooking,place,read,restore,settle,when,write} from '../../../src/seoul/saved.ts'
import {data,network} from '../fixture.mjs'
import {control} from './seoul/operations.mjs'
import {row} from './simulation.mjs'

const db=await data(),net=await network(),wall=Date.UTC(2026,11,22,11,41,0)
function start(choice,mode){
  const {plan,tracks}=departure(db,choice.key,choice.index,choice.dir,choice.booking,choice.vehicle)
  return new Simulation(new Course(plan.line,plan.dir,tracks),plan,mode)
}
const sorted=v=>Array.isArray(v)?v.map(sorted):v&&typeof v==='object'?Object.fromEntries(Object.keys(v).sort().map(k=>[k,sorted(v[k])])):v

/** at: 저장할 틱. 그때마다 되살린 운행을 more틱 더 달린다. */
async function travel([key,station,dir,mode,at,{day,vehicle='312025',way='manual',views=['cab']}={}]){
  const index=net[key].stops.findIndex(s=>s.name===station)
  if(index<0)throw Error(key+' '+station)
  let booking
  if(day!==undefined){
    const all=departures(await readRuns(key,day),key,index,dir,day)
    booking=all[Math.floor(all.length*.4)]
  }
  const choice={key,index,dir,vehicle,booking},sim=start(choice,mode)
  sim.environmentStart=wall-3.6e6
  const cases=[],out=[]
  for(let tick=0;tick<=at.at(-1);tick++){
    if(at.includes(tick)){
      const n=out.length,look={view:views[n%views.length],car:n%4,sitting:n%2>0}
      const text=write(sim,choice,look,'real',wall+n*4e6)
      const saved=read(text,net)
      const again=start({...choice,booking:await findBooking(saved)},saved.sim.mode)
      const time=n%2?'06:30':''
      const date=Date.now
      Date.now=()=>wall
      restore(again,saved)
      settle(again,saved,{...defaults,time},again.plan)
      Date.now=date
      const rewritten=sorted(JSON.parse(write(again,choice,look,time+'real',wall)))
      const controls=[],rows=[row(again)]
      for(let t=0;t<240&&again.phase!=='end';t++){
        const c=control(again,mode==='ride'?'ride':way,tick+t)
        if(c){controls.push([t,...c]);again[c[0]](...c.slice(1))}
        again.step(.5)
        if(t%8===0)rows.push(row(again))
      }
      cases.push({text,time,controls})
      out.push({rewritten,place:place(saved),when:when(saved.saved,wall+7e7),rows:Float64Array.from(rows.flat(),Number)})
    }
    const c=control(sim,mode==='ride'?'ride':way,tick)
    if(c)sim[c[0]](...c.slice(1))
    sim.step(.5)
  }
  return {input:{wall,cases},output:out}
}
function broken(){
  const choice={key:'K1',index:net.K1.stops.findIndex(s=>s.name==='시청'),dir:1,vehicle:'5111'}
  const sim=start(choice,'drive')
  sim.step(20)
  const text=write(sim,choice,{view:'drone',car:0,sitting:false},'real',wall)
  const change=edit=>{const r=JSON.parse(text);edit(r,r.sim);return JSON.stringify(r)}
  const texts=[text,'','{','null','[]','7','{}',text.slice(0,300),text+'x',
    ...[r=>r.version=0,r=>r.version=2,r=>r.key='K99',r=>r.key='toString',r=>r.index=400,r=>r.index=-1,r=>r.index=1.5,r=>r.origin='없는역',
      r=>r.dir=0,r=>r.dir='1',r=>r.look.view='scene',r=>r.look.view='boat',r=>r.look.view='glide',r=>r.look.car=30,r=>r.look.sitting=0,r=>delete r.sim,
      r=>r.saved=-1,r=>r.train={day:3},r=>r.train={day:0,number:'1',key:'K1',at:2,dep:30000},r=>r.extra=1,
      (_,s)=>s.phase='derailed',(_,s)=>s.phase='end',(_,s)=>s.mode='fly',(_,s)=>delete s.position,(_,s)=>s.speed='빠름',(_,s)=>s.speed=null,
      (_,s)=>s.speed=-1,(_,s)=>s.speed=101,(_,s)=>s.notch=2.5,(_,s)=>s.notch=6,(_,s)=>s.reverser=2,(_,s)=>s.doors=1.1,(_,s)=>s.ato=1,
      (_,s)=>s.results=[{}],(_,s)=>s.changeover.power='DCC',(_,s)=>s.changeover.distance=null,(_,s)=>delete s.changeover,
      (_,s)=>s.brakes=null,(_,s)=>delete s.brakes,(_,s)=>s.brakes.cars[0]=[1],(_,s)=>s.marks=[1]].map(change)]
  const unfit=[()=>{},(_,s)=>s.current=90,(_,s)=>s.target=0,r=>r.from='다른역',(_,s)=>s.position=9e7,(_,s)=>s.brakes.cars.pop(),
    (_,s)=>delete s.changeover,(_,s)=>s.changeover.next=8,(_,s)=>s.changeover.active=true].map(change)
  const fits=text=>{try{restore(start(choice,'drive'),read(text,net));return true}catch{return false}}
  return {input:{texts,unfit},output:{texts:texts.map(t=>!!read(t,net)),unfit:unfit.map(fits)}}
}
const trips=[
  ['K3','옥수',1,'drive',[0,21,60,130,260],{views:['cab','drone','free','glide','exterior']}],
  ['K2','강남',-1,'ride',[0,40,110,220],{views:['passenger','window']}],
  ['K1','종로5가',1,'drive',[50,150,190,230,270],{vehicle:'5111'}],
  ['K4','사당',1,'drive',[90,140,170,200,240]],
  ['K4','남태령',1,'ride',[10,140,300],{day:0}],
  ['K9X','당산',1,'ride',[100,260],{day:1,views:['front']}],
  ['K6','응암',1,'ride',[70,400]],
]
export default {broken,...Object.fromEntries(trips.map(t=>[t.slice(0,4).join(' '),()=>travel(t)]))}
