// 승강장 표지 한 벌. 역마다 signs()가 정한 이름과 그림의 그리기 명령을 낸다.
// 보통은 전용 표지가 있는 역과 여섯 역마다 하나, SIGNS=all이면 모든 노선의 양방향 전 역을 비교한다.
import {signs} from '../../../../src/scene/signs.ts'
import {trip,network} from '../../fixture.mjs'

const some=[['K1',0,1],['Ki',0,1],['Ki',-1,-1],['K1','구로',-1],['K1G',0,1],['K1S','금정',1],['K1D','금정',-1],['K2','강남',1],['K2','시청',-1],['K3',0,1],['K3',-1,-1],['K4',0,1],['K5',0,1],['K5M',0,-1],['K6',0,1],
  ['K7',0,1],['K7',-1,-1],['K8',0,-1],['K9',0,1],['K9',-1,-1],['K9X',0,1],['K9X',-1,-1],['Ka',0,1],['Kc',0,-1],['Kc',0,1],['Kd',0,1],['Ke',0,1],['Ke',-1,-1],
  ['Kb',0,1],['Kg',0,1],['Kh',0,1],['Kh',-1,-1],['Kj',0,1],['Kj',-1,-1],['Kk',0,1],['Kk',-1,-1],['Kl',0,1],['Kl',-1,-1],['Ko',0,1]]
const net=await network()
const routes=process.env.SIGNS==='all'?Object.keys(net).flatMap(k=>[[k,0,1],[k,-1,-1]]):some

const all=process.env.SIGNS==='all'
// 코드에 이름이 나오는 역: 전용 명판, 기둥, 문 위 안내, 출입구.
const special=new Set(('133 135 136 141 142 P149 P142 P144-1 119 129 201 208 211 212 216 219 221 222 232 237 321 335 443 523 526 540 548 614 618 628 728 729 751 '+
  '804 810 811 821 901 902 905 907 910 915 920 925 926 929 931 933 938 I120 K110 K114 K210 K245 K272 K314 K418 K420 X106 D07 '+
  'I112 I116 I129 I132 I138 648 124 126 127 128 130 132 K311 K312 K313 K315 554 '+
  'A01 A02 A03 A05 A07 A08 A10 A11').split(' '))
const color=v=>Array.isArray(v)?v.map(color):v
function sheets(c,st){
  const kit={items:new Map(),sign(key,map,brightness){this.items.set(key,{map,brightness,side:2,alphaTest:0})},material(key){return this.items.get(key)},
    has(key){return this.items.has(key)},remove(){}}
  const jobs=[],{plaque,column,cityGlass,ads,wayfinding,nameFor,...labels}=signs(kit,c,st,net,jobs)
  for(const job of jobs)job()
  const names=Object.fromEntries(Object.entries(labels).filter(([,v])=>typeof v==='string'))
  const panel=p=>p&&{width:p.width,height:p.height,edge:p.edge??null,bands:p.bands??[],enamel:!!p.enamel,panels:p.panels??null,stripe:p.stripe??null}
  return {names:{...names,opposite:nameFor(true),inner:nameFor(false,true),innerOpposite:nameFor(true,true)},ads,wayfinding,korail:labels.korail,flushHeader:!!labels.flushHeader,plaque:panel(plaque),column:panel(column),cityGlass,
    list:[...kit.items].map(([name,m])=>({name,width:m.map.image.width,height:m.map.image.height,brightness:m.brightness,side:m.side,alphaTest:m.alphaTest,clear:!!m.transparent&&m.depthWrite===false,
      ops:JSON.stringify(m.map.image.recorder.log.map(color))}))}
}
const cases=Object.fromEntries(routes.map(([route,from,dir])=>[route+' '+from+' '+dir,async()=>{
  const {course,input}=await trip(route,from,dir)
  const chosen=course.stations.filter(st=>all||special.has(st.stop.code)||st.index%6===0||st.index===course.stations.length-1)
  return {input:{...input,chosen:chosen.map(st=>st.index)},output:chosen.map(st=>sheets(course,st))}
}]))
// 시간표에 없는 역과 급행의 종착역은 안내의 행선지를 바꾼다.
cases.timed=async()=>{
  const {course,input}=await trip('K4',0,1),n=course.stations.length
  const calls=course.stations.slice(0,n-5).map(s=>s.i)
  course.track={...course.track,service:{times:Object.fromEntries(calls.map(i=>[i,[0,0]]))}}
  const chosen=course.stations.slice(n-8)
  return {input:{...input,calls,chosen:chosen.map(st=>st.index)},output:chosen.map(st=>sheets(course,st))}
}
cases.network=()=>({input:Object.values(net),output:null})
export default cases
