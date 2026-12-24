import type {Course,Platform} from '../course.ts'
import type {Simulation} from '../simulation.ts'
import type {Surfaces} from './materials.ts'
import type {Call} from '../seoul/service.ts'
import type {Stop} from '../lines.ts'
import {PlatformScreen} from './platform-screens.ts'

type Ctx=CanvasRenderingContext2D
const clock=(seconds:number)=>new Date(seconds*1000).toISOString().slice(11,16)
// Hanam Pungsan prints late departures as 24:xx. Samsan Gymnasium
// shows 00:xx on the same page. Both live clocks still roll over.
function departureTime(code:string,seconds:number){
  const value=clock(seconds)
  return code.startsWith('K5')&&seconds>=86400?Math.floor(seconds/3600)+value.slice(2):value
}
type Arrival={at:number,ko:string,en:string,history?:Call[]}
type Timetable={rows:Arrival[],circle:boolean,first?:Arrival,last?:Arrival}

// A train routed over the express tracks can still stop at every station.
const rapid=(type='')=>!type.startsWith('일반')&&/급행|특급/.test(type)

// Use the raw timetable index at this platform. The playable Line 2 course
// starts at the selected station and repeats it at the other end of the lap.
function timetable(course:Course,st:Platform,sim:Simulation){
  const service=sim.plan.service,own=service?.times[st.i]
  const table:Timetable={rows:[],circle:false}
  if(!own||!service?.runs)return table
  const loop=course.line.code==='K2'?course.stations.length-1:0
  for(const [id,type,key,dir,calls] of service.runs){
    if(dir!==course.dir)continue
    const [end,,departure]=calls.at(-1)!
    const fullLap=!!loop&&end===calls[0][0]
    const player=id===sim.plan.train?.number
    if(player)table.circle=fullLap
    for(const [index,[i,arrival,leave]] of calls.entries()){
      if(i!==own[0]||!arrival&&index!==0)continue
      // The other Line 5 branch is clipped at Gangdong. Only the
      // direction beyond the junction is known, not the terminal.
      let ko:string,en:string
      if(key!==course.line.code&&departure&&end===38&&key.startsWith('K5')){
        const macheon=key==='K5M'
        ko=macheon?'둔촌동 방면':'길동 방면'
        en=macheon?'Toward Dunchon-dong':'Toward Gil-dong'
      }else{
        const continuing=fullLap&&i!==end
        const to=continuing?course.stations[(st.index+1)%loop].stop:
          loop?course.stations[(st.index+dir*(end-i)+loop)%loop].stop:course.line.stops[end]
        if(!to)continue
        ko=(rapid(type)?'급행 ':'')+to.name+(continuing?' 방면':'행')
        en=(rapid(type)?'Exp. ':'')+(continuing?'Toward ':'For ')+to.en
      }
      // A pass and a train finishing here are not first/last departures.
      if(leave){
        if(!table.first||leave<table.first.at)table.first={at:leave,ko,en}
        if(!table.last||leave>table.last.at)table.last={at:leave,ko,en}
      }
      if(!player&&arrival>(own[2]||own[1])){
        const history=loop?calls.slice(Math.max(0,index-3),index+1):undefined
        table.rows.push({at:arrival,ko,en,history})
      }
    }
  }
  table.rows.sort((a,b)=>a.at-b.at)
  return table
}

// A Line 2 run has one call per station, but its raw index can wrap at
// City Hall or be unrelated to the starting index of a playable lap.
function follow(course:Course,st:Platform,history:Call[]|undefined,now:number){
  if(!history)return
  const n=course.stations.length-1
  for(let i=0;i<history.length-1;i++){
    const [id,a,b]=history[i], [next,arr]=history[i+1]
    if(now<(a||b)||now>=arr||!b||arr<=b||(id+course.dir-next)%n!==0)continue
    const at=st.index-(history.length-1-i)
    const stop=course.stations[(at+n)%n]?.stop
    if(stop)return {stop,dwell:now<=b,marker:at+Math.round(8*Math.max(0,now-b)/(arr-b))/8}
  }
}

// The game retains chainages, rather than the full timetable, on AREX and
// Lines 1 and 9. Use only genuine calls in the requested direction here.
function services(course:Course,st:Platform,sim:Simulation){
  const rows:{at:number,leave:number,stop:Stop,express?:boolean}[]=[]
  const service=sim.plan.service
  if(!service)return rows
  const airport=course.line.code==='Ke'
  const own=service.times[st.i]
  const after=own&&(own[2]||own[1])
  const add=(calls:Call[],express?:boolean)=>{
    const here=calls.find(([d,at])=>d===st.d&&at>0)
    if(!here||!airport&&(!after||here[1]<=after))return
    const [end,,departure]=calls.at(-1)!
    // K9X clips a local train's final leg to Gaehwa. A call with a
    // departure is not its destination, even if it ends this slice.
    if(departure)return
    const stop=course.stations.find(s=>s.d===end)
    if(stop)rows.push({at:here[1],leave:here[2]||here[1],stop:stop.stop,express})
  }
  if(airport)for(const calls of service.opposing??[])add(calls)
  else for(const run of service.signalTrains??[])if(!run.reverse){
    // Signal routing tracks the rail pair. A Gyeongwon express on
    // local tracks still skips stops, unlike a local on express tracks.
    const skips=run.calls.some(([,arrival],i)=>i>0&&!arrival)
    add(run.calls,course.line.code.startsWith('K1')?skips:run.express)
  }
  return rows.sort((a,b)=>a.at-b.at)
}

export class StationBoard {
  private last=''
  private course:Course
  private st:Platform
  private screen:PlatformScreen
  private nearby?:ReturnType<typeof services>
  private metro:boolean
  private schedule?:ReturnType<typeof timetable>
  constructor(course:Course,st:Platform,korail:boolean){
    this.course=course
    this.st=st
    this.screen=new PlatformScreen(course,st,korail)
    this.metro=!korail&&/^K[1-8]/.test(course.line.code)
  }
  paint(p:Ctx){
    this.last=''
    this.screen.draw(p,{page:0,dest:'열차 운행 안내',status:'잠시만 기다려 주십시오'})
  }
  update(sim:Simulation,kit:Surfaces,key:string){
    if(!kit.has(key))return
    const page=Math.floor(sim.elapsed/6)%8,en=page%2===1
    const {course,st}=this
    const delta=st.d-sim.position
    const here=sim.current.index===st.index&&sim.stopped
    const pass=!sim.calls.some(v=>v.index===st.index)
    const entering=sim.target.index===st.index&&!sim.stopped
    const arriving=(delta>0||entering)&&delta<course.halfTrain+230
    const eta=sim.plan.service?.times[st.i]?.[1]
    const minutes=eta?Math.ceil((eta-sim.serviceTime)/60):0
    const departed=!here&&!entering&&delta<=(pass?-course.halfTrain:0)
    const tr=(ko:string,english:string)=>en?english:ko
    const status=here?(sim.current.index===sim.final.index?tr('종착 열차입니다','Last stop'):
      sim.phase==='closing'?tr('출입문 닫힙니다','Doors closing'):
      sim.phase==='closed'?tr('출입문 닫힘','Doors closed'):
      sim.phase==='stopped'?tr('열차가 도착했습니다','Train arrived'):
      sim.phase==='opening'?tr('출입문 열립니다','Doors opening'):tr('열차 정차 중','Now boarding')):
      departed?(pass?tr('통과했습니다','Train passed'):tr('열차가 출발했습니다','Train departed')):
      pass?tr('통과 열차입니다','Non-stop train'):
      arriving?tr('열차가 들어오고 있습니다','Train approaching'):
      !this.metro&&minutes>0?tr(minutes+'분 후 도착 예정','Arrives in '+minutes+' min'):
      sim.stopped?tr(sim.current.stop.name+' 정차 중','At '+sim.current.stop.en):
      this.metro&&sim.current.index===st.index-1?tr('전역 출발','Left previous station'):
      tr(sim.current.stop.name+' 출발','Left '+sim.current.stop.en)
    if(this.metro&&sim.plan.service?.runs)this.schedule??=timetable(course,st,sim)
    const loop=course.line.code==='K2'&&(this.schedule?.circle||sim.calls[0].stop.name===sim.destination)
    const nextStop=loop&&st.index<sim.final.index&&course.stations[st.index+1].stop
    const dest=nextStop?tr(nextStop.name+' 방면','Toward '+nextStop.en):
      tr(sim.destination+'행','For '+sim.final.stop.en)
    const from=course.before(sim.position),to=course.stations[from.index+1]
    const fraction=to?(sim.position-from.d)/(to.d-from.d):0
    const marker=departed?undefined:here?st.index:from.index+Math.round(8*fraction)/8
    const kind=sim.plan.train?.type
    const express=rapid(kind)||course.line.code.endsWith('X')
    const type=kind==='직통'?tr('직통','Express'):kind?.includes('특급')?tr('특급','Rapid'):
      express?tr('급행','Exp.'):tr('일반','Local')
    const local=(sim.environmentStart||0)/1000+9*3600+sim.elapsed
    const now=clock(sim.plan.service?sim.serviceTime:local)
    // The following service is scheduled, not observed. Never extrapolate
    // another train from the player's speed or a nominal headway.
    const next=this.schedule?.rows.find(r=>r.at>sim.serviceTime)
    const second=next&&!arriving&&!pass?tr(next.ko,next.en):''
    const due=second&&next?clock(next.at):''
    const nextMinutes=second&&next?Math.ceil((next.at-sim.serviceTime)/60):0
    const rem=!here&&!departed&&!pass&&!arriving&&minutes>0?minutes:0
    const following=second?follow(course,st,next?.history,sim.serviceTime):undefined
    const airport=course.line.code==='Ke'
    if((airport||this.screen.style==='nine'||this.screen.style==='cityHall')&&sim.plan.service){
      this.nearby??=services(course,st,sim)
    }
    const other=pass&&!airport?undefined:
      this.nearby?.find(row=>(airport?row.leave>=sim.serviceTime:row.at>sim.serviceTime))
    const otherMinutes=other?Math.max(0,Math.ceil((other.at-sim.serviceTime)/60)):0
    const previous=!pass&&!arriving&&!sim.stopped&&sim.current.index===st.index-1&&delta>0
    const state=[page,dest,status,marker,type,now,second,due,rem,nextMinutes,other?.at,otherMinutes,
      following?.marker,following?.dwell,previous].join('|')
    if(this.last===state)return
    const texture=kit.material(key).map
    if(!texture)return
    const p=(texture.image as HTMLCanvasElement).getContext('2d')!
    const {first,last}=pass?{}:this.schedule??{}
    const nextCall=here?sim.calls.find(v=>v.index>st.index)?.stop:undefined
    const otherTrain=other?{where:tr(other.stop.name+'행','For '+other.stop.en),
      due:otherMinutes,express:other.express}:undefined
    this.screen.draw(p,{page,dest,status,marker,type,express,now,second,due,minutes:rem,
      nextMinutes,arriving:arriving&&!here&&!pass,here,next:nextCall,otherTrain,following,previous,
      date:sim.environmentStart?new Date(local*1000):undefined,
      number:sim.plan.train?.number,
      first:first&&{name:tr(first.ko,first.en),time:departureTime(course.line.code,first.at)},
      last:last&&last.at!==first?.at?{name:tr(last.ko,last.en),time:departureTime(course.line.code,last.at)}:undefined})
    this.last=state
    texture.needsUpdate=true
  }
}

/** Indicator above the platform of the other track. It shows only trains
 * booked against the player's direction, never the player's own train. */
export class FarBoard {
  private last=''
  private st:Platform
  private stations:Platform[]
  private screen:PlatformScreen
  private source?:Call[][]
  private rows:Call[][]=[]
  constructor(course:Course,st:Platform,korail:boolean){
    const n=course.stations.length-1
    this.st=st
    this.stations=course.stations.map((_,i)=>({...course.stations[n-i],index:i}))
    const mirror={line:course.line,dir:-course.dir,stations:this.stations} as unknown as Course
    this.screen=new PlatformScreen(mirror,this.stations[n-st.index],korail)
  }
  private idle(){
    const end=this.stations.at(-1)!.stop
    return {ko:end.name+'행',en:'For '+end.en}
  }
  paint(p:Ctx){
    this.last=''
    this.screen.draw(p,{page:0,dest:this.idle().ko,status:'잠시만 기다려 주십시오'})
  }
  update(sim:Simulation,kit:Surfaces,key:string){
    if(!kit.has(key))return
    const {st,stations}=this,now=sim.serviceTime,service=sim.plan.service
    const call=(run:Call[])=>run.find(([d,at])=>d===st.d&&at>0)
    if(service&&this.source!==service.opposing){
      this.source=service.opposing
      this.rows=service.opposing.filter(call).sort((a,b)=>call(a)![1]-call(b)![1])
    }
    const run=service&&this.rows.find(r=>{const [,at,leave]=call(r)!;return (leave||at+30)>=now})
    const page=Math.floor(sim.elapsed/6)%8,en=page%2===1
    const tr=(ko:string,english:string)=>en?english:ko
    const stop=(d:number)=>stations.find(s=>s.d===d)
    let dest=tr(this.idle().ko,this.idle().en),status=tr('잠시만 기다려 주십시오','Please wait')
    let here=false,arriving=false,minutes=0,next:Stop|undefined,marker:number|undefined
    if(run){
      const own=call(run)!,end=stop(run.at(-1)![0])
      if(end)dest=tr(end.stop.name+'행','For '+end.stop.en)
      here=now>=own[1];arriving=!here&&own[1]-now<20
      minutes=here||arriving?0:Math.ceil((own[1]-now)/60)
      const after=run.slice(run.indexOf(own)+1).find(([,at])=>at>0)
      if(here&&after)next=stop(after[0])?.stop
      status=here?(after?tr('열차 정차 중','Now boarding'):tr('종착 열차입니다','Last stop')):
        arriving?tr('열차가 들어오고 있습니다','Train approaching'):
        tr(minutes+'분 후 도착 예정','Arrives in '+minutes+' min')
      const calls=run.filter(([,at,leave])=>at||leave)
      const i=calls.findLastIndex(([,at,leave])=>(at||leave)<=now)
      const from=i<0?undefined:stop(calls[i][0]),to=calls[i+1]&&stop(calls[i+1][0])
      if(from){
        const leave=calls[i][2]||calls[i][1],due=calls[i+1]?.[1]
        const f=to&&due>leave?Math.min(1,Math.max(0,(now-leave)/(due-leave))):0
        marker=from.index+Math.round(8*f*((to?.index??from.index)-from.index))/8
      }
    }
    const local=(sim.environmentStart||0)/1000+9*3600+sim.elapsed
    const time=clock(service?now:local)
    const state=[page,dest,status,marker,time,next?.name].join('|')
    if(this.last===state)return
    const texture=kit.material(key).map
    if(!texture)return
    this.screen.draw((texture.image as HTMLCanvasElement).getContext('2d')!,{page,dest,status,marker,
      type:tr('일반','Local'),now:time,minutes,arriving,here,next,
      date:sim.environmentStart?new Date(local*1000):undefined})
    this.last=state
    texture.needsUpdate=true
  }
}
