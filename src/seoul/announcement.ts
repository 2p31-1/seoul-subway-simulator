import type {Simulation, EventName} from '../simulation.ts'
import {bulletin} from './announcement-scripts.ts'
import {transferMusic,transferLead,transferPiece,type TransferTune} from './transfer-music.ts'

export {bulletin}
export function announcement(name:EventName,sim:Simulation){return bulletin(name,sim).ko}

// Spell acronyms and numbers explicitly for Korean voices that switch
// languages mid-sentence or read e.g. 4.19 as a decimal.
function pronounce(text:string){
  return text.replaceAll('GTX-A','지티엑스 에이').replaceAll('SRT','에스알티').replaceAll('KTX','케이티엑스')
    .replaceAll('4.19','사일구').replace(/[1-9](?=호선|가|터미널)/g,n=>'영일이삼사오육칠팔구'[+n])
}

type Language='ko-KR'|'en-US'
const locale=(v:SpeechSynthesisVoice)=>v.lang.replaceAll('_','-')
const matches=(v:SpeechSynthesisVoice,lang:Language)=>locale(v).split('-')[0].toLowerCase()===lang.slice(0,2)
const voiceId=(v:SpeechSynthesisVoice)=>v.voiceURI||locale(v).toLowerCase()+'/'+v.name
function localVoice(voices:SpeechSynthesisVoice[],lang:Language,previous?:SpeechSynthesisVoice){
  // macOS also advertises novelty voices as en-US. Prefer a narrator
  // in another English locale ahead of those, including on retry.
  const preferred=lang==='ko-KR'?/유나|yuna|sunhi|선히|heami/i:/\b(samantha|aria|jenny|daniel|karen|moira|ava|alex)\b/i
  const candidates=voices.filter(v=>matches(v,lang)
    &&(!previous||voiceId(v)!==voiceId(previous)))
  const score=(v:SpeechSynthesisVoice)=>8*Number(!!v.localService)+4*Number(preferred.test(v.name))
    +2*Number(locale(v).toLowerCase()===lang.toLowerCase())+Number(!!v.default)
  return candidates.sort((a,b)=>score(b)-score(a))[0]??null
}

// Characters a voice reads in a second at the usual pace, with its pauses.
const reading={'ko-KR':7.1,'en-US':15.8}
/** What a line says, in parts of about two rows on a phone, each with the
 * second of its beginning. Voices do not tell reliably how far they are. */
export function subtitles(text:string,lang:Language,rate:number){
  const most=lang==='ko-KR'?44:90
  const parts:{at:number;text:string}[]=[]
  let read=0
  for(const sentence of text.split(/(?<=\.) /)){
    const last=parts.at(-1)
    if(last&&last.text.length+1+sentence.length<=most)last.text+=' '+sentence
    else parts.push({at:read/(reading[lang]*rate),text:sentence})
    read+=sentence.length+1
  }
  return parts
}
/** Whether announcements can be heard. The list may be empty at first. */
export function hasVoice(){
  const synth=globalThis.speechSynthesis
  return !!synth&&typeof SpeechSynthesisUtterance!=='undefined'&&!!localVoice(synth.getVoices(),'ko-KR')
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
  private shown:{lang:'ko'|'en';text:string;spoken:boolean}[]=[]
  /** The line being spoken, and the part it has come to. */
  private spoken?:{lang:'ko'|'en';parts:ReturnType<typeof subtitles>;at:number}
  private reading?:ReturnType<typeof setTimeout>
  private wanted?:boolean
  /** Which set of transfer cues plays. */
  tune:TransferTune='original'
  constructor(context:AudioContext){
    this.context=context
    this.synth?.getVoices()
  }
  /** Captions along with the voice, none at all, or if undefined only where
   * a voice is missing. */
  set captions(on:boolean|undefined){
    if(on===this.wanted)return
    this.wanted=on
    if(on)this.write()
    else if(on===false||this.shown.some(l=>l.spoken))this.clearCaption()
  }
  setVolume(volume:number){
    if(volume===this.volume)return
    this.volume=volume
    if(volume<=0)this.stop()
    else this.music?.setVolume(volume)
  }
  stop(){
    clearTimeout(this.timer)
    clearTimeout(this.reading)
    this.spoken=undefined
    this.clearCaption()
    if(this.waiting)this.synth.removeEventListener('voiceschanged',this.waiting)
    this.waiting=undefined
    this.music?.()
    this.music=undefined
    const speaking=this.active
    this.active=undefined
    if(speaking)this.synth?.cancel()
  }
  private clearCaption(){
    clearTimeout(this.captionTimer)
    this.caption?.remove()
    this.caption=undefined
    this.shown=[]
  }
  /** Go through the parts of the spoken line, whether they are shown or not. */
  private follow(){
    const line=this.spoken
    if(!line)return
    this.write()
    const {at}=line.parts[line.at],next=line.parts[line.at+1]
    if(next)this.reading=setTimeout(()=>{line.at++;this.follow()},(next.at-at)*1000)
  }
  private write(){
    const line=this.spoken
    if(line&&this.wanted)this.showCaption(line.lang,line.parts[line.at].text,60,true)
  }
  private showCaption(lang:'ko'|'en',text:string,seconds:number,spoken=false){
    const hud=globalThis.document?.getElementById('heads-up')
    if(!hud||this.wanted===false)return
    // Spoken lines take turns. Without a voice both languages stay.
    const old=this.shown.filter(l=>!l.spoken)
    if(old.length<this.shown.length){
      this.clearCaption()
      for(const l of old)this.addCaption(hud,l)
    }
    this.addCaption(hud,{lang,text,spoken})
    clearTimeout(this.captionTimer)
    this.captionTimer=setTimeout(()=>this.clearCaption(),seconds*1000)
  }
  private addCaption(hud:HTMLElement,line:StationPA['shown'][number]){
    if(!this.caption){
      const el=document.createElement('div')
      el.className='glass'
      // Not to be read out over the voice of the station.
      if(!line.spoken)el.setAttribute('role','status')
      Object.assign(el.style,{position:'absolute',left:'50%',transform:'translateX(-50%)',top:'clamp(98px, 15%, 132px)',
        width:'max-content',maxWidth:'min(78%, 40em)',padding:'8px 14px',textAlign:'center',whiteSpace:'pre-line',
        fontSize:'clamp(12px, 1.2vw, 16px)',lineHeight:'1.5',wordBreak:'keep-all',overflowWrap:'anywhere'})
      hud.append(el)
      this.caption=el
    }
    // A status region may also be spoken by a screen reader. Don't let
    // English captions inherit the document's Korean language.
    const part=document.createElement('span')
    part.lang=line.lang
    part.textContent=line.text
    if(this.caption.textContent)this.caption.append('\n')
    this.caption.append(part)
    this.shown.push(line)
  }
  private waitForVoice(lang:Language,delay:number,done:()=>void){
    // Some browsers publish installed and network voices in separate
    // events. An unrelated update must not end the wait prematurely.
    const changed=()=>{if(localVoice(this.synth.getVoices(),lang))ready()}
    const ready=()=>{
      if(this.waiting!==changed)return
      this.synth.removeEventListener('voiceschanged',changed)
      this.waiting=undefined
      clearTimeout(this.timer)
      done()
    }
    this.waiting=changed
    this.synth.addEventListener('voiceschanged',changed)
    this.timer=setTimeout(ready,delay)
  }
  say(name:EventName,sim:Simulation,volume:number,rate:number){
    const silent=volume<=0
    if(silent&&!this.wanted){this.stop();return}
    const {ko,en,transfer,korail}=bulletin(name,sim,rate)
    if(!ko)return
    this.stop()
    if(!silent)this.volume=volume
    if(transfer&&!silent)this.music=transferMusic(this.context,transferPiece(this.tune,korail,sim.plan.line.code),volume,rate)
    const brief=bulletin(name,sim,4)
    const duration=name==='close'?3.6/rate:Math.max(5,9/rate)
    const speak=(lang:Language,wait=true,previous?:SpeechSynthesisVoice)=>{
      const korean=lang==='ko-KR'
      const next=(failed:boolean)=>{
        if(failed)this.showCaption(korean?'ko':'en',korean?brief.ko:brief.en||'Doors closing.',duration)
        if(korean&&(en||failed))this.timer=setTimeout(()=>speak('en-US',!failed),failed?0:180/rate)
      }
      const voices=this.synth.getVoices()
      const selected=localVoice(voices,lang,previous)
      // An empty list or a failed voice is not permission to use the
      // system default. It may read the entire message in another language.
      if(!selected){
        if(wait&&typeof this.synth.addEventListener==='function'){
          return this.waitForVoice(lang,voices.length?250:900,()=>speak(lang,false))
        }
        return next(true)
      }
      const words=korean?pronounce(ko):en||'Doors closing.'
      const line=new SpeechSynthesisUtterance(words)
      line.volume=Math.min(1,this.volume*1.35)
      const pace=name==='close'?1.22:lang==='ko-KR'?1:1.03
      line.rate=Math.min(1.85,Math.max(.95,rate*pace))
      let started=false
      line.onstart=()=>{
        if(this.active!==line)return
        started=true
        clearTimeout(this.timer)
        this.spoken={lang:korean?'ko':'en',parts:subtitles(korean?ko:words,lang,line.rate),at:0}
        this.follow()
      }
      const finish=(failed:boolean)=>{
        if(this.active!==line)return
        clearTimeout(this.timer)
        this.active=undefined
        clearTimeout(this.reading)
        this.spoken=undefined
        // The next line takes its place, else it goes shortly after.
        if(this.shown.some(l=>l.spoken)){
          clearTimeout(this.captionTimer)
          this.captionTimer=setTimeout(()=>this.clearCaption(),800)
        }
        if(failed&&!started&&!previous){
          this.timer=setTimeout(()=>speak(lang,false,selected),50)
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
      try{
        line.lang=locale(selected)
        line.voice=selected
        if(!line.voice||!matches(line.voice,lang))return finish(true)
        this.synth.speak(line)
      }catch{finish(true)}
    }
    const begin=()=>{
      if(silent||!this.synth||typeof SpeechSynthesisUtterance==='undefined'){
        this.showCaption('ko',brief.ko,duration)
        if(brief.en)this.showCaption('en',brief.en,duration)
        return
      }
      speak('ko-KR')
    }
    if(transfer&&!silent)this.timer=setTimeout(begin,1000*transferLead(rate))
    else begin()
  }
}
