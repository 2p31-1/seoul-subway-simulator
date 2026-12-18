// seoul/service.ts·changeover.ts: 시각표 예약, 마주 오는 열차 위치, 전환 구간 상태를 기록한다.
import fs from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {departure} from '../../../src/seoul/network.ts'
import {corridorRuns,departures,counterpart,formatTime} from '../../../src/seoul/service.ts'
import {ChangeoverState} from '../../../src/seoul/changeover.ts'
import {courses} from './wayside-plan.mjs'

const root=new URL('../../../public/data/',import.meta.url)
const db=JSON.parse(fs.readFileSync(new URL('seoul.json',root)))
export function bookings(){
  const rows=[]
  for(const [key,day] of [['K1',0],['K1S',1],['K2',0],['K3',1],['K5',0],['K5M',0],['K6',0],['K9',0],['K9X',0],['Kc',0]]){
    const file=key.slice(0,2)+'-'+day+'.bin'
    const runs=corridorRuns(JSON.parse(gunzipSync(fs.readFileSync(new URL('service/'+file,root)))),key)
    const n=db[key==='K9X'?'K9':key].stops.length
    for(const dir of [1,-1])for(const index of [0,Math.floor(n*.4),n-1-Number(key==='K9X')]){
      const list=departures(runs,key,index,dir,day)
      const row={key,day,file,dir,index,list:list.map(b=>b.run[0]+'/'+b.at),pick:null}
      rows.push(row)
      if(!list.length)continue
      const pick=Math.floor(list.length*.6),booking=list[pick]
      let trip
      try{trip=departure(db,key,index,dir,booking)}catch{continue}
      const {plan,tracks}=trip,s=plan.service
      row.pick=pick
      row.line=plan.line.code;row.start=plan.start
      row.names=plan.line.stops.map(s=>s.name);row.stops=tracks[key][dir===1?0:1].stops.map(s=>s.d)
      row.service={start:s.start,times:Object.entries(s.times),passTimes:Object.entries(s.passTimes),opposing:s.opposing,
        signalTrains:s.signalTrains.map(t=>[t.calls,t.reverse,t.express]),runs:!!s.runs}
      row.train=[plan.train.number,plan.train.destination,plan.train.destinationIndex,plan.train.stopIndices]
      row.clock=formatTime(s.start)
      row.meets=[0,333.3,1200].map(t=>s.signalTrains.map(c=>{const m=counterpart(c.calls,s.start+t,c.reverse);return m?[m.at,m.v,m.dwell]:null}))
    }
  }
  return rows
}
export function changeovers(){
  const rows=[]
  for(const {key,dir,course:c} of courses()){
    for(const automatic of [false,true]){
      const steps=[],state=new ChangeoverState(c,c.length*.1,c.length,automatic)
      for(let d=c.length*.1,i=0;d<c.length;d+=23,i++){
        state.update(d,automatic)
        // 한참 지나서 손으로 바꾼 것처럼 전환한다.
        if(i%40===39){state.power=state.requiredPower;state.signal=state.requiredSignal}
        const now=[state.power,state.signal,state.neutral,state.tractionBlocked,Number.isFinite(state.distance)?state.distance:-1,state.location,state.notice,state.canSwitchPower,state.canSwitchSignal]
        if(JSON.stringify(now)!==JSON.stringify(steps.at(-1)?.[1]))steps.push([i,now])
      }
      rows.push({key,dir,automatic,steps})
    }
  }
  return rows
}
