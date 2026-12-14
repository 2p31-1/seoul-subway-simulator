import type {Simulation, EventName} from '../simulation.ts'

export function announcement(name:EventName,sim:Simulation){
  if(name==='close')return '출입문 닫습니다.'
  if(name==='approach'){
    const station=sim.target.stop.name
    const side=sim.course.doorSide(sim.target)<0?'왼쪽':'오른쪽'
    return '이번 역은 '+station+', '+station+(station.endsWith('역')?'':'역')+'입니다. 내리실 문은 '+side+'입니다.'
  }
  if(name==='depart'&&sim.current===sim.calls[0]){
    const end=sim.calls.at(-1)!.stop.name
    return sim.plan.line.code==='K2'?'이 열차는 2호선 순환 열차입니다.':'이 열차는 '+end+'행 열차입니다.'
  }
  return ''
}

/** Request a local Korean voice first. Some browsers populate the list only
 * after getVoices has been called from the first user gesture. */
export class StationPA {
  private active?:SpeechSynthesisUtterance
  private synth=globalThis.speechSynthesis
  constructor(){this.synth?.getVoices()}
  stop(){
    if(this.active)this.synth?.cancel()
    this.active=undefined
  }
  say(name:EventName,sim:Simulation,volume:number,rate:number){
    if(!this.synth||volume<=0)return
    const words=announcement(name,sim)
    if(!words)return
    this.stop()
    const line=new SpeechSynthesisUtterance(words)
    const voices=this.synth.getVoices().filter(v=>/^ko\b/i.test(v.lang))
    line.lang='ko-KR'
    line.voice=voices.find(v=>v.localService)??voices[0]??null
    line.volume=Math.min(1,volume*1.22)
    line.rate=Math.min(1.55,.96*rate)
    line.onend=line.onerror=()=>{if(this.active===line)this.active=undefined}
    this.active=line
    this.synth.speak(line)
  }
}
