// The browser environment of the web game without a browser: a page, a clock
// driven by the native event loop, files, storage and sound commands.
//
// The embedding application defines globalThis.native before this runs. The
// first four are shared with the scene host:
//   read(path)         ArrayBuffer of a file below public/, or null
//   gunzip(buffer)     ArrayBuffer
//   text(buffer)       decoded UTF-8
//   log(level, text)
//   wall               ms since 1970 when the script runs, for the first clock
//   query              "?route=K3&station=..." as on the web page
//   load() / save(s)   persisted localStorage as one JSON string
//   ground(x, z)       optional terrain height for the detached cameras
import {Document,Element,Emitter,Event,fromHandle} from './dom.js'
import {clone} from '../host/clone.js'

export const native=globalThis.native
const root=globalThis
// The scene host's environment, when both share a context. Scene code makes
// its textures with createElement and needs the host's recorders and images.
// Canvases in the page's own templates are parsed and never come from there.
const scene=root.document
const define=(name,value)=>{root[name]=value}
// The host's versions of these are only as complete as the scene needs.
const provide=(name,make)=>{if(scene||root[name]===undefined)define(name,make())}

// ---- Clock ----
// Timers and frames only advance inside tick(), in order of their due time.
// Wall clock and monotonic time are separate: a sleeping computer moves the
// former only, and captures pin both.
let now=0,epoch=native.wall??0,epochAt=0,serial=0
const timers=new Map()
let frames=new Map()
export const clock={get now(){return now}}
const RealDate=Date
const wall=()=>epoch+now-epochAt
define('Date',class Date extends RealDate{
  constructor(...args){args.length?super(...args):super(wall())}
  static now(){return wall()}
})
define('performance',{now:()=>now})
provide('structuredClone',()=>clone)
const schedule=(run,delay,repeat,args)=>{
  const id=++serial
  delay=Math.max(repeat?1:0,Number(delay)||0)
  timers.set(id,{run,at:now+delay,every:repeat?delay:0,args,id})
  return id
}
define('setTimeout',(run,delay,...args)=>schedule(run,delay,false,args))
define('setInterval',(run,delay,...args)=>schedule(run,delay,true,args))
define('clearTimeout',id=>{timers.delete(id)})
define('clearInterval',id=>{timers.delete(id)})
define('requestAnimationFrame',run=>{frames.set(++serial,run);return serial})
define('cancelAnimationFrame',id=>{frames.delete(id)})
/** Run everything due up to `time` (ms), then one animation frame. */
export function tick(time,wallTime){
  const end=Math.max(now,time)
  if(wallTime!==undefined){epoch=wallTime;epochAt=end}
  for(;;){
    let next
    for(const t of timers.values())if(t.at<=end&&(!next||t.at<next.at||t.at===next.at&&t.id<next.id))next=t
    if(!next)break
    now=Math.max(now,next.at)
    if(next.every)next.at=Math.max(next.at+next.every,end-next.every)
    else timers.delete(next.id)
    guard(()=>next.run(...next.args))
  }
  now=end
  const due=frames
  frames=new Map()
  for(const run of due.values())guard(()=>run(now))
}
export const pending=()=>({timers:timers.size,frames:frames.size})

export const errors=[]
export function report(error){
  const text=error instanceof Error?error.message+'\n'+(error.stack??''):String(error)
  errors.push(text)
  if(errors.length>20)errors.shift()
  native.log('error',text)
}
function guard(run){try{run()}catch(error){report(error)}}
const words=args=>args.map(a=>a instanceof Error?a.message+'\n'+a.stack:typeof a==='string'?a:String(a)).join(' ')
define('console',{
  log:(...a)=>native.log('log',words(a)),info:(...a)=>native.log('log',words(a)),
  warn:(...a)=>native.log('warn',words(a)),debug(){},
  error:(...a)=>report(a.length===1?a[0]:words(a))
})

// ---- Window ----
define('window',root)
define('self',root)
export const win=new Emitter()
for(const name of ['addEventListener','removeEventListener'])define(name,(...args)=>win[name](...args))
define('dispatchEvent',event=>(root['on'+event.type]?.(event),win.emit(event)))
define('Event',Event)
const doc=new Document()
if(scene){
  const create=doc.createElement
  doc.createElement=name=>name==='canvas'||name==='img'?scene.createElement(name):create(name)
  doc.createElementNS=(_,name)=>doc.createElement(name)
}
define('document',doc)
// The window follows this after each step, see Update::fullscreen.
export function setFullscreen(on){
  if(!!doc.fullscreenElement===on)return
  doc.fullscreenElement=on?doc.documentElement:null
  doc.emit(new Event('fullscreenchange'))
}
doc.fullscreenElement=null
doc.fullscreenEnabled=true
Element.prototype.requestFullscreen=async()=>setFullscreen(true)
doc.exitFullscreen=async()=>setFullscreen(false)
define('HTMLElement',Element)
define('HTMLCanvasElement',Element)
// Canvases inside the page (map, timetable) draw on a canvas of the scene
// host when there is one. Otherwise the commands go nowhere and only text
// widths, which place labels, are estimated.
Element.prototype.getContext??=function(kind){
  if(kind!=='2d')return null
  if(scene){
    const surface=this.surface??=scene.createElement('canvas')
    for(const side of ['width','height'])if(surface[side]!==this[side])surface[side]=this[side]
    return surface.getContext('2d')
  }
  return this.blank??=new Proxy({canvas:this},{
    get:(target,name)=>name in target?target[name]:
      name==='measureText'?text=>({width:text.length*8}):()=>{}
  })
}
define('isSecureContext',false)
define('innerWidth',1280)
define('innerHeight',720)
define('devicePixelRatio',1)
define('location',{search:native.query??'',href:'http://127.0.0.1/',hostname:'127.0.0.1',pathname:'/'})
define('history',{state:null,replaceState(){},pushState(){}})
define('navigator',{userAgent:'Macintosh',platform:'native',maxTouchPoints:0,language:'ko-KR',languages:['ko-KR']})
// The only queries are touch input and an installed app. Install prompts
// make no sense here, so the page always counts as standalone.
export const media={touch:false}
define('matchMedia',query=>({
  matches:query.includes('standalone')||(native.media?!!native.media(query):media.touch&&query.includes('coarse')),
  addEventListener(){},removeEventListener(){}}))
const observers=new Set()
define('ResizeObserver',class{
  targets=new Set()
  constructor(run){this.run=run}
  observe(el){this.targets.add(el);observers.add(this)}
  unobserve(el){this.targets.delete(el)}
  disconnect(){observers.delete(this)}
})
/** Publish the native layout of an element, in CSS pixels. */
export function layout(el,x,y,width,height){
  const {box}=el
  const resized=box.width!==width||box.height!==height
  Object.assign(box,{x,y,width,height})
  if(resized)notifyResized([el])
}
/** Elements whose size changed in the native layout, or their handles. */
export function notifyResized(list){
  const changed=list.map(n=>typeof n==='number'?fromHandle(n):n)
  for(const o of [...observers]){
    const entries=changed.filter(el=>o.targets.has(el)).map(target=>({target}))
    if(entries.length)guard(()=>o.run(entries))
  }
}

// ---- Storage ----
let stored={}
try{stored=JSON.parse(native.load()||'{}')??{}}catch{}
define('localStorage',{
  getItem:key=>Object.hasOwn(stored,key)?stored[key]:null,
  setItem(key,value){
    if(stored[key]===String(value))return
    stored[key]=String(value)
    native.save(JSON.stringify(stored))
  },
  removeItem(key){delete stored[key];native.save(JSON.stringify(stored))}
})

// ---- Files ----
// The mixer reads its recording directly. Hand its loader an empty bank.
const skipped=/audio\/field\.wav$/
class Body {
  constructor(buffer){this.buffer=buffer}
  pipeThrough(stream){
    return new Body(stream.inflate?native.gunzip(this.buffer):this.buffer)
  }
}
provide('DecompressionStream',()=>class{inflate=true})
define('Response',class{
  ok=true
  status=200
  constructor(body){this.body=body instanceof Body?body:new Body(body)}
  async arrayBuffer(){return this.body.buffer}
  async text(){return new TextDecoder().decode(this.body.buffer)}
  async json(){return JSON.parse(await this.text())}
})
// Keep web chunk hashes out of it: every request is a path below public/.
const local=url=>decodeURI(String(url)).replace(/^https?:\/\/[^/]*/,'').replace(/^\.?\/+/,'').replace(/[?#].*$/,'')
define('fetch',async url=>{
  const path=local(url)
  const data=skipped.test(path)?new ArrayBuffer(0):native.read(path)
  if(data)return new Response(data)
  return Object.assign(new Response(new ArrayBuffer(0)),{ok:false,status:404})
})
define('TextDecoder',class{
  decode(data){
    if(!data)return ''
    return native.text(ArrayBuffer.isView(data)?data.buffer.slice(data.byteOffset,data.byteOffset+data.byteLength):data)
  }
})
provide('URLSearchParams',()=>class{
  #list
  constructor(text=''){
    const decode=s=>decodeURIComponent(s.replaceAll('+',' '))
    this.#list=text.replace(/^\?/,'').split('&').filter(Boolean).map(s=>{
      const i=s.indexOf('=')
      return i<0?[decode(s),'']:[decode(s.slice(0,i)),decode(s.slice(i+1))]
    })
  }
  get(name){return this.#list.find(([k])=>k===name)?.[1]??null}
  has(name){return this.#list.some(([k])=>k===name)}
})
provide('AbortController',()=>{
  class Signal extends Emitter{
    aborted=false
    throwIfAborted(){if(this.aborted)throw Error('AbortError')}
  }
  // Local files answer at once. A timeout can never be the deciding factor.
  define('AbortSignal',{timeout:()=>new Signal()})
  return class{
    signal=new Signal()
    abort(){
      if(this.signal.aborted)return
      this.signal.aborted=true
      this.signal.dispatchEvent(new Event('abort'))
    }
  }
})

// JavaScriptCore finishes asynchronous compilation on a run loop, which an
// embedded context doesn't have. The module is 1 kB.
if(globalThis.WebAssembly)WebAssembly.instantiate=async data=>{
  const module=new WebAssembly.Module(data)
  return {module,instance:new WebAssembly.Instance(module)}
}

// ---- Sound ----
// RailAudio and StationPA run unchanged. What they send to the worklet and
// the speech service leaves as messages for the native mixer.
let messages=[]
const emit=message=>{messages.push(message)}
export function drain(){
  const list=messages
  messages=[]
  return list
}
class Param{
  constructor(changed){this.changed=changed}
  level=1
  get value(){return this.level}
  set value(v){this.level=v;this.changed(v,0)}
  cancelScheduledValues(){}
  setValueAtTime(v){this.level=v}
  linearRampToValueAtTime(v,at){this.level=v;this.changed(v,Math.max(0,at-now/1000))}
  setTargetAtTime(v,_,time){this.level=v;this.changed(v,time)}
}
let sounds=0
define('AudioContext',class AudioContext extends Emitter{
  state='running'
  sampleRate=48000
  destination={}
  audioWorklet={addModule:async()=>{}}
  get currentTime(){return now/1000}
  async resume(){this.state='running'}
  async suspend(){this.state='suspended'}
  async close(){this.state='closed'}
  createBuffer(channels,length,sampleRate){
    const data=Array.from({length:channels},()=>new Float32Array(length))
    return {length,sampleRate,numberOfChannels:channels,duration:length/sampleRate,getChannelData:i=>data[i]}
  }
  createGain(){
    const node={source:undefined,connect(){},disconnect(){}}
    node.gain=new Param((volume,seconds)=>{
      if(node.source?.started)emit({type:'music-volume',id:node.source.id,volume,seconds})
    })
    return node
  }
  createBufferSource(){
    const source={id:++sounds,buffer:null,onended:null,started:false,
      connect(gain){gain.source=source;source.output=gain},disconnect(){},
      start(){
        source.started=true
        const {buffer}=source
        emit({type:'music',id:source.id,volume:source.output.gain.value,sampleRate:buffer.sampleRate,
          channels:Array.from({length:buffer.numberOfChannels},(_,i)=>buffer.getChannelData(i))})
        source.timer=setTimeout(()=>source.onended?.(),buffer.duration*1000)
      },
      stop(at=0){
        clearTimeout(source.timer)
        emit({type:'music-stop',id:source.id,seconds:Math.max(0,at-now/1000)})
        source.onended?.()
      }}
    return source
  }
})
define('AudioWorkletNode',class{
  constructor(_,name,{processorOptions}){
    emit({type:'open',...processorOptions})
    this.port={postMessage(message){if(message.type!=='bank')emit(message)},close(){}}
  }
  connect(){}
  disconnect(){}
})

// Voices arrive from the platform through setVoices().
const speech=new Emitter()
let voices=[],speaking
Object.assign(speech,{
  getVoices:()=>voices,
  speak(line){
    speaking=line
    line.id=++sounds
    emit({type:'speak',id:line.id,text:line.text,lang:line.lang,voice:line.voice?.voiceURI,rate:line.rate,volume:line.volume})
  },
  cancel(){
    if(speaking)emit({type:'silence',id:speaking.id})
    speaking=undefined
  }
})
define('speechSynthesis',speech)
define('SpeechSynthesisUtterance',class{
  rate=1
  volume=1
  lang=''
  voice=null
  constructor(text){this.text=text}
})
export function setVoices(list){
  voices=list
  speech.dispatchEvent(new Event('voiceschanged'))
}
/** Progress of a spoken line: start, end or error. */
export function spoken(id,type){
  const line=speaking
  if(line?.id!==id)return
  if(type!=='start')speaking=undefined
  line['on'+type]?.(new Event(type))
}
