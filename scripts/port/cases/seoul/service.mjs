// 시각표 읽기, 예약, 마주 오는 열차의 위치. 모든 시각표 파일을 읽는다.
import fs from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {departure} from '../../../../src/seoul/network.ts'
import {corridorRuns,departures,counterpart,formatTime} from '../../../../src/seoul/service.ts'
import {data} from '../../fixture.mjs'

const folder=new URL('../../../../public/data/service/',import.meta.url)
const times=[0,333.3,1200]
const run=(key,day)=>async()=>{
  const db=await data(),file='service/'+key.slice(0,2)+'-'+day+'.bin'
  const runs=corridorRuns(JSON.parse(gunzipSync(fs.readFileSync(new URL('../'+file,folder)))),key)
  const n=db[key==='K9X'?'K9':key].stops.length,input=[],output=[]
  for(const dir of [1,-1])for(const index of [0,Math.floor(n*.4),n-1-Number(key==='K9X')]){
    const list=departures(runs,key,index,dir,day),pick=Math.floor(list.length*.6)
    const row={dir,index,pick:null},out={list:list.map(b=>b.run[0]+'/'+b.at)}
    input.push(row);output.push(out)
    if(!list.length)continue
    const {plan,tracks}=departure(db,key,index,dir,list[pick]),s=plan.service
    Object.assign(row,{pick,code:plan.line.code,start:plan.start,names:plan.line.stops.map(s=>s.name),stops:tracks[key][dir===1?0:1].stops.map(s=>s.d)})
    Object.assign(out,{start:s.start,times:Object.entries(s.times).map(([i,c])=>[+i,...c]),
      // K9X에서 개화를 지나는 시각은 "-1"에 들어가고 아무도 읽지 않는다.
      passTimes:Object.entries(s.passTimes).map(([i,t])=>[+i,t]).filter(e=>e[0]>=0),
      opposing:s.opposing,signalTrains:s.signalTrains.map(t=>[t.calls,t.reverse,t.express]),runs:!!s.runs,
      train:[plan.train.number,plan.train.type,plan.train.destination,plan.train.destinationIndex,plan.train.stopIndices],clock:formatTime(s.start),
      meets:times.map(t=>s.signalTrains.map(c=>{const m=counterpart(c.calls,s.start+t,c.reverse);return m?[m.at,m.v,m.dwell]:null}))})
  }
  return {input:{key,day,file,times,trips:input},output:{size:runs.length,trips:output}}
}
const extra={K1:['K1S','K1D','K1G'],K2:['K2S','K2D'],K5:['K5M'],K9:['K9X']}
export default Object.fromEntries(fs.readdirSync(folder).sort().flatMap(f=>{
  const key=f.slice(0,2),day=+f[3]
  return [key,...extra[key]??[]].map(k=>[k+'-'+day,run(k,day)])
}))
