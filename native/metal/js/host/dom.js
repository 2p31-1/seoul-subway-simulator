// 브라우저 대역. 장면 코드가 쓰는 만큼만 있다. 파일·시계·압축 해제는 globalThis.native가 맡는다.
//   native.read(path) -> ArrayBuffer   native.gunzip(buffer) -> ArrayBuffer   native.text(buffer) -> string
//   native.utf8(string) -> ArrayBuffer native.size(path) -> [w,h]             native.now() -> ms
//   native.log(level,text)             native.paint(ops,x,y,w,h) -> RGBA8 ArrayBuffer (선택)
//   native.garbage() 이번 호출이 끝나면 쓰지 않는 값을 수거 (선택)
//   native.measure(font,text,align,baseline,spacing) -> measureText의 수 일곱 개 (선택)
// 진짜 브라우저(화소까지 담는 덤프)에서는 캔버스 생성만 가로챈다.
import {makeCanvas,pathClass,reader,ruler} from './canvas.js'
import {clone} from './clone.js'
const g=globalThis,native=g.native??{}
const real=typeof g.document?.createElement==='function'?g.document:undefined
export const clean=url=>String(url?.url??url).replace(/^https?:\/\/[^/]+/,'').replace(/^\.?\//,'').replace(/[?#].*$/,'')
const pending=[]
export const errors=[]

/** 밀린 타이머를 실행한다. 다음 실행까지 남은 시간(ms) 또는 null을 돌려준다. */
export function tick(now=g.performance.now()){
  const due=pending.filter(t=>t.at<=now).sort((a,b)=>a.at-b.at||a.id-b.id)
  for(const t of due){
    const i=pending.indexOf(t)
    if(i<0)continue
    if(t.every===undefined)pending.splice(i,1);else t.at=now+Math.max(1,t.every)
    try{t.call(...t.args)}catch(e){report(e)}
  }
  return pending.length?Math.max(0,Math.min(...pending.map(t=>t.at))-now):null
}
export function report(e){
  const text=e?.stack?String(e)+'\n'+e.stack:String(e)
  errors.push(text)
  native.log?.('error',text)
}

g.Path2D=pathClass(real?g.Path2D:undefined)
if(real){
  const create=real.createElement.bind(real)
  real.createElement=(name,options)=>name==='canvas'?makeCanvas(create(name,options)):create(name,options)
}else{
  const set=(name,value)=>Object.defineProperty(g,name,{value,writable:true,configurable:true,enumerable:true})
  const fill=(name,value)=>{if(g[name]===undefined)set(name,value)}
  set('window',g);set('self',g)
  set('devicePixelRatio',1);set('innerWidth',1440);set('innerHeight',810)
  fill('performance',{now:()=>native.now()})
  fill('queueMicrotask',f=>{Promise.resolve().then(f).catch(report)})
  fill('structuredClone',clone)
  if(!g.console?.log||native.log){
    const show=a=>a?.stack?String(a)+'\n'+a.stack:typeof a==='object'?(()=>{try{return JSON.stringify(a)}catch{return String(a)}})():String(a)
    const out={};for(const k of ['log','warn','error','info','debug','trace'])out[k]=(...a)=>native.log(k,a.map(show).join(' '))
    set('console',out)
  }
  if(g.setTimeout===undefined){
    let id=0
    const add=(call,ms,args,every)=>{pending.push({id:++id,call,args,at:g.performance.now()+(+ms||0),every});return id}
    const drop=n=>{const i=pending.findIndex(t=>t.id===n);if(i>=0)pending.splice(i,1)}
    set('setTimeout',(f,ms,...a)=>add(f,ms,a));set('setInterval',(f,ms,...a)=>add(f,ms,a,+ms||0))
    set('clearTimeout',drop);set('clearInterval',drop)
  }
  fill('requestAnimationFrame',f=>g.setTimeout(()=>f(g.performance.now()),0))
  fill('cancelAnimationFrame',n=>g.clearTimeout(n))
  set('TextDecoder',class{decode(b){return b?native.text(b instanceof ArrayBuffer?b:b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength)):''}})
  fill('TextEncoder',class{encode(s){return new Uint8Array(native.utf8(s))}})
  set('DecompressionStream',class{})
  const file=url=>{
    const path=clean(url)
    return native.read(path)
  }
  class Body{
    constructor(data,ok=true){this.data=data;this.ok=ok;this.status=ok?200:404;this.headers={get:()=>null}}
    get body(){return {pipeThrough:()=>native.gunzip(this.data)}}
    async arrayBuffer(){return this.data}
    async text(){return native.text(this.data)}
    async json(){return JSON.parse(native.text(this.data))}
  }
  set('Response',class extends Body{constructor(data){super(data instanceof ArrayBuffer?data:data?.buffer)}})
  set('Request',class{constructor(url){this.url=url}})
  set('Headers',class{get(){return null}})
  set('fetch',async url=>{
    const data=file(url)
    return new Body(data,!!data)
  })
  fill('AbortController',class{constructor(){this.signal={aborted:false,addEventListener(){},removeEventListener(){},throwIfAborted(){}}}abort(){this.signal.aborted=true}})
  fill('AbortSignal',{timeout:()=>({aborted:false}),any:a=>a[0]})
  fill('Event',class{constructor(type){this.type=type}})
  fill('ProgressEvent',class{constructor(type){this.type=type}})
  fill('URLSearchParams',class{
    constructor(s=''){this.list=String(s).replace(/^\?/,'').split('&').filter(Boolean).map(x=>x.split('=').map(decodeURIComponent))}
    get(k){return this.list.find(x=>x[0]===k)?.[1]??null}
    has(k){return this.list.some(x=>x[0]===k)}
  })
  class Picture{
    constructor(){this.listeners={};this.style={};this.width=0;this.height=0;this.complete=false}
    addEventListener(k,f){(this.listeners[k]??=[]).push(f)}
    removeEventListener(k,f){this.listeners[k]=(this.listeners[k]??[]).filter(x=>x!==f)}
    fire(k){const e={type:k,target:this};this['on'+k]?.(e);for(const f of this.listeners[k]??[])f.call(this,e)}
    get naturalWidth(){return this.width} get naturalHeight(){return this.height}
    get src(){return this.path??''}
    set src(v){
      this.path=v
      const size=native.size(clean(v))
      g.queueMicrotask(()=>{
        this.complete=!!size
        if(size)[this.width,this.height]=size
        this.fire(size?'load':'error')
      })
    }
    async decode(){}
    getAttribute(){return null} setAttribute(){}
  }
  set('Image',Picture);set('HTMLImageElement',Picture)
  const node=()=>({style:{setProperty(){}},dataset:{},classList:{add(){},remove(){},toggle(){},contains:()=>false},children:[],
    addEventListener(){},removeEventListener(){},setAttribute(){},getAttribute:()=>null,append(){},appendChild(){},remove(){},
    querySelector:()=>null,querySelectorAll:()=>[]})
  const canvas={read:native.paint&&reader(native.paint),measure:native.measure&&ruler(native.measure)}
  const create=name=>name==='canvas'?makeCanvas(undefined,canvas):name==='img'?new Picture():node()
  set('document',{...node(),createElement:create,createElementNS:(_,name)=>create(name),getElementById:()=>null,hidden:false,title:'',
    fonts:{load:async()=>[],ready:Promise.resolve(),check:()=>true},documentElement:{...node(),lang:'ko'},head:node(),body:node()})
  set('location',{search:'?lang=ko',href:'http://localhost/',pathname:'/',origin:'http://localhost',hash:''})
  set('navigator',{languages:['ko-KR'],language:'ko-KR',userAgent:'',maxTouchPoints:0,platform:'MacIntel'})
  set('localStorage',{getItem:()=>null,setItem(){},removeItem(){}})
  set('matchMedia',()=>({matches:false,addEventListener(){},removeEventListener(){}}))
  fill('addEventListener',()=>{});fill('removeEventListener',()=>{});fill('dispatchEvent',()=>true)
}
