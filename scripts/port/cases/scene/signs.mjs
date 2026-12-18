// 승강장 표지 한 벌. 역마다 signs()가 정한 이름과 그림의 그리기 명령을 낸다.
// 보통은 특수한 역이 있는 노선만, SIGNS=all이면 모든 노선의 양방향을 비교한다.
import {signs} from '../../../../src/scene/signs.ts'
import {trip,network} from '../../fixture.mjs'

const some=[['K1',0,1],['K1','구로',-1],['K1G',0,1],['K2','강남',1],['K2','시청',-1],['K3',0,1],['K3',-1,-1],['K4',0,1],['K5',0,1],['K5M',0,-1],['K6',0,1],
  ['K7',0,1],['K7',-1,-1],['K8',0,-1],['K9',0,1],['K9',-1,-1],['K9X',0,1],['K9X',-1,-1],['Ka',0,1],['Kc',0,-1],['Kc',0,1],['Kd',0,1],['Ke',0,1],['Ke',-1,-1],
  ['Kg',0,1],['Kh',0,1],['Kh',-1,-1],['Ko',0,1]]
const net=await network()
const routes=process.env.SIGNS==='all'?Object.keys(net).flatMap(k=>[[k,0,1],[k,-1,-1]]):some

const color=v=>Array.isArray(v)?v.map(color):v
function sheets(c,st){
  const kit={items:new Map(),sign(key,map,brightness){this.items.set(key,{map,brightness,side:2,alphaTest:0})},material(key){return this.items.get(key)},
    has(key){return this.items.has(key)},remove(){}}
  const jobs=[],{plaque,column,cityGlass,ads,wayfinding,nameFor,...labels}=signs(kit,c,st,net,jobs)
  for(const job of jobs)job()
  const names=Object.fromEntries(Object.entries(labels).filter(([,v])=>typeof v==='string'))
  const panel=p=>p&&{width:p.width,height:p.height,edge:p.edge??null,bands:p.bands??[],enamel:!!p.enamel,panels:p.panels??null}
  return {names:{...names,opposite:nameFor(true)},ads,wayfinding,korail:labels.korail,plaque:panel(plaque),column:panel(column),cityGlass,
    list:[...kit.items].map(([name,m])=>({name,width:m.map.image.width,height:m.map.image.height,brightness:m.brightness,side:m.side,alphaTest:m.alphaTest,
      ops:JSON.stringify(m.map.image.recorder.log.map(color))}))}
}
const cases=Object.fromEntries(routes.map(([route,from,dir])=>[route+' '+from+' '+dir,async()=>{
  const {course,input}=await trip(route,from,dir)
  return {input,output:course.stations.map(st=>sheets(course,st))}
}]))
// 시간표에 없는 역과 급행의 종착역은 안내의 행선지를 바꾼다.
cases.timed=async()=>{
  const {course,input}=await trip('K4',0,1),n=course.stations.length
  const calls=course.stations.slice(0,n-5).map(s=>s.i)
  course.track={...course.track,service:{times:Object.fromEntries(calls.map(i=>[i,[0,0]]))}}
  return {input:{...input,calls},output:course.stations.slice(n-8).map(st=>sheets(course,st))}
}
cases.network=()=>({input:Object.values(net),output:null})
export default cases
