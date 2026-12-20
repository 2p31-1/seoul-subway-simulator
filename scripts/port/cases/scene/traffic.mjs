// scene/traffic.ts: 운행하는 동안 마주 오는 열차와 앞지르는 급행의 차량 자세, 문, 전조등.
import {Scene} from 'three'
import {Course} from '../../../../src/course.ts'
import {Traffic,freeTimetable} from '../../../../src/scene/traffic.ts'
import {departure,routes} from '../../../../src/seoul/network.ts'
import {available,readRuns} from '../../../../src/seoul/service.ts'
import {data,network} from '../../fixture.mjs'
const db=await data(),net=await network()
/** makeTrain이 만든 편성에 넘어가는 값을 붙잡는다. */
function watch(train){
  if(!train)return
  const update=train.update
  train.update=function(...args){train.seen=args;return update.apply(this,args)}
}
function shown(train){
  if(!train)return null
  const cars=train.cars.flatMap((car,i)=>car.visible?[i,...car.position.toArray(),car.rotation.x,car.rotation.y,car.rotation.z]:[])
  // 추월 편성은 칸이 모두 범위 밖이어도 웹이 움직인다. 그 틱도 비교한다.
  if(!train.seen){if(cars.length)throw Error('움직이지 않은 편성이 보임');return null}
  const [speed,,left,right,,name,standing,limit]=train.seen
  return {cars:Float64Array.from(cars),motion:[speed,left,right,standing,limit],station:name}
}
function watched(c,start,ticks,timetable,clock){
  const traffic=new Traffic(new Scene(),c,start,[],0,timetable)
  watch(traffic.other)
  // 앞지르는 편성은 처음 필요할 때 생기므로 생기는 순간 붙잡는다.
  let passing
  Object.defineProperty(traffic,'passing',{get:()=>passing,set:t=>{watch(t);passing=t}})
  const output=ticks.map(([d,elapsed])=>{
    for(const train of [traffic.other,passing])if(train)train.seen=undefined
    traffic.update(d,elapsed,clock===undefined?undefined:clock+elapsed)
    const b=traffic.light,lit=b.intensity>0
    return {other:shown(traffic.other),passing:shown(passing),distance:traffic.distance,
      light:lit?[...b.position.toArray(),...b.target.position.toArray(),b.intensity]:null}
  })
  traffic.dispose()
  return output
}
// 시각표 없이: 멈춤, 주행, 배속, 시간 정지를 섞는다.
function free(key){
  const n=net[key].stops.length,asked=[],output=[]
  for(const [dir,at] of [[1,0],[-1,n-1],[1,Math.floor(n*.5)],[-1,Math.floor(n*.5)]]){
    const {plan,tracks}=departure(db,key,at,dir),c=new Course(plan.line,dir,tracks)
    const start=c.stations[Math.min(1,c.stations.length-1)].d,ticks=[]
    let d=start,elapsed=0
    for(let k=0;k<260;k++){
      const dt=k%29===0?0:k%7?.5:k%5?6.3:20.05
      elapsed+=dt;d=Math.min(c.length-1,d+(k%60<12?0:19.4*dt))
      ticks.push([d,elapsed])
    }
    asked.push({key,index:at,dir,start,ticks:Float64Array.from(ticks.flat())});output.push(watched(c,start,ticks))
  }
  return {input:asked,output}
}
// 시각표 없이 고른 운행도 그날 시각표의 맞은편 열차를 만난다. 평일 아침과
// 휴일 낮, 그리고 03시를 넘기는 밤.
const clocks=[Date.UTC(2026,11,20,23,0,.25)/1000,Date.UTC(2026,11,26,4,12)/1000,Date.UTC(2026,11,21,17,40)/1000]
async function clocked(key){
  const n=net[key].stops.length,asked=[],output=[]
  for(const [k,[dir,at]] of [[1,0],[-1,n-1],[1,Math.floor(n*.5)]].entries()){
    const {plan,tracks}=departure(db,key,at,dir),c=new Course(plan.line,dir,tracks)
    const timetable=await freeTimetable({plan,course:c},net),clock=clocks[k]
    const start=c.stations[Math.min(1,c.stations.length-1)].d,ticks=[]
    let d=start,elapsed=0
    for(let i=0;i<400;i++){
      const dt=i%29===0?0:i%7?.5:i%5?6.3:20.05
      elapsed+=dt;d=Math.min(c.length-1,d+(i%60<12?0:19.4*dt))
      ticks.push([d,elapsed])
    }
    asked.push({key,index:at,dir,start,clock,ticks:Float64Array.from(ticks.flat())})
    output.push(watched(c,start,ticks,timetable,clock))
  }
  return {input:asked,output}
}
// 시각표대로: 자기 열차의 시각표 위에서 처음부터 끝까지 달린다.
async function booked(key,day){
  const runs=await readRuns(key,day),shift=Number(key==='K9X'),asked=[],output=[],picked=new Map()
  const rows=runs.filter(([,type,own,,calls])=>own===(key==='K9X'?'K9':key)&&!(shift&&type.startsWith('일반'))&&calls.length>2)
  for(const run of rows){
    const [number,type,,dir,calls]=run,passes=calls.some(c=>c.length>3),mark=[type,dir,passes].join()
    const total=rows.filter(r=>r[1]===type&&r[3]===dir&&r[4].some(c=>c.length>3)===passes).length
    const k=picked.get(mark)??0
    picked.set(mark,k+1)
    if(k!==Math.floor(total*.4))continue
    const at=calls.findIndex(c=>c[2]&&c[0]>=shift)
    if(at<0)continue
    const index=calls[at][0]-shift,{plan,tracks}=departure(db,key,index,dir,{run,at,day,runs})
    const c=new Course(plan.line,dir,tracks),service=c.track.service
    const own=c.stations.flatMap(s=>{const t=service.times[s.i];return t?[[s.d,t[1]||t[2],t[2]||t[1]]]:[]})
    const end=own.at(-1)[1]-service.start,start=own[0][0],step=Math.max(2.35,end/1400),ticks=[]
    for(let t=0;t<=end;t+=step){
      const row=own.findIndex(([,arr])=>service.start+t<arr)
      let d=own.at(-1)[0]
      if(row===0)d=start
      else if(row>0){
        const [from,,leave]=own[row-1],[to,arrive]=own[row]
        d=service.start+t<=leave?from:from+(to-from)*(service.start+t-leave)/(arrive-leave)
      }
      ticks.push([d,t])
    }
    asked.push({key,index,dir,start,booking:{day,number,at},ticks:Float64Array.from(ticks.flat())})
    output.push(watched(c,start,ticks))
  }
  return {input:asked,output}
}
export default {...Object.fromEntries(Object.keys(routes).map(key=>[key,()=>free(key)])),
  ...Object.fromEntries(Object.keys(routes).filter(available).map(key=>[key+' clock',()=>clocked(key)])),
  ...Object.fromEntries(Object.keys(routes).filter(available).flatMap(key=>[0,1].map(day=>[key+' '+day,()=>booked(key,day)])))}
