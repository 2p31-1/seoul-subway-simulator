// waysidePlan.ts·signal-traffic.ts: 모든 노선·방향의 선로변 배치와 신호 현시를 기록한다.
import fs from 'node:fs'
import {Course} from '../../../src/course.ts'
import {departure,routes} from '../../../src/seoul/network.ts'
import {waysidePlan} from '../../../src/scene/waysidePlan.ts'
import {aspectFor} from '../../../src/scene/signal-traffic.ts'
import {Simulation} from '../../../src/simulation.ts'

const db=JSON.parse(fs.readFileSync(new URL('../../../public/data/seoul.json',import.meta.url)))
export function* courses(){
  for(const key of Object.keys(routes)){
    const n=db[key==='K9X'?'K9':key]?.stops.length
    if(!n)continue
    for(const dir of [1,-1]){
      const {plan,tracks}=departure(db,key,dir===1?0:n-1,dir)
      yield {key,dir,plan,course:new Course(plan.line,dir,tracks)}
    }
  }
}
export function plans(){
  return [...courses()].map(({key,dir,course})=>({key,dir,sites:waysidePlan(course)}))
}
export function aspects(){
  const rows=[]
  for(const {key,dir,plan,course:c} of courses()){
    const sim=new Simulation(c,plan,'drive')
    const heads=waysidePlan(c).filter(s=>s.kind==='signal').map(s=>s.signal)
    for(let k=0;k<12;k++){
      // 마주 오는 열차와 앞선 열차 한 편성씩을 시각표로 넣는다.
      const at=c.length*(k+.37)/12,o=c.length*((k*5+3)%12+.61)/12
      sim.position=at;sim.phase=k%3?'driving':'closed'
      plan.service={start:100+k,times:{},opposing:[[[o+900,0,90],[o-900,130,130]]],
        ...k%2?{signalTrains:[{calls:[[o+900,0,90],[o-900,130,130]],reverse:true,express:k%4===1},
          {calls:[[o-900,0,90],[o+900,130,130]],reverse:false,express:k%4===3}]}:{}}
      rows.push({key,dir,k,value:heads.map(h=>aspectFor(h,sim)+','+aspectFor(h,sim,true)).join(' ')})
    }
  }
  return rows
}
