// 장면 호스트(js/host)가 쓰는 브라우저 대역. js/host/dom.js 자리에 들어간다.
// 화면(HUD, 지도, 입력, 소리)은 진짜 DOM을 쓴다. 장면이 만드는 캔버스와 그림만
// 가로챈다. 캔버스는 명령을 기록하고 화소는 앱이 macOS와 같은 코드로 그린다.
import sizes from 'virtual:image-sizes'
import {makeCanvas} from '../../metal/js/host/canvas.js'
import {post} from './link.js'

export const clean=url=>decodeURI(new URL(String(url?.url??url),document.baseURI).pathname).slice(1)
export const errors=[]
export function report(e){
  const text=e?.stack?String(e)+'\n'+e.stack:String(e)
  errors.push(text)
  console.error(text)
}
export const tick=()=>null

const show=a=>a instanceof Error?String(a)+'\n'+a.stack:typeof a==='string'?a:(()=>{try{return JSON.stringify(a)}catch{return String(a)}})()
for(const level of ['warn','error']){
  const write=console[level].bind(console)
  console[level]=(...a)=>{write(...a);void post('log',level+' '+a.map(show).join(' ')).catch(()=>{})}
}
addEventListener('error',e=>console.error(e.error??e.message))
addEventListener('unhandledrejection',e=>console.error(e.reason))

const create=document.createElement.bind(document),createNS=document.createElementNS.bind(document)
const blank=(w,h,options)=>Object.assign(create('canvas'),{width:w,height:h}).getContext('2d',options)
const pen=blank(1,1)

// Path2D는 지도가 쓰는 진짜 캔버스에도 넘어가므로 본래 클래스를 물려받는다.
// 번호는 그라디언트와 겹치지 않게 크게 시작한다.
let path=1e6
const RealPath=globalThis.Path2D
class Path2D extends RealPath{
  constructor(source){
    super(source)
    this.id=++path
    this.ops=typeof source==='string'?[['svg',source]]:source?source.ops.slice():[]
  }
  addPath(other,m){
    this.ops.push(['addPath',other.ops.slice(),...m?[[m.a,m.b,m.c,m.d,m.e,m.f]]:[]])
    super.addPath(other,m)
  }
}
for(const name of ['closePath','moveTo','lineTo','bezierCurveTo','quadraticCurveTo','arc','arcTo','ellipse','rect','roundRect']){
  const call=RealPath.prototype[name]
  Path2D.prototype[name]=function(...a){
    this.ops.push([name,...a])
    call.apply(this,a)
  }
}
globalThis.Path2D=Path2D

// 기록한 명령을 진짜 캔버스에 실행한다. 장면이 화소를 되읽는 무늬 두 개에만 쓴다.
function replay(canvas){
  const c=blank(canvas.width,canvas.height,{willReadFrequently:true}),kept=new Map
  const real=v=>{
    if(v===null||typeof v!=='object')return v
    for(const kind of ['gradient','path','pattern'])if(v[kind]!==undefined)return kept.get(v[kind])
    if(v.pixels)return new ImageData(new Uint8ClampedArray(v.pixels.data),v.pixels.width,v.pixels.height)
    if(v.getContext)return replay(v).canvas
    return v
  }
  const line=ops=>{
    const p=new RealPath
    for(const [name,...a] of ops){
      if(name==='svg')p.addPath(new RealPath(a[0]))
      else if(name==='addPath')p.addPath(line(a[0]),a[1]&&new DOMMatrix(a[1]))
      else p[name](...a)
    }
    return p
  }
  const build={
    '#gradient':(id,kind,...a)=>kept.set(id,c['create'+kind[0].toUpperCase()+kind.slice(1)+'Gradient'](...a)),
    '#stop':(id,at,color)=>kept.get(id).addColorStop(at,color),
    '#path':(id,ops)=>kept.set(id,line(ops)),
    '#pattern':(id,source,repeat)=>kept.set(id,c.createPattern(real(source),repeat)),
    '#matrix':(id,m)=>kept.get(id).setTransform(new DOMMatrix(m))
  }
  for(const [name,...a] of canvas.recorder?.ops??[]){
    if(build[name])build[name](...a)
    else if(name[0]==='=')c[name.slice(1)]=real(a[0])
    else c[name](...a.map(real))
  }
  return c
}
const native={
  size:name=>sizes[name],
  canvas:{
    measure(font,text){pen.font=font;return pen.measureText(text)},
    read:(canvas,x,y,w,h)=>replay(canvas).getImageData(x,y,w,h).data
  }
}
globalThis.native=native

// 그림은 앱이 파일에서 직접 푼다. 장면에는 크기와 load 이벤트만 있으면 된다.
class Picture extends EventTarget{
  width=0
  height=0
  complete=false
  style={}
  #source=''
  get naturalWidth(){return this.width}
  get naturalHeight(){return this.height}
  get path(){return this.#source}
  get src(){return this.#source}
  set src(url){
    this.#source=String(url)
    const size=sizes[clean(url)]
    if(size)[this.width,this.height]=size
    else console.error('그림 없음 '+url)
    queueMicrotask(()=>{
      this.complete=!!size
      const event=new Event(size?'load':'error')
      this['on'+event.type]?.(event)
      this.dispatchEvent(event)
    })
  }
  async decode(){}
  setAttribute(){}
  getAttribute(){return null}
}
globalThis.Image=Picture
// 화면 코드의 캔버스와 그림은 HTML에 적혀 있다. 이 두 함수로는 장면만 만든다.
const make=(name,other)=>name==='canvas'?makeCanvas(undefined,native.canvas):name==='img'?new Picture():other()
document.createElement=(name,options)=>make(name,()=>create(name,options))
document.createElementNS=(space,name,options)=>make(name,()=>createNS(space,name,options))

// 장면이 나오는 동안 페이지 바탕을 비워 아래의 Metal 레이어를 보인다. 앱은 늘 전체 화면이다.
const style=create('style')
style.textContent='html.metal,html.metal :is(body,#app,#game){background:transparent!important}'+
  'body{-webkit-touch-callout:none}[data-act=full]{display:none!important}'
document.head.append(style)
export const reveal=on=>document.documentElement.classList.toggle('metal',on)

// 앱은 홈 화면에 이미 있다.
Object.defineProperty(navigator,'standalone',{value:true})
// 앱이 무음으로 실행하면(시뮬레이터 기본) 오디오 문맥을 시작하지 않아 출력 장치도 열리지
// 않는다. 음성은 읽지 않고 끝낸다.
if(globalThis.seoulMuted){
  const RealContext=globalThis.AudioContext
  globalThis.AudioContext=class extends RealContext{
    constructor(...a){super(...a);void super.suspend()}
    async resume(){}
  }
  SpeechSynthesis.prototype.speak=line=>{
    setTimeout(()=>line.dispatchEvent(new Event('start')))
    setTimeout(()=>line.dispatchEvent(new Event('end')),60*line.text.length)
  }
}
