import type {Course,Platform} from '../course.ts'
import type {Simulation} from '../simulation.ts'
import type {Surfaces} from './materials.ts'
import {campaign,label,rect,strip} from '../train/lcd.ts'

type Ctx=CanvasRenderingContext2D
const yellow='#ffea5e',white='#f7f9ff',dark='#080b13'

// Paired LCDs. The left-hand display follows the active service only. A
// timetable is required for a number of minutes; otherwise show location.
export class StationBoard {
  private last=''
  private stops
  private course:Course
  private st:Platform
  private korail:boolean
  constructor(course:Course,st:Platform,korail:boolean){
    this.course=course
    this.st=st
    this.korail=korail
    this.stops=course.stations.map(s=>s.stop)
  }
  paint(p:Ctx){
    this.draw(p,0,'열차 운행 안내','잠시만 기다려 주십시오',this.st.index,'')
  }
  update(sim:Simulation,kit:Surfaces,key:string){
    if(!kit.has(key))return
    const page=Math.floor(sim.elapsed/6)%8,en=page%2===1
    const delta=this.st.d-sim.position
    const here=sim.current.index===this.st.index&&sim.stopped
    const pass=!sim.calls.some(v=>v.index===this.st.index)
    const arriving=delta>0&&delta<this.course.halfTrain+230
    const eta=sim.plan.service?.times[this.st.i]?.[1]
    const minutes=eta?Math.ceil((eta-sim.serviceTime)/60):0
    const departed=delta<0&&!here
    const closing=sim.phase==='closed'||sim.phase==='closing'
    const tr=(ko:string,english:string)=>en?english:ko
    const status=here?(sim.current.index===sim.final.index?tr('종착 열차입니다','Last stop'):
      closing?tr('출입문 닫힙니다','Doors closing'):tr('열차 정차 중','Now boarding')):
      departed?(pass?tr('통과했습니다','Train passed'):tr('열차가 출발했습니다','Train departed')):
      pass?tr('통과 열차입니다','Non-stop train'):
      arriving?tr('열차가 들어오고 있습니다','Train approaching'):
      minutes>0?tr(minutes+'분 후 도착 예정','Arrives in '+minutes+' min'):
      sim.stopped?tr(sim.current.stop.name+' 정차 중','At '+sim.current.stop.en):
      tr(sim.current.stop.name+' 출발','Left '+sim.current.stop.en)
    const loop=this.course.line.code==='K2'&&sim.calls[0].stop.name===sim.destination
    const dest=loop?(this.course.dir===1?tr('내선순환','Inner Circle'):tr('외선순환','Outer Circle')):
      tr(sim.destination+'행','For '+sim.final.stop.en)
    const marker=here||arriving?this.st.index:this.course.before(sim.position).index
    const express=sim.plan.train?.type?.includes('급행')||this.course.line.code.endsWith('X')
    const type=express?tr('급행','Exp.'):tr('일반','Local')
    const state=[page,dest,status,marker,type].join('|')
    if(this.last===state)return
    const texture=kit.material(key).map
    if(!texture)return
    const p=(texture.image as HTMLCanvasElement).getContext('2d')!
    this.draw(p,page,dest,status,marker,type,!!express)
    this.last=state
    texture.needsUpdate=true
  }
  private draw(p:Ctx,page:number,dest:string,status:string,marker:number,type:string,express=false){
    const en=page%2===1,line=this.course.line
    const bar=this.korail?'#104b91':line.color
    p.save()
    rect(p,0,0,1280,360,dark)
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
    p.translate(640,0)
    campaign(p,Math.floor(page/2)+this.st.index,640,304)
    rect(p,0,304,640,56,this.korail?'#104b91':'#a83117')
    label(p,en?'Please stand behind the yellow line':'안전선 안쪽에서 기다려 주시기 바랍니다',320,333,26,yellow,596)
    rect(p,-9,0,18,360,'#13161c')
    p.restore()
  }
}
