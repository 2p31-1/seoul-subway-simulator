// scene/intercity.ts의 시각표: 노선마다 지나는 일반열차의 경로와 시각별 위치, 요일 계산.
import rows from '../../../../native/metal/src/port/data/intercity-data.json' with {type:'json'}
import {intercityClock,intercityPaths,intercityPosition} from '../../../../src/scene/intercity.ts'
import {gwangmyeongLayout} from '../../../../src/scene/gwangmyeong.ts'
import {trip} from '../../fixture.mjs'
const starts=[]
for(const day of [null,0,1])for(let elapsed=-4000;elapsed<900000;elapsed+=7919.25)starts.push([day,elapsed])
const environmentStart=Date.UTC(2026,11,18,20,0,0)
const clocks=()=>({input:{environmentStart,starts},output:starts.map(([day,elapsed])=>{
  const c=intercityClock({plan:{service:day===null?undefined:{day}},environmentStart,elapsed,serviceTime:elapsed})
  return [c.day,c.time]
})})
export const lines=['K1','K1S','K1D','K1G','Kc','Kf','Kh','K3'].flatMap(key=>[1,-1].map(dir=>[key,dir]))
async function schedule(key,dir){
  const {course:c,input}=await trip(key,dir===1?0:-1,dir)
  const gm=key==='K1G'?gwangmyeongLayout(c.stations.find(s=>s.stop.name==='광명').d,dir).center:null
  const paths=intercityPaths(c,rows)
  // 앞뒤 여유를 포함한 운행 시간 전체를 나누어 위치를 묻는다.
  const times=paths.map(p=>{
    const a=p.calls[0].time-90,b=p.calls.at(-1).time+90
    return Float64Array.from({length:60},(_,i)=>a+(b-a)*i/59)
  })
  return {input:{...input,gm,times},output:{
    paths:paths.map(p=>[p.number,p.kind,p.days,p.forward,p.viaGm,p.stopGm,p.calls.map(q=>[q.at,q.time,!!q.pass])]),
    positions:paths.map((p,i)=>Float64Array.from(times[i],t=>intercityPosition(p,t)??-1e9))}}
}
export default {clocks,...Object.fromEntries(lines.map(([key,dir])=>[key+' '+dir,()=>schedule(key,dir)]))}
