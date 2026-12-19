// The document of the native page. Nodes live in Rust (src/ui/dom.rs),
// which also resolves selectors, styles and boxes. This file wraps them in
// the classes which the web code uses and dispatches events.
//
// native.dom(op,node,...) is the only entry. Node 0 does not exist: ids are
// shifted by one so that a missing node is falsy.
import '../canvas/context.js'

const call=globalThis.native.dom
const op={create:0,text:1,get:2,set:3,drop:4,insert:5,detach:6,parse:7,clear:8,write:9,read:10,html:11,parent:12,
  children:13,query:14,matches:15,rect:16,scroll:17,scrollTo:18,focus:19,tag:20,value:21,setValue:22,checked:23,setChecked:24,
  client:25,modal:26,media:27,size:28,reveal:29,revision:30,attributes:31,source:32,spacing:33,variable:34}
const kit=globalThis.__canvasKit(globalThis.native.canvasKit)
export const {Path2D}=kit
globalThis.Path2D??=Path2D

export class Event {
  constructor(type,init={}){
    this.type=type
    this.bubbles=true
    this.defaultPrevented=false
    this.stopped=false
    this.target=this.currentTarget=null
    this.timeStamp=performance.now()
    Object.assign(this,init)
  }
  preventDefault(){this.defaultPrevented=true}
  stopPropagation(){this.stopped=true}
  stopImmediatePropagation(){this.stopped=this.halted=true}
}

export class Emitter {
  #listeners=new Map()
  addEventListener(type,run,options){
    if(!run)return
    const {once=false,signal,capture=false}=typeof options==='object'&&options||{capture:options===true}
    if(signal?.aborted)return
    let list=this.#listeners.get(type)
    if(!list)this.#listeners.set(type,list=[])
    if(list.some(l=>l.run===run))return
    list.push({run,once,capture})
    signal?.addEventListener('abort',()=>this.removeEventListener(type,run),{once:true})
  }
  removeEventListener(type,run){
    const list=this.#listeners.get(type)
    if(list)this.#listeners.set(type,list.filter(l=>l.run!==run))
  }
  /** Handlers of this object only, for the way down or for the way up.
   * Return false after stopPropagation. */
  emit(event,down=false){
    event.currentTarget=this
    event.target??=this
    if(!down)this['on'+event.type]?.call(this,event)
    for(const {run,once,capture} of this.#listeners.get(event.type)??[]){
      if(event.halted)break
      if(capture!==down)continue
      if(once)this.removeEventListener(event.type,run)
      typeof run==='function'?run.call(this,event):run.handleEvent(event)
    }
    return !event.stopped
  }
  dispatchEvent(event){
    event.target=this
    const path=[this]
    for(let node=this.parentNode;node;node=node.parentNode)path.push(node)
    for(const node of path.toReversed())if(!node.emit(event,true))return !event.defaultPrevented
    for(const node of path)if(!node.emit(event)||!event.bubbles)break
    return !event.defaultPrevented
  }
}

/** 문서에 놓인 노드. 듣개가 여기에 달리므로 강하게 쥔다. */
const live=new Map()
/** 문서에서 떼었거나 아직 붙이지 않은 노드. 브라우저처럼 쓰는 쪽이 놓으면 사라지도록 약하게만 쥔다.
 * 떼어낸 나무는 하나라도 쓰이는 동안 통째로 남아야 듣개를 잃지 않으므로 group으로 서로를 잡는다. */
const loose=new Map()
let root
const wrap=id=>{
  if(!id)return null
  let node=live.get(id)??loose.get(id)?.deref()
  if(!node){
    const tag=call(op.tag,id)
    node=tag?new Element(id,tag):new Text(id)
    let top=id,group
    for(let up;up=call(op.parent,top);top=up)group??=loose.get(up)?.deref()?.group
    if(root===undefined||top===root)live.set(id,node)
    else join(node,group??loose.get(top)?.deref()?.group??[])
  }
  return node
}
const join=(node,group)=>{
  live.delete(node.id_)
  loose.set(node.id_,new WeakRef(node))
  node.group=group
  group.push(node)
  const context=node.__context
  if(context&&contexts.delete(context))sheets.set(context.id,new WeakRef(context))
}
/** 문서에서 떼어낸 노드와 그 아래를 한 묶음으로 푼다. 이미 떼어낸 나무에서 나오면 묶음을 그대로 둔다. */
const detached=node=>{
  if(node.group)return
  const group=[]
  const visit=id=>{
    const n=live.get(id)
    if(n)join(n,group)
    for(const c of call(op.children,id))visit(c)
  }
  visit(node.id_)
}
/** node가 place가 있는 나무에 들어갔다. */
const placed=(node,place)=>{
  const from=node.group,to=place.group
  if(from===to)return
  if(!from){detached(node);return placed(node,place)}
  for(const n of from){
    if(to){n.group=to;to.push(n);continue}
    n.group=undefined
    if(!loose.delete(n.id_))continue
    live.set(n.id_,n)
    const context=n.__context
    if(context&&sheets.delete(context.id))contexts.add(context)
  }
}
const insert=(parent,node,before,place)=>{
  call(op.insert,parent,idOf(node),before)
  if(node instanceof Node)placed(node,place)
}
const release=ids=>{
  for(const id of ids){
    const context=live.get(id)?.__context
    // 노드는 사라져도 그림은 다른 캔버스가 아직 쓸 수 있다.
    if(context&&contexts.delete(context))sheets.set(context.id,new WeakRef(context))
    live.delete(id);loose.delete(id)
  }
}
const idOf=node=>node instanceof Node?node.id_:call(op.text,0,String(node))

class Node extends Emitter {
  constructor(id){super();this.id_=id}
  get parentNode(){return wrap(call(op.parent,this.id_))}
  get parentElement(){return this.parentNode}
  get isConnected(){return document.documentElement.contains(this)}
  remove(){call(op.detach,this.id_);detached(this)}
  before(...nodes){
    const parent=call(op.parent,this.id_)
    if(parent)for(const node of nodes)insert(parent,node,this.id_,this)
  }
  after(...nodes){
    const parent=call(op.parent,this.id_)
    if(!parent)return
    const list=call(op.children,parent),next=list[list.indexOf(this.id_)+1]??0
    for(const node of nodes)insert(parent,node,next,this)
  }
}
export class Text extends Node {
  nodeType=3
  get data(){return call(op.read,this.id_)}
  set data(value){call(op.write,this.id_,String(value))}
  get textContent(){return this.data}
  set textContent(value){this.data=value}
}

const camel=s=>s.replace(/-(\w)/g,(_,c)=>c.toUpperCase())
const kebab=s=>s.startsWith('--')?s:s.replace(/[A-Z]/g,c=>'-'+c.toLowerCase())
/** The style attribute as an object, written back when it changes. */
function inlineStyle(el){
  const read=()=>{
    const rules=new Map()
    for(const rule of (el.getAttribute('style')??'').split(';')){
      const i=rule.indexOf(':')
      if(i>0)rules.set(rule.slice(0,i).trim(),rule.slice(i+1).trim())
    }
    return rules
  }
  let rules=read(),seen=el.getAttribute('style')
  const fresh=()=>{
    const now=el.getAttribute('style')
    if(now!==seen){rules=read();seen=now}
    return rules
  }
  const put=(name,value)=>{
    fresh()
    if(value===''||value==null){if(!rules.delete(name))return}
    else if(rules.get(name)===String(value))return
    else rules.set(name,String(value))
    seen=[...rules].map(([k,v])=>k+':'+v).join(';')
    el.setAttribute('style',seen)
  }
  const methods={
    setProperty:put,getPropertyValue:name=>fresh().get(name)??'',removeProperty:name=>put(name,'')
  }
  return new Proxy(methods,{
    get:(target,key)=>target[key]??(typeof key==='string'?fresh().get(kebab(key))??'':undefined),
    set(_,key,value){put(kebab(key),value);return true},
    deleteProperty(_,key){put(kebab(key),'');return true}
  })
}

export class Element extends Node {
  nodeType=1
  #style
  #dataset
  #context
  constructor(id,tag){super(id);this.localName=tag}
  get tagName(){return this.localName.toUpperCase()}
  get childNodes(){return call(op.children,this.id_).map(wrap)}
  get children(){return this.childNodes.filter(n=>n instanceof Element)}
  get firstChild(){return this.childNodes[0]??null}
  get attributes(){return new Map(call(op.attributes,this.id_).reduce((l,v,i,a)=>(i%2||l.push([v,a[i+1]]),l),[]))}
  getAttribute(name){return call(op.get,this.id_,name)}
  hasAttribute(name){return call(op.get,this.id_,name)!==null}
  setAttribute(name,value){call(op.set,this.id_,name,String(value))}
  removeAttribute(name){call(op.drop,this.id_,name)}
  toggleAttribute(name,force=!this.hasAttribute(name)){
    if(!force)this.removeAttribute(name)
    else if(!this.hasAttribute(name))this.setAttribute(name,'')
    return force
  }
  get style(){return this.#style??=inlineStyle(this)}
  get dataset(){
    return this.#dataset??=new Proxy({},{
      get:(_,key)=>typeof key==='string'?this.getAttribute('data-'+kebab(key))??undefined:undefined,
      set:(_,key,value)=>{this.setAttribute('data-'+kebab(key),value);return true},
      deleteProperty:(_,key)=>{this.removeAttribute('data-'+kebab(key));return true}
    })
  }
  get classList(){
    const names=()=>this.className.split(/\s+/).filter(Boolean)
    const toggle=(name,force)=>{
      const list=names(),has=list.includes(name)
      force??=!has
      if(force!==has)this.className=(force?[...list,name]:list.filter(n=>n!==name)).join(' ')
      return force
    }
    return {contains:name=>names().includes(name),toggle,
      add:(...list)=>{for(const name of list)toggle(name,true)},
      remove:(...list)=>{for(const name of list)toggle(name,false)}}
  }

  get textContent(){return call(op.read,this.id_)}
  set textContent(value){release(call(op.write,this.id_,String(value??'')))}
  get innerHTML(){return call(op.html,this.id_)}
  set innerHTML(html){
    release(call(op.clear,this.id_))
    call(op.parse,this.id_,0,String(html))
  }
  append(...nodes){for(const node of nodes)insert(this.id_,node,0,this)}
  appendChild(node){this.append(node);return node}
  prepend(...nodes){
    const [first=0]=call(op.children,this.id_)
    for(const node of nodes)insert(this.id_,node,first,this)
  }
  replaceChildren(...nodes){
    release(call(op.clear,this.id_))
    this.append(...nodes)
  }
  replaceWith(...nodes){this.before(...nodes);this.remove()}
  insertAdjacentHTML(where,html){
    const parent=call(op.parent,this.id_)
    const [first=0]=where==='afterbegin'?call(op.children,this.id_):[]
    if(where==='beforeend'||where==='afterbegin')call(op.parse,this.id_,first,html)
    else{
      const list=call(op.children,parent)
      call(op.parse,parent,where==='beforebegin'?this.id_:list[list.indexOf(this.id_)+1]??0,html)
    }
  }

  matches(selector){return call(op.matches,this.id_,selector)}
  closest(selector){
    for(let el=this;el;el=el.parentElement)if(el.matches(selector))return el
    return null
  }
  querySelector(selector){return wrap(call(op.query,this.id_,selector,0)[0])}
  querySelectorAll(selector){return call(op.query,this.id_,selector,1).map(wrap)}
  contains(node){
    for(;node;node=node.parentNode)if(node===this)return true
    return false
  }

  get clientWidth(){return call(op.client,this.id_)[0]}
  get clientHeight(){return call(op.client,this.id_)[1]}
  get offsetWidth(){return this.getBoundingClientRect().width}
  get offsetHeight(){return this.getBoundingClientRect().height}
  getBoundingClientRect(){
    const [x,y,width,height]=call(op.rect,this.id_)
    return {x,y,width,height,left:x,top:y,right:x+width,bottom:y+height}
  }
  getClientRects(){const r=this.getBoundingClientRect();return r.width||r.height?[r]:[]}
  get scrollTop(){return call(op.scroll,this.id_)}
  set scrollTop(y){call(op.scrollTo,this.id_,y)}
  scrollIntoView({block='start'}={}){call(op.reveal,this.id_,block)}
  setPointerCapture(id){captured.set(id,this)}
  releasePointerCapture(id){captured.delete(id)}

  focus(){
    if(document.activeElement===this)return
    document.activeElement.blur()
    call(op.focus,this.id_)
    this.emit(new Event('focus'))
  }
  blur(){
    if(document.activeElement!==this||this===document.body)return
    call(op.focus,0)
    this.emit(new Event('blur'))
  }
  click(init){
    if(this.disabled)return
    const type=this.localName==='input'&&this.getAttribute('type')
    if(type==='checkbox')this.checked=!this.checked
    const proceed=this.dispatchEvent(new Event('click',{detail:1,button:0,...init}))
    if(!proceed)return
    if(type==='checkbox'){
      this.dispatchEvent(new Event('input'))
      this.dispatchEvent(new Event('change'))
    }else if(this.closest('button')?.getAttribute('type')!=='button'&&this.closest('form')?.getAttribute('method')==='dialog'){
      this.closest('dialog')?.close()
    }else if(this.localName!=='input'&&this.localName!=='select'){
      // A label passes its click on to the control inside it.
      const label=this.closest('label')
      label?.querySelector('input[type=checkbox]')?.click()
    }
  }

  // Dialogs in the top layer
  get open(){return this.hasAttribute('open')}
  showModal(){
    this.setAttribute('open','')
    call(op.modal,this.id_,1)
    this.returnTo=document.activeElement
    ;(this.querySelector('[autofocus]')??this.querySelector('button'))?.focus()
  }
  close(){
    if(!this.open)return
    this.removeAttribute('open')
    call(op.modal,this.id_,0)
    document.activeElement.blur()
    this.emit(new Event('close',{bubbles:false}))
  }

  // Form fields. The chosen option of a select is kept as its value.
  get options(){return this.querySelectorAll('option')}
  get selectedIndex(){
    const {options,value}=this
    return options.findIndex(o=>o.value===value)
  }
  set selectedIndex(i){call(op.setValue,this.id_,this.options[i]?.value??'')}
  get selectedOptions(){const i=this.selectedIndex;return i<0?[]:[this.options[i]]}
  get text(){return this.textContent.trim()}
  get selected(){return this.closest('select')?.selectedOptions[0]===this}
  get value(){
    if(this.localName==='option')return this.getAttribute('value')??this.textContent
    return call(op.value,this.id_)
  }
  set value(value){
    if(this.localName==='option')this.setAttribute('value',value)
    else call(op.setValue,this.id_,String(value))
  }
  get valueAsNumber(){
    const {value}=this
    if(this.getAttribute('type')!=='time')return value===''?NaN:Number(value)
    const [h,m,s=0]=value.split(':').map(Number)
    return value?((h*60+m)*60+s)*1000:NaN
  }
  get checked(){return call(op.checked,this.id_)}
  set checked(value){call(op.setChecked,this.id_,value?1:0)}
  select(){}

  get naturalWidth(){return call(op.size,this.id_)[0]}
  get naturalHeight(){return call(op.size,this.id_)[1]}
  decode(){return Promise.resolve()}
  get __image(){return this.localName==='img'?call(op.source,this.id_,0):0}
  get letterSpacing(){return call(op.spacing,this.id_)}
  get __context(){return this.#context}
  getContext(kind){
    if(kind!=='2d')return null
    if(!this.#context){
      this.#context=kit.create(this)
      contexts.add(this.#context)
      call(op.source,this.id_,this.#context.id)
    }
    return this.#context
  }
}
/** 문서에 놓인 캔버스. 프레임마다 밀린 명령을 넘긴다. */
const contexts=new Set()
/** 문서 밖에서 그리는 캔버스. 장면 텍스처가 모두 여기에 속한다. 장면과 함께 버려지므로 약하게만 쥔다. */
const sheets=new Map()
class Sheet{
  style={}
  dataset={}
  localName='canvas'
  #width=300
  #height=150
  #context
  get width(){return this.#width}
  set width(v){this.#width=Math.max(0,Math.floor(v)||0);this.#context?.resize(this.#width,this.#height)}
  get height(){return this.#height}
  set height(v){this.#height=Math.max(0,Math.floor(v)||0);this.#context?.resize(this.#width,this.#height)}
  get __context(){return this.#context}
  getContext(kind,options){
    if(kind!=='2d')return null
    if(!this.#context){
      this.#context=kit.create(this,options??{})
      sheets.set(this.#context.id,new WeakRef(this.#context))
    }
    return this.#context
  }
  addEventListener(){}
  removeEventListener(){}
  setAttribute(){}
  remove(){}
}
/** 수거된 캔버스의 화소를 놓는다. 엔진의 마무리 함수는 실행 고리가 없는 이 스레드에서 불리지 않는다. */
function sweep(){
  const dead=[]
  for(const [id,ref] of sheets){
    const context=ref.deref()
    // 살아 있는 캔버스의 밀린 명령이 곧 놓을 캔버스를 그릴 수 있으므로 먼저 넘긴다.
    if(context)context.flush()
    else dead.push(id)
  }
  for(const id of dead){
    sheets.delete(id)
    kit.release({id})
  }
  for(const [id,ref] of loose)if(!ref.deref()){
    loose.delete(id)
    // 자식부터 놓는다. 떼어낸 뿌리 자체는 빈 노드로 남는다.
    if(call(op.tag,id)!==null)for(const c of call(op.clear,id))loose.delete(c)
  }
}
let turns=0
/** Pointers which keep reporting to the element that captured them. */
export const captured=new Map()
/** Hand the recorded drawing commands to the painter. */
export function flushCanvases(){
  for(const c of contexts)c.flush()
  if(++turns%120===0)sweep()
}

for(const name of ['id','title','lang','href','src','alt','type','name','role'])
  Object.defineProperty(Element.prototype,name,{
    get(){return this.getAttribute(name)??''},set(value){this.setAttribute(name,value)}
  })
Object.defineProperty(Element.prototype,'className',{
  get(){return this.getAttribute('class')??''},set(value){this.setAttribute('class',value)}
})
for(const name of ['hidden','disabled'])Object.defineProperty(Element.prototype,name,{
  get(){return this.hasAttribute(name)},set(value){this.toggleAttribute(name,!!value)}
})
for(const [name,fallback] of [['width',300],['height',150]])Object.defineProperty(Element.prototype,name,{
  get(){
    const v=this.getAttribute(name)
    return v===null?this.localName==='canvas'?fallback:0:Number(v)||0
  },
  set(value){
    this.setAttribute(name,Math.floor(value))
    // Assigning either side clears the bitmap and the state.
    if(this.__context)this.__context.resize(this.width,this.height)
  }
})

/** Custom properties only: nothing else is asked for. */
globalThis.getComputedStyle=el=>({getPropertyValue:name=>call(op.variable,el.id_,name)})

export class Document extends Emitter {
  hidden=false
  title=''
  fullscreenElement=null
  fonts={load:()=>Promise.resolve([]),ready:Promise.resolve(),add(){},check:()=>true}
  constructor(){
    super()
    globalThis.document??=this
    Object.defineProperty(Node.prototype,'ownerDocument',{value:this,configurable:true})
    this.documentElement=wrap(call(op.parent,call(op.focus,-1)))
    root=this.documentElement.id_
    this.body=wrap(call(op.focus,-1))
    this.documentElement.lang='ko'
    this.head=this.createElement('head')
    this.body.before(this.head)
    this.body.innerHTML='<main id="app"></main>'
  }
  get activeElement(){return wrap(call(op.focus,-2))??this.body}
  createElement(name){return name==='canvas'?new Sheet():wrap(call(op.create,0,name))}
  createElementNS(_,name){return this.createElement(name)}
  createTextNode(text){return wrap(call(op.text,0,String(text)))}
  /** Only marks a place in the tree: an empty text does the same. */
  createComment(){return this.createTextNode('')}
  getElementById(id){return this.querySelector('#'+id)}
  querySelector(selector){return this.documentElement.querySelector(selector)}
  querySelectorAll(selector){return this.documentElement.querySelectorAll(selector)}
  exitFullscreen(){this.fullscreenElement=null;return Promise.resolve()}
}
export const domRevision=()=>call(op.revision,0)
export const matchesMedia=query=>call(op.media,0,query)
export const handle=el=>el?.id_??0
export const fromHandle=id=>live.get(id)??loose.get(id)?.deref()??(call(op.tag,id)===null?null:wrap(id))
/** The tree needs no copy: the painter reads it directly. */
export const snapshot=()=>null
