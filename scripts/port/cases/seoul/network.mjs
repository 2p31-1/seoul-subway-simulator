// seoul/network.ts: 전체 노선과, 계통·방향·출발역·열차 종별마다 만들어지는 운행 구간.
import {available,readRuns} from '../../../../src/seoul/service.ts'
import {departure,routes} from '../../../../src/seoul/network.ts'
import {data,network} from '../../fixture.mjs'
const db=await data(),net=await network()
const numbers=rows=>Float64Array.from(rows.flat())
const line=l=>{
  if(l.home<0)throw Error(l.code+' 출발역 없음')
  return {names:[l.code,l.name,l.en,l.color,l.ink,l.operator,l.model,l.train.series,l.train.number],
    numbers:[l.max,l.accel,l.brake,l.home,l.length,l.train.count,l.train.length],
    stops:l.stops.map(s=>[s.name,s.en,s.code,s.transfers]),places:numbers(l.stops.map(s=>[s.d,s.x,s.y])),path:numbers(l.path)}
}
const track=t=>({path:numbers(t.path),zones:numbers(t.zones),profile:numbers(t.profile),water:numbers(t.water),ground:t.ground?numbers(t.ground):null,surface:numbers((t.surface??[]).flat()),field:numbers(t.field??[]),opposite:t.opposite,changeAt:t.changeAt,
  han:t.han?[t.han.north,t.han.south,t.han.yongsan,t.han.noryangjin,t.han.road]:null,
  rails:t.rails?numbers([[t.rails.from,t.rails.to],...t.rails.level]):null,
  sections:t.sections?numbers(t.sections.map(s=>[s.metres,...s.single??[-1,-1]])):null,
  stops:numbers(t.stops.map(s=>[s.d,s.i,s.side,s.src,s.platformLength??-1,s.width,s.ground,s.railZ??-1e9,s.platformDepth,s.parallel?1:0,s.absent?1:0,...s.reach??[-1,-1]])),
  labels:t.stops.map(s=>[s.level,s.layout,s.platform,s.siding,s.elevationSource])})
function make({key,index,dir,booking,vehicle}){
  const {plan,tracks}=departure(db,key,index,dir,booking,vehicle)
  return {line:line(plan.line),plan:[plan.start,plan.dir],stopIndices:plan.stopIndices,train:plan.train?[plan.train.number,plan.train.destination]:null,
    start:plan.service?.start,tracks:tracks[key].map(track)}
}
const lines=()=>({input:null,output:Object.values(net).map(line)})
function free(key){
  const n=net[key].stops.length,asked=[]
  // 순환선은 어느 역에서 떠나도 같은 선형이어야 하므로 모든 출발역을 본다.
  for(const dir of [1,-1])for(const index of key==='K2'?Array(n).keys():new Set([0,1,Math.floor(n*.45),n-2,n-1]))asked.push({key,index,dir,vehicle:['312025','5111','5001'][index%3]})
  return {input:asked,output:asked.map(make)}
}
async function booked(key,day){
  const runs=await readRuns(key,day),asked=[],picked=new Map()
  const shift=Number(key==='K9X'),jungnang=key==='Kc'?net.Kc.stops.findIndex(s=>s.code==='K119'):-1
  for(const run of runs){
    const [,type,own,dir,calls]=run
    if(own!==(key==='K9X'?'K9':key)||key==='K9X'&&type.startsWith('일반'))continue
    // 종별과 방향, 구로·중랑·오이도에 관한 조건이 다른 열차를 두 편씩 고른다.
    const passes=calls.some((c,j)=>j>0&&!c[1]&&c[0]===jungnang)
    const mark=[type,dir,passes,key==='K1'&&(calls[0][0]===44||calls.at(-1)[0]===44),key==='Kd'&&calls.length>50].join()
    const n=picked.get(mark)??0
    picked.set(mark,n+1)
    if(n!==0&&n!==9)continue
    let at=n?Math.floor(calls.length/3):0
    while(at&&!calls[at][1])at--
    if(calls[at][0]<shift||!calls[at][2])continue
    asked.push([{key,index:calls[at][0]-shift,dir,vehicle:undefined},{day,number:run[0],at},{run,at,day,runs}])
  }
  return {input:asked.map(([a,b])=>({...a,booking:b})),output:asked.map(([a,,booking])=>make({...a,booking}))}
}
export default {lines,...Object.fromEntries(Object.keys(routes).map(key=>[key,()=>free(key)])),
  ...Object.fromEntries(Object.keys(routes).filter(available).flatMap(key=>[0,1].map(day=>[key+' '+day,()=>booked(key,day)])))}
