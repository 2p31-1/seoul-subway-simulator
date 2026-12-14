import type {Simulation, EventName} from '../simulation.ts'
import {seoulLabel} from './stock.ts'
import {transferMusic} from './transfer-music.ts'

const railTerminals=new Set(['서울역','용산','영등포','청량리','수원','광명','아산','평택지제','수서','상봉'])
const withStation=(name:string)=>name.endsWith('역')?name:name+'역'
const subtitle:Record<string,[string,string]>={
  '소사':['서울신대','Seoul Theological University'],
  '신창':['순천향대','Soonchunhyang University'],
  '총신대입구':['이수','Isu'],
  '쌍용':['나사렛대','Korea Nazarene University']
}
// A same-line junction is absent from the cross-line interchange list.
// Only offer the other destination when approaching the split.
function connection(sim:Simulation){
  const key=sim.plan.line.code,name=sim.target.stop.name
  if(key.startsWith('K5')&&name==='강동'&&sim.course.dir===1&&sim.target!==sim.final){
    return key==='K5M'?['하남검단산','Hanam Geomdansan']:['마천','Macheon']
  }
  if(key==='K2'&&name==='성수')return ['신설동','Sinseol-dong']
  if(key==='K2'&&name==='신도림')return ['까치산','Kkachisan']
  if(key.startsWith('K5')&&name==='까치산')return ['신도림','Sindorim']
}
function joinEnglish(names:string[]){
  return names.length>1?names.slice(0,-1).join(', ')+' or '+names.at(-1):names[0]
}
export function bulletin(name:EventName,sim:Simulation){
  const key=sim.plan.line.code
  const korail=/^K[1cdfhi]/.test(key)
  let ko='',en='',transfer=false
  if(name==='close')ko=korail?'출입문 닫습니다.':'출입문이 닫힙니다.'
  if(name==='depart'&&sim.current===sim.calls[0]){
    const end=sim.final.stop
    const fast=key==='K9X'||sim.plan.train?.type.includes('급행')
    ko=key==='K2'?'이 열차는 2호선 '+(sim.course.dir===1?'내선':'외선')+' 순환 열차입니다.':
      '이 열차는 '+end.name+'행 '+(fast?'급행 ':'')+'열차입니다.'
    en=key==='K2'?'This is the Line 2 circle train.':'This '+(fast?'express ':'')+'train is bound for '+end.en+'.'
  }
  if(name==='approach'){
    const {stop}=sim.target,terminal=sim.target===sim.final&&key!=='K2'
    const left=sim.course.doorSide(sim.target)<0
    const lines=(stop.transfers??[]).map(seoulLabel)
    const rail=railTerminals.has(stop.name)
    const branch=connection(sim)
    transfer=lines.length>0||rail||!!branch
    const second=subtitle[stop.name]
    const station=key.startsWith('K1')&&stop.name==='서울역'?'지하 서울역':withStation(second?.[0]??stop.name)
    ko=(terminal?'이번 역은 우리 열차의 종착역인 ':'이번 역은 ')+stop.name+', '+station+'입니다. 내리실 문은 '+(left?'왼쪽':'오른쪽')+'입니다.'
    en='This stop is '+stop.en+', '+(second?.[1]??stop.en)+'. '
    if(korail)en+='The station number is '+stop.code.split('').join(' ')+'. '
    if(terminal)en+='This is the last stop. '
    en+=(key.startsWith('K9')?'You may exit on the ':'The doors are on your ')+(left?'left.':'right.')
    const services=lines.map(l=>l.name)
    const english=lines.map(l=>l.en)
    if(rail){
      const srt=['수서','평택지제'].includes(stop.name)
      services.push(srt?'SRT':'KTX')
      english.push(srt?'S R T':'K T X')
    }
    if(services.length){
      const particle=/선$/.test(services.at(-1)!)?'으로':'로'
      const route=services.join(', ')
      if(/^K[5-8]/.test(key)&&!terminal){
        ko=ko.replace('이번 역은 ','이번 역은 '+route+' 열차로 갈아타실 수 있는 ')
      }else if(/^K[234]/.test(key)){
        ko+=' 이번 역에서 '+route+particle+' 갈아타실 수 있습니다.'
      }else{
        ko+=' '+route+particle+' 갈아타실 '+(korail?'고객께서는':'분은')+' 이번 역에서 내리시기 바랍니다.'
      }
      en+=' You can transfer to '+joinEnglish(english)+'.'
    }
    if(branch){
      ko+=' '+branch[0]+' 방면으로 가실 손님은 이번 역에서 '+branch[0]+'행 열차로 갈아타시기 바랍니다.'
      en+=' For '+branch[1]+', please change trains here.'
    }
    if(terminal){ko+=' 감사합니다.';en+=' Thank you.'}
  }
  return {ko,en,transfer,korail}
}

export function announcement(name:EventName,sim:Simulation){return bulletin(name,sim).ko}

// Keep a strong reference to the current utterance. A cancelled utterance
// can dispatch its end event after a new ride has already started.
export class StationPA {
  private active?:SpeechSynthesisUtterance
  private synth=globalThis.speechSynthesis
  private timer?:ReturnType<typeof setTimeout>
  private silence?:()=>void
  private context:AudioContext
  constructor(context:AudioContext){
    this.context=context
    this.synth?.getVoices()
  }
  stop(){
    clearTimeout(this.timer)
    this.silence?.()
    this.silence=undefined
    const speaking=this.active
    this.active=undefined
    if(speaking)this.synth?.cancel()
  }
  say(name:EventName,sim:Simulation,volume:number,rate:number){
    if(volume<=0)return
    const {ko,en,transfer,korail}=bulletin(name,sim)
    if(!ko)return
    this.stop()
    if(transfer)this.silence=transferMusic(this.context,korail,volume,rate)
    if(!this.synth)return
    const speak=(words:string,lang:string)=>{
      const line=new SpeechSynthesisUtterance(words)
      const voices=this.synth.getVoices().filter(v=>v.lang.replace('_','-')===lang)
      const preferred=lang==='ko-KR'?/유나|yuna|sunhi|선히/i:/samantha|aria|jenny/i
      line.lang=lang
      line.voice=voices.find(v=>v.localService&&preferred.test(v.name))??voices.find(v=>v.localService)??voices[0]??null
      line.volume=Math.min(1,volume*1.35)
      line.rate=Math.min(1.85,Math.max(.95,rate*(lang==='ko-KR'?1.03:1.08)))
      line.onend=line.onerror=()=>{
        if(this.active!==line)return
        this.active=undefined
        if(lang==='ko-KR'&&en)this.timer=setTimeout(()=>speak(en,'en-US'),180)
      }
      this.active=line
      this.synth.speak(line)
    }
    if(transfer)this.timer=setTimeout(()=>speak(ko,'ko-KR'),1900/Math.min(1.55,Math.max(1,rate)))
    else speak(ko,'ko-KR')
  }
}
