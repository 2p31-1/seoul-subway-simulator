import type {Simulation, EventName} from '../simulation.ts'
import {seoulLabel} from './stock.ts'
import {transferMusic,transferLead} from './transfer-music.ts'

const railTerminals=new Set(['서울역','용산','영등포','청량리','수원','광명','아산','평택지제','수서','상봉','행신'])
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
  if(sim.course.dir===1&&sim.target!==sim.final){
    if(key.startsWith('K1')){
      if(name==='구로')return key==='K1'?['수원','Suwon']:['인천','Incheon']
      if(name==='금천구청')return key==='K1G'?['수원','Suwon']:['광명','Gwangmyeong']
      if(name==='병점')return key==='K1D'?['천안','Cheonan']:['서동탄','Seodongtan']
    }
    if(key.startsWith('K5')&&name==='강동')return key==='K5M'?['하남검단산','Hanam Geomdansan']:['마천','Macheon']
    if(key.startsWith('Kc')&&name==='가좌')return key==='KcS'?['용산','Yongsan']:['서울역','Seoul Station']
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
    const special=sim.plan.train?.type.includes('특급')
    const fast=key==='K9X'||sim.plan.train?.type.includes('급행')
    ko=key==='K2'?'이 열차는 2호선 '+(sim.course.dir===1?'내선':'외선')+' 순환 열차입니다.':
      '이 열차는 '+end.name+'행 '+(special?'특급 ':fast?'급행 ':'')+'열차입니다.'
    en=key==='K2'?'This is the Line 2 circle train.':'This '+(special?'limited express ':fast?'express ':'')+'train is bound for '+end.en+'.'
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
    const english=lines.map(l=>l.en.startsWith('Incheon ')?l.en.replace('Incheon ','Incheon Line '):
      l.name.endsWith('선')&&!l.en.startsWith('Line ')?'the '+l.en+' Line':l.en)
    if(rail){
      const srt=['수서','평택지제'].includes(stop.name)
      services.push(srt?'SRT':'KTX')
      english.push(srt?'S R T':'K T X')
    }
    if(services.length){
      const particle=/(선|인)$/.test(services.at(-1)!)?'으로':'로'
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
      // Some through services continue beyond the district we name here.
      const direction=/^K[1c]/.test(key)?' 방면':'행'
      ko+=' '+branch[0]+direction+' 열차로 갈아타실 고객께서는 이번 역에서 내리시기 바랍니다.'
      en+=' For '+branch[1]+', please change trains here.'
    }
    if(terminal){ko+=' 감사합니다.';en+=' Thank you.'}
  }
  return {ko,en,transfer,korail}
}

export function announcement(name:EventName,sim:Simulation){return bulletin(name,sim).ko}

// Spell acronyms and numbers explicitly for Korean voices that switch
// languages mid-sentence or read e.g. 4.19 as a decimal.
function pronounce(text:string){
  return text.replaceAll('GTX-A','지티엑스 에이').replaceAll('SRT','에스알티').replaceAll('KTX','케이티엑스')
    .replaceAll('4.19','사일구').replace(/[1-9](?=호선|가|터미널)/g,n=>'영일이삼사오육칠팔구'[+n])
}
function localVoice(voices:SpeechSynthesisVoice[],lang:string){
  const prefix=lang.slice(0,2)
  const preferred=prefix==='ko'?/유나|yuna|sunhi|선히|heami/i:/samantha|aria|jenny/i
  const locale=(v:SpeechSynthesisVoice)=>v.lang.replace('_','-').toLowerCase()
  const candidates=voices.filter(v=>locale(v).split('-')[0]===prefix)
  const score=(v:SpeechSynthesisVoice)=>4*Number(!!v.localService)
    +2*Number(locale(v)===lang.toLowerCase())+Number(preferred.test(v.name))
  return candidates.sort((a,b)=>score(b)-score(a))[0]??null
}

// Keep a strong reference to the current utterance. A cancelled utterance
// can dispatch its end event after a new ride has already started.
export class StationPA {
  private active?:SpeechSynthesisUtterance
  private synth=globalThis.speechSynthesis
  private timer?:ReturnType<typeof setTimeout>
  private waiting?:()=>void
  private silence?:()=>void
  private context:AudioContext
  constructor(context:AudioContext){
    this.context=context
    this.synth?.getVoices()
  }
  stop(){
    clearTimeout(this.timer)
    if(this.waiting)this.synth.removeEventListener('voiceschanged',this.waiting)
    this.waiting=undefined
    this.silence?.()
    this.silence=undefined
    const speaking=this.active
    this.active=undefined
    if(speaking)this.synth?.cancel()
  }
  say(name:EventName,sim:Simulation,volume:number,rate:number){
    if(volume<=0){this.stop();return}
    const {ko,en,transfer,korail}=bulletin(name,sim)
    if(!ko)return
    this.stop()
    if(transfer)this.silence=transferMusic(this.context,korail,volume,rate)
    if(!this.synth||typeof SpeechSynthesisUtterance==='undefined')return
    const speak=(words:string,lang:string,retry=false)=>{
      const line=new SpeechSynthesisUtterance(words)
      line.lang=lang
      if(!retry)line.voice=localVoice(this.synth.getVoices(),lang)
      line.volume=Math.min(1,volume*1.35)
      const pace=name==='close'?1.22:lang==='ko-KR'?1:1.03
      line.rate=Math.min(1.85,Math.max(.95,rate*pace))
      let started=false
      line.onstart=()=>{started=true}
      const finish=(failed:boolean)=>{
        if(this.active!==line)return
        this.active=undefined
        // Browser voice lists can include unloaded or unreachable services.
        // Give the platform language fallback one chance before skipping it.
        if(failed&&!started&&line.voice&&!retry){
          this.timer=setTimeout(()=>speak(words,lang,true),50)
          return
        }
        if(lang==='ko-KR'&&en)this.timer=setTimeout(()=>speak(en,'en-US'),180)
      }
      line.onend=()=>finish(false)
      line.onerror=()=>finish(true)
      this.active=line
      try{this.synth.speak(line)}catch{finish(true)}
    }
    const begin=()=>{
      const start=()=>speak(pronounce(ko),'ko-KR')
      if(this.synth.getVoices().length||!this.synth.addEventListener)return start()
      // Chromium often exposes an empty list on the first user gesture.
      // Keep the fallback bounded for engines that never emit this event.
      const ready=()=>{
        if(this.waiting!==ready)return
        this.synth.removeEventListener('voiceschanged',ready)
        this.waiting=undefined
        clearTimeout(this.timer)
        start()
      }
      this.waiting=ready
      this.synth.addEventListener('voiceschanged',ready)
      this.timer=setTimeout(ready,250)
    }
    if(transfer)this.timer=setTimeout(begin,1000*transferLead(rate))
    else begin()
  }
}
