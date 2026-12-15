import type {Course,Platform} from '../course.ts'
import type {Simulation} from '../simulation.ts'
import type {Surfaces} from './materials.ts'
import {campaign,label,rect,strip} from '../train/lcd.ts'

type Ctx=CanvasRenderingContext2D
const yellow='#ffea5e',white='#f7f9ff',dark='#080b13'
const clock=(seconds:number)=>new Date(seconds*1000).toISOString().slice(11,16)
type Arrival={at:number,ko:string,en:string}
type Display={page:number,dest:string,status:string,marker:number,type?:string,express?:boolean,now?:string,second?:string,due?:string}

// Use the raw timetable index at this platform. The playable Line 2 course
// starts at the selected station and repeats it at the other end of the lap.
function timetable(course:Course,st:Platform,sim:Simulation){
  const service=sim.plan.service,own=service?.times[st.i]
  const rows:Arrival[]=[]
  let circle=false
  if(!own||!service?.runs)return {rows,circle}
  const loop=course.line.code==='K2'?course.stations.length-1:0
  for(const [id,type,key,dir,calls] of service.runs){
    if(dir!==course.dir)continue
    const [end,,departure]=calls.at(-1)!
    const fullLap=!!loop&&end===calls[0][0]
    if(id===sim.plan.train?.number){
      // The player may board a circular service part way through its lap.
      circle=fullLap
      continue
    }
    for(const [i,arrival] of calls){
      if(i!==own[0]||arrival<=(own[2]||own[1]))continue
      // The other Line 5 branch is clipped at Gangdong. Only the
      // direction beyond the junction is known, not the terminal.
      if(key!==course.line.code&&departure&&end===38&&key.startsWith('K5')){
        const macheon=key==='K5M'
        rows.push({at:arrival,ko:macheon?'둔촌동 방면':'길동 방면',en:macheon?'Toward Dunchon-dong':'Toward Gil-dong'})
        continue
      }
      const continuing=fullLap&&i!==end
      const to=continuing?course.stations[(st.index+1)%loop].stop:
        loop?course.stations[(st.index+dir*(end-i)+loop)%loop].stop:course.line.stops[end]
      const express=type.includes('급행')
      rows.push({at:arrival,ko:(express?'급행 ':'')+to.name+(continuing?' 방면':'행'),
        en:(express?'Exp. ':'')+(continuing?'Toward ':'For ')+to.en})
    }
  }
  rows.sort((a,b)=>a.at-b.at)
  return {rows,circle}
}

// Paired LCDs. Seoul Metro's newer screens show the approaching train's
// location above a fixed map ending at this platform. Line 2 reference
// https://www.youtube.com/watch?v=JyC70rPgBvA
export class StationBoard {
  private last=''
  private stops
  private course:Course
  private st:Platform
  private korail:boolean
  private metro:boolean
  private schedule?:ReturnType<typeof timetable>
  constructor(course:Course,st:Platform,korail:boolean){
    this.course=course
    this.st=st
    this.korail=korail
    this.metro=!korail&&/^K[2-8]/.test(course.line.code)
    this.stops=course.stations.map(s=>s.stop)
  }
  paint(p:Ctx){
    this.draw(p,{page:0,dest:'열차 운행 안내',status:'잠시만 기다려 주십시오',marker:-1})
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
    const nextStop=loop&&st.index<sim.final.index&&this.stops[st.index+1]
    const dest=nextStop?tr(nextStop.name+' 방면','Toward '+nextStop.en):
      tr(sim.destination+'행','For '+sim.final.stop.en)
    const from=course.before(sim.position),to=course.stations[from.index+1]
    const fraction=to?(sim.position-from.d)/(to.d-from.d):0
    const marker=this.metro?(departed?-1:here?st.index:from.index+Math.round(8*fraction)/8):
      here||arriving?st.index:from.index
    const express=sim.plan.train?.type?.includes('급행')||course.line.code.endsWith('X')
    const type=express?tr('급행','Exp.'):tr('일반','Local')
    const now=this.metro?clock(sim.plan.service?sim.serviceTime:sim.environmentStart/1000+9*3600+sim.elapsed):''
    // The following service is scheduled, not observed. Never extrapolate
    // another train from the player's speed or a nominal headway.
    const next=this.schedule?.rows.find(r=>r.at>sim.serviceTime)
    const second=next&&!arriving&&!pass?tr(next.ko,next.en):''
    const due=second&&next?clock(next.at):''
    const state=[page,dest,status,marker,type,now,second,due].join('|')
    if(this.last===state)return
    const texture=kit.material(key).map
    if(!texture)return
    const p=(texture.image as HTMLCanvasElement).getContext('2d')!
    this.draw(p,{page,dest,status,marker,type,express,now,second,due})
    this.last=state
    texture.needsUpdate=true
  }
  private location(p:Ctx,marker:number,en:boolean){
    const {st,stops}=this,loop=this.course.line.code==='K2'
    const count=loop?Math.min(4,stops.length-1):Math.min(4,st.index+1)
    const step=620/count,start=st.index-count+1
    rect(p,0,287,640,15,this.course.line.color)
    for(let k=0;k<count;k++){
      const i=start+k,x=(k+.5)*step,station=stops[i<0?i+stops.length-1:i]
      const color=i===st.index?yellow:white
      rect(p,x-11,284,22,22,color,11)
      rect(p,x-6,289,12,12,dark,6)
      label(p,en?station.en:station.name,x,332,en?21:26,color,step-12)
    }
    if(marker<0||marker<start||marker>st.index)return
    const x=(marker-start+.5)*step
    rect(p,x-24,247,48,35,white,8)
    rect(p,x-20,251,40,17,'#30435f',4)
    rect(p,x-15,272,7,5,'#ed402f',2)
    rect(p,x+8,272,7,5,'#ed402f',2)
  }
  private draw(p:Ctx,{page,dest,status,marker,type,express,now='',second,due=''}:Display){
    const en=page%2===1,line=this.course.line
    const bar=this.korail?'#104b91':line.color
    p.save()
    rect(p,0,0,1280,360,dark)
    if(this.metro){
      const {stop,platform}=this.st
      rect(p,15,10,74,38,bar,19)
      label(p,stop.code,52,30,23,white,66)
      label(p,en?stop.en:stop.name,165,30,24,white,135)
      label(p,now,315,30,34,white,140)
      if(express&&type){
        rect(p,461,10,116,38,'#d43435',9)
        label(p,type,519,30,25,white,110)
      }else if(platform)label(p,en?'Platform '+platform:platform+'번 승강장',519,30,22,white,188)
      if(second){
        label(p,dest,148,107,43,yellow,266)
        label(p,status,451,107,38,white,310)
        rect(p,23,149,582,2,'#526074')
        label(p,second,148,199,39,yellow,266)
        label(p,due,359,199,37,white,131)
        label(p,en?'Scheduled':'도착 예정',522,199,33,white,170)
      }else{
        label(p,dest,316,109,57,yellow,578)
        label(p,status,316,193,52,white,584)
      }
      this.location(p,marker,en)
    }else{
      rect(p,0,0,640,65,bar)
      label(p,this.st.stop.code,64,35,34,white,103)
      label(p,en?this.st.stop.en:this.st.stop.name,316,35,40,white,358)
      label(p,this.st.platform||'',557,35,34,white,106)
      if(type){
        rect(p,40,107,104,54,express?'#d43435':'#177ac3',22)
        label(p,type,92,136,31,white,94)
      }
      label(p,dest,375,135,64,yellow,436)
      label(p,status,318,217,51,white,571)
      strip(p,this.stops,marker,298,bar,en)
    }
    p.translate(640,0)
    campaign(p,Math.floor(page/2)+this.st.index,640,304)
    rect(p,0,304,640,56,this.korail?'#104b91':'#a83117')
    label(p,en?'Please stand behind the yellow line':'안전선 안쪽에서 기다려 주시기 바랍니다',320,333,26,yellow,596)
    rect(p,-9,0,18,360,'#13161c')
    p.restore()
  }
}
