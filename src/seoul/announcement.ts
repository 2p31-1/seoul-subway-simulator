import type {Simulation, EventName} from '../simulation.ts'
import {bulletin} from './announcement-scripts.ts'
import {transferMusic,transferLead} from './transfer-music.ts'

export {bulletin}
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
  private music?:ReturnType<typeof transferMusic>
  private volume=0
  private caption?:HTMLElement
  private captionTimer?:ReturnType<typeof setTimeout>
  private context:AudioContext
  constructor(context:AudioContext){
    this.context=context
    this.synth?.getVoices()
  }
  setVolume(volume:number){
    if(volume===this.volume)return
    this.volume=volume
    if(volume<=0)this.stop()
    else this.music?.setVolume(volume)
  }
  stop(){
    clearTimeout(this.timer)
    clearTimeout(this.captionTimer)
    this.caption?.remove()
    this.caption=undefined
    if(this.waiting)this.synth.removeEventListener('voiceschanged',this.waiting)
    this.waiting=undefined
    this.music?.()
    this.music=undefined
    const speaking=this.active
    this.active=undefined
    if(speaking)this.synth?.cancel()
  }
  private showCaption(text:string,seconds:number){
    const hud=globalThis.document?.getElementById('heads-up')
    if(!hud)return
    if(!this.caption){
      const el=document.createElement('div')
      el.className='glass'
      el.setAttribute('role','status')
      Object.assign(el.style,{position:'absolute',left:'50%',transform:'translateX(-50%)',top:'clamp(98px, 15%, 132px)',
        width:'max-content',maxWidth:'min(78%, 40em)',padding:'8px 14px',textAlign:'center',whiteSpace:'pre-line',
        fontSize:'clamp(12px, 1.2vw, 16px)',lineHeight:'1.5',wordBreak:'keep-all',overflowWrap:'anywhere'})
      hud.append(el)
      this.caption=el
    }
    this.caption.textContent=[this.caption.textContent,text].filter(Boolean).join('\n')
    clearTimeout(this.captionTimer)
    this.captionTimer=setTimeout(()=>{
      this.caption?.remove()
      this.caption=undefined
    },seconds*1000)
  }
  say(name:EventName,sim:Simulation,volume:number,rate:number){
    if(volume<=0){this.stop();return}
    const {ko,en,transfer,korail}=bulletin(name,sim,rate)
    if(!ko)return
    this.stop()
    this.volume=volume
    if(transfer)this.music=transferMusic(this.context,korail,volume,rate)
    const brief=bulletin(name,sim,4)
    const duration=name==='close'?3.6/rate:Math.max(5,9/rate)
    const speak=(lang:string,retry=false)=>{
      const korean=lang==='ko-KR'
      const next=(failed:boolean)=>{
        if(failed)this.showCaption(korean?brief.ko:brief.en||'Doors closing.',duration)
        if(korean&&(en||failed))this.timer=setTimeout(()=>speak('en-US'),failed?0:180/rate)
      }
      const voices=this.synth.getVoices()
      const selected=localVoice(voices,lang)
      // An explicit English-only list can cause some engines to read the
      // Korean prompt with an English voice and report success.
      if(voices.length&&!selected)return next(true)
      const words=korean?pronounce(ko):en||'Doors closing.'
      const line=new SpeechSynthesisUtterance(words)
      line.lang=lang
      if(!retry)line.voice=selected
      line.volume=Math.min(1,this.volume*1.35)
      const pace=name==='close'?1.22:lang==='ko-KR'?1:1.03
      line.rate=Math.min(1.85,Math.max(.95,rate*pace))
      let started=false
      line.onstart=()=>{
        if(this.active!==line)return
        started=true
        clearTimeout(this.timer)
      }
      const finish=(failed:boolean)=>{
        if(this.active!==line)return
        clearTimeout(this.timer)
        this.active=undefined
        // Browser voice lists can include unloaded or unreachable services.
        // Give the platform language fallback one chance before skipping it.
        if(failed&&!started&&line.voice&&!retry){
          this.timer=setTimeout(()=>speak(lang,true),50)
          return
        }
        next(failed)
      }
      line.onend=()=>finish(false)
      line.onerror=()=>finish(true)
      this.active=line
      // A voice service can accept an utterance but never start it.
      this.timer=setTimeout(()=>{
        if(this.active!==line)return
        this.active=undefined
        this.synth.cancel()
        next(true)
      },Math.min(1800,3000/rate))
      try{this.synth.speak(line)}catch{finish(true)}
    }
    const begin=()=>{
      if(!this.synth||typeof SpeechSynthesisUtterance==='undefined'){
        this.showCaption([brief.ko,brief.en].filter(Boolean).join('\n'),duration)
        return
      }
      const start=()=>speak('ko-KR')
      if(localVoice(this.synth.getVoices(),'ko-KR')||!this.synth.addEventListener)return start()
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
