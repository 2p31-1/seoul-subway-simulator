// A small document for the web game's own HUD and menu code. It parses the
// templates, keeps attributes and text, and bubbles events. There is no
// layout or style resolution: the native UI owns both.

let revision=0
const touch=()=>{revision++}
export const domRevision=()=>revision

const entities={amp:'&',lt:'<',gt:'>',quot:'"',apos:"'",nbsp:'\u00a0'}
const decode=s=>s.includes('&')?s.replace(/&(#x[\da-f]+|#\d+|\w+);/gi,(all,name)=>{
  if(name[0]==='#')return String.fromCodePoint(/^#x/i.test(name)?parseInt(name.slice(2),16):+name.slice(1))
  return entities[name]??all
}):s
const encode=s=>s.replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;')
const voids=new Set(['input','img','br','hr','meta','link'])

export class Event {
  constructor(type,init={}){
    this.type=type
    this.bubbles=true
    this.defaultPrevented=false
    this.stopped=false
    this.target=this.currentTarget=null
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
    const {once=false,signal}=typeof options==='object'&&options||{}
    if(signal?.aborted)return
    let list=this.#listeners.get(type)
    if(!list)this.#listeners.set(type,list=[])
    if(list.some(l=>l.run===run))return
    list.push({run,once})
    signal?.addEventListener('abort',()=>this.removeEventListener(type,run),{once:true})
  }
  removeEventListener(type,run){
    const list=this.#listeners.get(type)
    if(list)this.#listeners.set(type,list.filter(l=>l.run!==run))
  }
  /** Handlers of this object only. Return false after stopPropagation. */
  emit(event){
    event.currentTarget=this
    event.target??=this
    this['on'+event.type]?.call(this,event)
    for(const {run,once} of this.#listeners.get(event.type)??[]){
      if(event.halted)break
      if(once)this.removeEventListener(event.type,run)
      typeof run==='function'?run.call(this,event):run.handleEvent(event)
    }
    return !event.stopped
  }
  dispatchEvent(event){
    event.target=this
    for(let node=this;node?.emit(event)&&event.bubbles;)node=node.parentNode
    return !event.defaultPrevented
  }
}

class Node extends Emitter {
  parentNode=null
  get parentElement(){return this.parentNode instanceof Element?this.parentNode:null}
  get isConnected(){
    let node=this
    while(node.parentNode)node=node.parentNode
    return node===node.ownerDocument?.documentElement
  }
  remove(){
    const list=this.parentNode?.childNodes
    if(!list)return
    list.splice(list.indexOf(this),1)
    this.parentNode=null
    touch()
  }
  #insert(nodes,offset){
    const parent=this.parentNode
    if(!parent)return
    const list=adopt(parent,nodes)
    parent.childNodes.splice(parent.childNodes.indexOf(this)+offset,0,...list)
  }
  before(...nodes){this.#insert(nodes,0)}
  after(...nodes){this.#insert(nodes,1)}
}
export class Text extends Node {
  constructor(data){super();this.data=String(data)}
  get textContent(){return this.data}
  set textContent(value){this.data=String(value);touch()}
}
// Detach before finding the insertion index: the node can be a sibling.
function adopt(parent,nodes){
  return nodes.map(node=>{
    if(!(node instanceof Node))node=new Text(node)
    node.remove()
    node.parentNode=parent
    touch()
    return node
  })
}

// Only the selector forms used by the web code. An unknown form throws so
// that a new template never silently stops matching.
const part=/([\w-]+|\*)|#([\w-]+)|\.([\w-]+)|\[([\w-]+)(?:=(?:"([^"]*)"|([^\]]*)))?\]|:(checked|disabled)/y
const compiled=new Map()
function compile(selector){
  let list=compiled.get(selector)
  if(list)return list
  list=selector.split(',').map(path=>path.trim().split(/\s+/).map(text=>{
    const tests=[]
    part.lastIndex=0
    while(part.lastIndex<text.length){
      const m=part.exec(text)
      if(!m)throw new SyntaxError('지원하지 않는 선택자 '+selector)
      const [,tag,id,cls,attr,quoted,plain,state]=m
      const value=quoted??plain
      tests.push(tag?tag==='*'?()=>true:el=>el.localName===tag:
        id?el=>el.getAttribute('id')===id:
        cls?el=>el.classList.contains(cls):
        state?el=>!!(state==='checked'&&el.localName==='option'?el.selected:el[state]):
        value===undefined?el=>el.hasAttribute(attr):el=>el.getAttribute(attr)===value)
    }
    return el=>tests.every(test=>test(el))
  }))
  compiled.set(selector,list)
  return list
}
function matches(el,selector){
  return compile(selector).some(path=>{
    let i=path.length-1
    if(!path[i--](el))return false
    for(let node=el.parentElement;node&&i>=0;node=node.parentElement)if(path[i](node))i--
    return i<0
  })
}

const camel=s=>s.replace(/-(\w)/g,(_,c)=>c.toUpperCase())
const kebab=s=>s.replace(/[A-Z]/g,c=>'-'+c.toLowerCase())
class Style {
  setProperty(name,value){this[name.startsWith('--')?name:camel(name)]=value}
  getPropertyValue(name){return this[name.startsWith('--')?name:camel(name)]??''}
  removeProperty(name){delete this[name.startsWith('--')?name:camel(name)]}
}
function inlineStyle(text){
  const style=new Style()
  for(const rule of text.split(';')){
    const i=rule.indexOf(':')
    if(i>0)style.setProperty(rule.slice(0,i).trim(),rule.slice(i+1).trim())
  }
  return new Proxy(style,{
    set(target,key,value){if(target[key]!==value){target[key]=value;touch()}return true},
    deleteProperty(target,key){touch();return delete target[key]}
  })
}

export class Element extends Node {
  childNodes=[]
  scrollTop=0
  #attributes=new Map()
  #style
  #dataset
  constructor(name){super();this.localName=name}
  get tagName(){return this.localName.toUpperCase()}
  get children(){return this.childNodes.filter(n=>n instanceof Element)}
  get attributes(){return this.#attributes}
  getAttribute(name){return this.#attributes.get(name)??null}
  hasAttribute(name){return this.#attributes.has(name)}
  setAttribute(name,value){
    value=String(value)
    if(this.#attributes.get(name)===value)return
    if(name==='style')this.#style=undefined
    this.#attributes.set(name,value)
    touch()
  }
  removeAttribute(name){if(this.#attributes.delete(name))touch()}
  toggleAttribute(name,force=!this.hasAttribute(name)){
    if(!force)this.removeAttribute(name)
    else if(!this.hasAttribute(name))this.setAttribute(name,'')
    return force
  }
  get style(){return this.#style??=inlineStyle(this.getAttribute('style')??'')}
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

  get textContent(){return this.childNodes.map(n=>n.textContent).join('')}
  set textContent(value){
    const text=String(value??'')
    this.replaceChildren(...text?[text]:[])
  }
  get innerHTML(){return this.childNodes.map(serialize).join('')}
  set innerHTML(html){
    this.replaceChildren()
    parse(String(html),this)
  }
  get firstChild(){return this.childNodes[0]??null}
  append(...nodes){for(const node of nodes)this.childNodes.push(...adopt(this,[node]))}
  appendChild(node){this.append(node);return node}
  prepend(...nodes){this.childNodes.unshift(...adopt(this,nodes))}
  replaceChildren(...nodes){
    for(const node of this.childNodes)node.parentNode=null
    this.childNodes=[]
    touch()
    this.append(...nodes)
  }
  replaceWith(...nodes){this.before(...nodes);this.remove()}
  insertAdjacentHTML(where,html){
    const holder=new Element('template')
    parse(html,holder)
    const nodes=[...holder.childNodes]
    const method={beforebegin:'before',afterbegin:'prepend',beforeend:'append',afterend:'after'}[where]
    this[method](...nodes)
  }

  matches(selector){return matches(this,selector)}
  closest(selector){
    for(let el=this;el;el=el.parentElement)if(matches(el,selector))return el
    return null
  }
  *descendants(){for(const el of this.children){yield el;yield* el.descendants()}}
  querySelectorAll(selector){return [...this.descendants()].filter(el=>matches(el,selector))}
  querySelector(selector){
    for(const el of this.descendants())if(matches(el,selector))return el
    return null
  }
  contains(node){
    for(;node;node=node.parentNode)if(node===this)return true
    return false
  }

  // Set by the native layout through page.layout(). Zero means not laid out.
  box={x:0,y:0,width:0,height:0}
  get clientWidth(){return this.box.width}
  get clientHeight(){return this.box.height}
  get offsetWidth(){return this.box.width}
  get offsetHeight(){return this.box.height}
  getBoundingClientRect(){
    const {x,y,width,height}=this.box
    return {x,y,width,height,left:x,top:y,right:x+width,bottom:y+height}
  }
  setPointerCapture(){}
  releasePointerCapture(){}
  scrollIntoView(){this.scrolledInto=true;touch()}
  focus(){if(this.ownerDocument.activeElement!==this){this.ownerDocument.activeElement=this;touch();this.emit(new Event('focus'))}}
  blur(){if(this.ownerDocument.activeElement===this){this.ownerDocument.activeElement=this.ownerDocument.body;touch()}}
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
    }
  }

  // dialog
  get open(){return this.hasAttribute('open')}
  showModal(){
    this.setAttribute('open','')
    this.querySelector('[autofocus]')?.focus()
  }
  close(){
    if(!this.open)return
    this.removeAttribute('open')
    this.ownerDocument.activeElement=this.ownerDocument.body
    this.emit(new Event('close',{bubbles:false}))
  }

  // Form fields
  get options(){return this.querySelectorAll('option')}
  get selectedIndex(){
    const {options}=this
    const i=options.findIndex(o=>o.chosen)
    return i>=0?i:options.findIndex(o=>!o.disabled)
  }
  set selectedIndex(index){this.options.forEach((o,i)=>o.chosen=i===index);touch()}
  get selectedOptions(){return this.options.slice(this.selectedIndex,this.selectedIndex+1)}
  get selected(){return this.closest('select')?.selectedOptions[0]===this}
  get value(){
    if(this.localName==='select')return this.selectedOptions[0]?.value??''
    if(this.localName==='option')return this.getAttribute('value')??this.textContent
    return this.current??this.getAttribute('value')??''
  }
  set value(value){
    value=String(value)
    if(this.localName==='select')this.selectedIndex=this.options.findIndex(o=>o.value===value)
    else if(this.localName==='option')this.setAttribute('value',value)
    else if(this.current!==value){this.current=value;touch()}
  }
  get valueAsNumber(){
    const {value}=this
    if(this.getAttribute('type')!=='time')return value===''?NaN:Number(value)
    const [h,m,s=0]=value.split(':').map(Number)
    return value?((h*60+m)*60+s)*1000:NaN
  }
  get checked(){return this.ticked??this.hasAttribute('checked')}
  set checked(value){this.ticked=!!value;touch()}
  decode(){return Promise.resolve()}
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
for(const name of ['width','height'])Object.defineProperty(Element.prototype,name,{
  get(){return Number(this.getAttribute(name))||0},set(value){this.setAttribute(name,value)},configurable:true
})

function serialize(node){
  if(node instanceof Text)return encode(node.data)
  const attributes=[...node.attributes].map(([k,v])=>' '+k+'="'+encode(v).replaceAll('"','&quot;')+'"').join('')
  const open='<'+node.localName+attributes+'>'
  return voids.has(node.localName)?open:open+node.innerHTML+'</'+node.localName+'>'
}

const tag=/<(?:!--[\s\S]*?--|\/([\w-]+)\s*|([\w-]+)((?:\s+[^\s=/>]+(?:\s*=\s*(?:"[^"]*"|'[^']*'|[^\s">]+))?)*)\s*(\/?))>/g
const attribute=/([^\s=/>]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s">]+)))?/g
function parse(html,root){
  let node=root,last=0
  const text=end=>{
    if(end>last)node.append(decode(html.slice(last,end)))
  }
  for(const m of html.matchAll(tag)){
    text(m.index)
    last=m.index+m[0].length
    const [,close,open,attributes,empty]=m
    if(close){
      let up=node
      while(up!==root&&up.localName!==close)up=up.parentNode
      if(up!==root)node=up.parentNode
    }else if(open){
      // Option, paragraph and list item end tags are optional in HTML.
      if(['option','p','li'].includes(open)&&node.localName===open&&node!==root)node=node.parentNode
      const el=new Element(open)
      for(const [,name,a,b,c] of attributes.matchAll(attribute))el.setAttribute(name,decode(a??b??c??''))
      node.append(el)
      if(!empty&&!voids.has(open))node=el
    }
  }
  text(html.length)
}

export class Document extends Emitter {
  hidden=false
  title=''
  fullscreenElement=null
  fonts={load:()=>Promise.resolve([]),ready:Promise.resolve(),add(){},check:()=>true}
  constructor(){
    super()
    Node.prototype.ownerDocument=this
    const root=this.documentElement=new Element('html')
    root.lang='ko'
    root.innerHTML='<head></head><body><main id="app"></main></body>'
    ;[this.head,this.body]=root.children
    this.activeElement=this.body
  }
  createElement(name){return new Element(name)}
  createElementNS(_,name){return new Element(name)}
  createTextNode(text){return new Text(text)}
  getElementById(id){return this.querySelector('#'+id)}
  querySelector(selector){return this.documentElement.querySelector(selector)}
  querySelectorAll(selector){return this.documentElement.querySelectorAll(selector)}
  exitFullscreen(){this.fullscreenElement=null;return Promise.resolve()}
}

/** The visible tree as plain objects. Field names are short because the
 * native UI reads the whole page after each change. Ids (n) are stable for
 * the life of an element and can be passed back to page.click(). */
const numbers=new WeakMap(),byNumber=new Map()
let serial=0
export function handle(el){
  let n=numbers.get(el)
  if(!n){
    numbers.set(el,n=++serial)
    byNumber.set(n,new WeakRef(el))
  }
  return n
}
export function fromHandle(n){
  const el=byNumber.get(n)?.deref()
  if(!el)byNumber.delete(n)
  return el
}
export function snapshot(node){
  if(node instanceof Text)return node.data
  if(node.hidden||node.localName==='dialog'&&!node.open)return
  const out={n:handle(node),t:node.localName}
  const a={}
  for(const [name,value] of node.attributes)if(name!=='style')a[name]=value
  if(node.localName==='input'||node.localName==='select'){
    a.value=node.value
    if(a.type==='checkbox')a.checked=node.checked
  }
  if(node.localName==='option'&&node.selected)a.selected=true
  if(Object.keys(a).length)out.a=a
  const style={...node.style}
  if(Object.keys(style).length)out.s=style
  if(node.scrolledInto){out.reveal=true;node.scrolledInto=false}
  const children=node.childNodes.map(snapshot).filter(c=>c!==undefined&&c!=='')
  if(children.length)out.c=children
  return out
}
