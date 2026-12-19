// 시각표 열차로 실제로 달리며 노선 전체의 신호등 색이 바뀌는 순간과 바뀐 색을 적는다.
import fs from 'node:fs'
import {Batch} from '../../../../src/scene/geometry.ts'
import {updateWayside,wayside} from '../../../../src/scene/wayside.ts'
import {departure} from '../../../../src/seoul/network.ts'
import {departures,readRuns} from '../../../../src/seoul/service.ts'
import {loadDynamics} from '../../../../src/seoul/dynamics.ts'
import {Simulation} from '../../../../src/simulation.ts'
import {Course} from '../../../../src/course.ts'
import {data,network,surfaces} from '../../fixture.mjs'
import {written} from '../simulation.mjs'
const db=await data(),net=await network(),kit=await surfaces()
if(await loadDynamics(fs.readFileSync(new URL('../../../../public/wasm/rail_core.wasm',import.meta.url)))!=='wasm')throw Error('rail_core.wasm')
const calls=list=>list.map(q=>Float64Array.from([q[0],q[1],q[2]],v=>v??0))
// [계통, 방향, 출발역 또는 노선에서의 자리, 하루 열차 가운데 고를 자리]. 나머지 노선은 신호등이 없다.
const trips=[['K1',1,'구로',.3],['K1',-1,'부평',.5],['K1',-1,'동인천',.6],['K1S',1,'금정',.4],['K1D',1,'구로',.5],['K4',1,'동작',.5],['K4',-1,'과천',.3],
  ...['K1S','K1D','K1G','K2','K2S','K2D','K4','K7','K9','K9X','Kc','Kd','Ke','Kf','Kg','Kh','Ki','KcS','KfG']
    .flatMap((key,i)=>[[key,1,.15+i*.03,.5],[key,-1,.85-i*.03,.4]])]
async function drive([key,dir,from,part]){
  const stops=net[key].stops,n=stops.length
  const at=typeof from==='string'?stops.findIndex(s=>s.name===from):Math.round(from*(n-1))
  if(at<0)throw Error('역 없음 '+key+' '+from)
  const runs=await readRuns(key,0)
  let index=at,booking
  for(const i of Array.from({length:n},(_,j)=>j).sort((a,b)=>Math.abs(a-at)-Math.abs(b-at))){
    const list=departures(runs,key,i,dir,0).filter(b=>b.at<b.run[4].length-4)
    booking=list[Math.floor(list.length*part)]
    if(booking){index=i;break}
  }
  if(!booking)throw Error('열차 없음 '+key)
  const {plan,tracks}=departure(db,key,index,dir,booking)
  const course=new Course(plan.line,dir,tracks),sim=new Simulation(course,plan,'ride')
  sim.environmentStart=0
  const b=new Batch(course,kit)
  wayside(b,-180,course.length+180);b.finish()
  const lens=b.group.children.find(m=>m.geometry.type==='CircleGeometry')
  if(!lens)throw Error('신호등 없음 '+key)
  const changes=[],colours=lens.instanceColor
  const shown=new Float32Array(colours.array.length).fill(-1)
  let last=0
  for(let tick=0;tick<4800&&sim.phase!=='end';tick++){
    updateWayside(b,sim)
    // 바뀐 렌즈마다 [틱, 번호, 색]
    for(let i=0;i<shown.length;i+=3)if([0,1,2].some(k=>shown[i+k]!==colours.array[i+k])){
      shown.set(colours.array.subarray(i,i+3),i);changes.push(tick,i/3,...shown.subarray(i,i+3))
    }
    sim.step(.25);last=sim.position
  }
  const s=plan.service
  return {input:{line:plan.line,dir,track:(({service,...rest})=>rest)(course.track),plan:written(plan),
      opposing:s.opposing.map(calls),signal:s.signalTrains?.map(t=>({calls:calls(t.calls),reverse:t.reverse,express:!!t.express}))??null},
    output:{changes:Float32Array.from(changes),position:last}}
}
export default Object.fromEntries(trips.map(t=>[[t[0],t[1],typeof t[2]==='string'?t[2]:t[2].toFixed(2)].join(' '),()=>drive(t)]))
