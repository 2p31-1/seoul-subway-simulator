// 행선 안내판. 실제 시각표로 만든 운행에서 열차의 위치와 상태를 바꾸며 다시 그린 명령을 적는다.
// Rust 쪽은 scene/board.rs의 시험이고 scene/platform-screens도 함께 본다. 바뀐 것이 없어 다시 그리지 않으면 null이다.
import fs from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {StationBoard} from '../../../../src/scene/board.ts'
import {PlatformScreen} from '../../../../src/scene/platform-screens.ts'
import {isKorail} from '../../../../src/scene/koreanSigns.ts'
import {departure,routes} from '../../../../src/seoul/network.ts'
import {available,corridorRuns,departures} from '../../../../src/seoul/service.ts'
import {Course} from '../../../../src/course.ts'
import {Simulation} from '../../../../src/simulation.ts'
import {courseInput,data} from '../../fixture.mjs'

const folder=new URL('../../../../public/data/',import.meta.url)
const special=new Set(['126','132','133','222','201','556','757','K222','901','902','907','A05','A07'])
const phases=['open','closing','closed','stopped','opening','open']
const sheet=()=>{const c=document.createElement('canvas');c.width=1280;c.height=360;return c}
const ops=c=>JSON.stringify(c.recorder.log)

// 역마다 열차를 노선 처음부터 끝까지 옮긴다. 상태 번호 k가 쪽, 문 상태, 시각을 함께 바꾼다.
function drive(sim,st){
  const c=sim.course,S=c.stations,before=S[Math.max(0,st.index-1)],early=S[Math.max(0,st.index-3)]
  const out=[],n=st.index,mix=(a,b,t)=>a+(b-a)*t
  const at=(position,current,target,phase)=>out.push({position,current,target,phase})
  if(n){
    at(early.d,early.index,Math.min(early.index+1,S.length-1),'open')
    at(mix(early.d,before.d,.4),early.index,Math.min(early.index+1,n),'driving')
    at(before.d,before.index,n,'closed')
    for(const t of [.07,.31,.52])at(mix(before.d,st.d,t),before.index,n,'driving')
    // 접근 안내가 켜지는 거리의 양쪽. 이 역에 서지 않는 열차도 넣는다.
    for(const m of [230.1,229.9])for(const to of [n,Math.min(n+1,S.length-1)])at(st.d-c.halfTrain-m,before.index,to,'driving')
    at(st.d-90,before.index,n,'driving');at(st.d-.1,before.index,Math.min(n+1,S.length-1),'driving')
    at(st.d+3,before.index,n,'missed')
  }
  for(const p of phases)at(st.d+.2,n,Math.min(n+1,S.length-1),p)
  if(n<S.length-1){
    at(st.d+60,n,n+1,'driving');at(st.d+c.halfTrain-.1,n-1>=0?n-1:n,n+1,'driving');at(st.d+c.halfTrain+.1,n-1>=0?n-1:n,n+1,'driving')
    at(S[n+1].d,n+1,Math.min(n+2,S.length-1),'open')
  }
  return out
}
const run=(key,dir,timed,environment)=>async()=>{
  const db=await data(),n=db[key==='K9X'?'K9':key].stops.length,day=1
  const index=dir>0?0:n-1-Number(key==='K9X')
  let booking,file=null,from=index
  if(timed){
    file='service/'+key.slice(0,2)+'-'+day+'.bin'
    const runs=corridorRuns(JSON.parse(gunzipSync(fs.readFileSync(new URL(file,folder)))),key)
    for(let i=index;i>=0&&i<n&&!booking;i+=dir){
      const list=departures(runs,key,i,dir,day)
      if(list.length){booking=list[Math.floor(list.length*.55)];from=i}
    }
    if(!booking)return {input:null,output:null}
  }
  const {plan,tracks}=departure(db,key,from,dir,booking,'312025')
  const course=new Course(plan.line,plan.dir,tracks),sim=new Simulation(course,plan,'ride')
  sim.environmentStart=environment
  const chosen=course.stations.filter(st=>special.has(st.stop.code)||st.index%9===0||st.index===sim.final.index||st.index===sim.final.index-1)
  const input=[],output=[]
  for(const st of chosen){
    const korail=isKorail(course.line,st.stop.code,st.outside),board=new StationBoard(course,st,korail),first=sheet(),states=[],drawn=[]
    board.paint(first.getContext('2d'))
    const times=plan.service?.times[st.i],base=plan.service?.start??0
    drive(sim,st).forEach((s,k)=>{
      // 쪽은 여덟 상태마다 한 바퀴 돌고, 시각은 이 역의 도착 시각 앞뒤를 지난다. 열한째마다 앞과 같은 상태를 되풀이한다.
      for(const page of [k%8,(k*3+1)%8,(k*3+1)%8]){
        const near=times?Math.max(0,Math.floor((times[1]||times[2])-base-700+k*61)):1300+k*61
        const elapsed=Math.floor(near/48)*48+page*6+2.25
        Object.assign(sim,{elapsed,position:s.position,phase:s.phase,current:course.stations[s.current],target:course.stations[s.target]})
        const texture={image:sheet(),needsUpdate:false}
        board.update(sim,{has:()=>true,material:()=>({map:texture})},'')
        states.push({...s,elapsed,stopped:sim.stopped,time:sim.serviceTime})
        drawn.push(texture.needsUpdate?ops(texture.image):null)
      }
    })
    input.push({index:st.index,korail,states});output.push({first:ops(first),drawn})
  }
  const s=plan.service,service=s&&{start:s.start,times:Object.entries(s.times).map(([i,c])=>[+i,...c.slice(0,3)]),opposing:s.opposing,
    signalTrains:s.signalTrains.map(t=>({calls:t.calls,reverse:t.reverse,express:t.express})),runs:!!s.runs}
  return {input:{...courseInput({line:course.line,dir:course.dir,track:{...course.track,service:undefined}}),key,file,environment,
    calls:sim.calls.map(v=>v.index),final:sim.final.index,train:plan.train?[plan.train.number,plan.train.type]:null,service:service??null,boards:input},output}
}
const cases={}
// 보통은 화면 종류마다 한두 노선을, BOARD=all이면 모든 노선을, BOARD=K2,K9면 고른 노선을 본다.
const only=(process.env.BOARD??'K1,K2,K5M,K7,K9X,Ka,Kc,Kd,Ke,Kn').split(',')
Object.keys(routes).forEach((key,i)=>{
  if(only[0]!=='all'&&!only.includes(key))return
  for(const dir of [1,-1]){
    if(available(key))cases[key+' '+dir+' 시각표']=run(key,dir,true,i%3?1782000000000+i*86400000:0)
    if(dir>0||!available(key))cases[key+' '+dir+' 자유']=run(key,dir,false,1767225600000+i*31*86400000)
  }
})
// 게임이 아직 만들지 않는 조합까지 화면 하나하나를 그린다.
cases.screens=async()=>{
  const list=[],output=[],routesUsed=['K1','K2','K3','K5','K7','K8','K9','Ka','Kb','Kc','Kd','Ke','Kf','Kh','Kn']
  const db=await data(),courses={}
  for(const key of routesUsed)for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,key,dir>0?0:db[key].stops.length-1,dir,undefined,'312025')
    const course=new Course(plan.line,plan.dir,tracks);courses[key+dir]=courseInput(course)
    for(const st of course.stations){
      if(!special.has(st.stop.code)&&st.index%9!==3)continue
      for(let k=0;k<12;k++){
        const korail=k===11?!isKorail(course.line,st.stop.code,st.outside):isKorail(course.line,st.stop.code,st.outside)
        const stop=course.stations[(st.index+2)%course.stations.length].stop,en=k%2===1
        const d={page:k%8,dest:en?'For '+stop.en:stop.name+(k%4?'행':' 방면'),status:en?'Train approaching':['전역 출발','열차가 들어오고 있습니다','열차 정차 중'][k%3],
          marker:k%5?st.index-k*.375:undefined,type:k%4===3?(en?'Exp.':'급행'):en?'Local':'일반',express:k%4===3,now:`${String(k*2+1).padStart(2,'0')}:07`,
          second:k%3?(en?'For '+stop.en:stop.name+'행'):'',due:k%3?'12:34':'',minutes:k%2?k:0,nextMinutes:k%3?k+4:0,arriving:k%6===4,here:k%6===5,previous:k%4===2,
          next:k%5===3?stop:undefined,number:k%2?'K'+(600+k):'급행',otherTrain:k%4>1?{where:en?'For '+stop.en:stop.name+'행',due:k%4===2?0:k,express:k%3===0}:undefined,
          following:k%3===2?{stop,dwell:k%2===0,marker:st.index-1.5}:undefined,date:k%3?new Date(1709164800000+k*86400000*37):undefined,
          first:k%2===0?{name:stop.name+'행',time:'05:31'}:undefined,last:k%2===0?{name:stop.name+'행',time:'24:17'}:undefined}
        const c=sheet();new PlatformScreen(course,st,korail).draw(c.getContext('2d'),d)
        list.push({course:key+dir,index:st.index,korail,display:{...d,date:d.date?.getTime()??null}});output.push(ops(c))
      }
    }
  }
  return {input:{courses,list},output}
}
export default cases
