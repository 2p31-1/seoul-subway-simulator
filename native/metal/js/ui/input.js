// Pointer, wheel and text input of the native window, delivered to the page
// the way a browser does. Coordinates are CSS pixels.
import {Event,captured,domRevision,flushCanvases,fromHandle,handle} from './dom.js'

const native=globalThis.native
const call=native.dom
const shift=bits=>({shiftKey:!!(bits&1),ctrlKey:!!(bits&2),altKey:!!(bits&4),metaKey:!!(bits&8)})
const under=(x,y)=>fromHandle(native.hit(x,y))??document.body
let ranged
// By pointer id: several fingers act at the same time.
const pressed=new Map(),inside=new Map()

function send(target,type,init){
  const r=target.getBoundingClientRect()
  const event=new Event(type,{clientX:init.x,clientY:init.y,offsetX:init.x-r.x,offsetY:init.y-r.y,button:0,...init})
  target.dispatchEvent(event)
  if(!event.stopped)globalThis.dispatchEvent(event)
  return event
}

/** type: pointerdown, pointermove, pointerup, pointercancel or pointerleave. */
function pointer(type,x,y,buttons=0,id=1,pointerType='mouse'){
  const init={x,y,buttons,pointerId:id,pointerType}
  const hit=type==='pointerleave'?null:under(x,y)
  if(pointerType==='mouse')native.hover(handle(hit),0)
  const over=captured.get(id)??hit
  const old=inside.get(id)
  if(type==='pointerleave'){
    old?.emit(new Event('pointerleave',init))
    inside.delete(id)
    return 'default'
  }
  if(old&&old!==over)old.emit(new Event('pointerleave',init))
  inside.set(id,over)
  if(type==='pointerdown'){
    if(menu.box&&!menu.box.contains(hit)){menu.close();return cursor(over)}
    pressed.set(id,hit)
    // A finger keeps reporting to the element it came down on.
    if(pointerType==='touch')captured.set(id,hit)
    native.hover(handle(hit),1)
    const field=hit.closest('input,select')
    if(field&&!field.disabled){
      field.focus()
      const kind=field.getAttribute('type')
      if(field.localName==='select')menu.open(field)
      else if(kind==='range'){ranged=field;slide(x)}
      else if(kind!=='checkbox')native.caret(handle(field),x)
    }else if(!hit.closest('button'))document.activeElement.blur()
    const control=hit.closest('button')
    if(control?.disabled)return cursor(hit)
  }
  if(ranged&&type==='pointermove')slide(x)
  send(over,type,init)
  if(type==='pointerup'||type==='pointercancel'){
    captured.delete(id)
    // Nothing stays hovered once a finger is gone.
    const touch=pointerType==='touch'
    native.hover(touch?0:handle(hit),2)
    if(touch){over.emit(new Event('pointerleave',init));inside.delete(id)}
    if(ranged){ranged.dispatchEvent(new Event('change'));ranged=undefined}
    const down=pressed.get(id)
    pressed.delete(id)
    if(type==='pointerup'&&down){
      // The click goes to the nearest common ancestor.
      let common=down
      while(common&&!common.contains(hit))common=common.parentNode
      const control=common?.closest('button')
      if(common&&!control?.disabled)common.click({x,y,clientX:x,clientY:y})
    }
  }
  return cursor(over)
}
const cursor=el=>native.cursor(handle(el))

function slide(x){
  const el=ranged,r=el.getBoundingClientRect()
  const n=(name,v)=>Number(el.getAttribute(name)??v)
  const lo=n('min',0),hi=n('max',100),step=n('step',1)
  const t=Math.min(1,Math.max(0,(x-r.x-8)/(r.width-16)))
  const value=String(+(lo+Math.round(t*(hi-lo)/step)*step).toFixed(6))
  if(value===el.value)return
  el.value=value
  el.dispatchEvent(new Event('input'))
}

function wheel(x,y,deltaX,deltaY,bits=0){
  const target=under(x,y)
  const r=target.getBoundingClientRect()
  const event=new Event('wheel',{clientX:x,clientY:y,offsetX:x-r.x,offsetY:y-r.y,deltaX,deltaY,deltaMode:0,...shift(bits)})
  target.dispatchEvent(event)
  if(!event.defaultPrevented)native.scroll(handle(target),deltaX,deltaY)
}

// ---- Text ----
const typing=()=>{
  const el=document.activeElement
  return el.localName==='input'&&!['checkbox','range'].includes(el.getAttribute('type'))?el:undefined
}
let digits=''
function edit(el,change){
  const list=[...el.value],at=native.caretAt()
  const [value,caret]=change(list,at)
  if(value!==el.value){
    el.value=value
    native.setCaret(caret,'')
    el.dispatchEvent(new Event('input',{data:null}))
  }else native.setCaret(caret,'')
}
function clock(el,key){
  let [h,m]=(el.value||'00:00').split(':').map(Number)
  if(/^\d$/.test(key)){
    digits=(digits+key).slice(-4)
    if(digits.length<4)return true
    h=+digits.slice(0,2);m=+digits.slice(2);digits=''
    if(h>23||m>59)return true
  }else if(key==='ArrowUp'||key==='ArrowDown'){
    const t=(h*60+m+(key==='ArrowUp'?1:-1)+1440)%1440
    h=Math.floor(t/60);m=t%60
  }else return false
  el.value=String(h).padStart(2,'0')+':'+String(m).padStart(2,'0')
  el.dispatchEvent(new Event('input'));el.dispatchEvent(new Event('change'))
  return true
}
/** Committed text, including a finished Korean syllable. */
function text(value){
  const el=typing()
  if(!el)return false
  if(el.getAttribute('type')==='time')return [...value].every(c=>clock(el,c))
  edit(el,(list,at)=>[[...list.slice(0,at),value,...list.slice(at)].join(''),at+[...value].length])
  return true
}
/** Syllable under composition. Empty text ends it without a result. */
function compose(value){
  const el=typing()
  if(!el)return false
  native.setCaret(native.caretAt(),value)
  return true
}
/** The whole field as the system keyboard of a touch screen left it. */
function replace(value){
  const el=typing()
  if(!el||el.value===value)return false
  el.value=value
  native.setCaret([...value].length,'')
  el.dispatchEvent(new Event('input',{data:null}))
  if(el.getAttribute('type')==='time')el.dispatchEvent(new Event('change'))
  return true
}
/** The keyboard was closed. */
function done(){
  const el=typing()
  if(!el)return
  el.dispatchEvent(new Event('change'))
  el.blur()
}
/** Keys which act on a field, the list of a select, or the focus.
 * Returns whether the page should not see the key. */
function key(code,name,bits=0){
  if(menu.box)return menu.key(name),true
  const el=typing()
  const enter=name==='Enter'||name===' '&&!el
  const focus=document.activeElement
  if(!el){
    if(focus.localName==='select'&&(enter||name==='ArrowDown'||name==='ArrowUp')){menu.open(focus);return true}
    if(name==='Tab'&&document.querySelector('dialog[open],#seoul:not([hidden])')){step(bits&1?-1:1);return true}
    if(enter&&focus.closest('button')&&focus.hasAttribute('data-focus-ring')){focus.click({detail:0});return true}
    return false
  }
  if(name==='Tab'){step(bits&1?-1:1);return true}
  if(name==='Escape')return false
  if(el.getAttribute('type')==='time')return clock(el,name)||/^Key|^Digit|^Space/.test(code)
  const moves={ArrowLeft:(l,at)=>[l.join(''),Math.max(0,at-1)],ArrowRight:(l,at)=>[l.join(''),Math.min(l.length,at+1)],
    Home:l=>[l.join(''),0],End:l=>[l.join(''),l.length],ArrowUp:l=>[l.join(''),0],ArrowDown:l=>[l.join(''),l.length],
    Backspace:(l,at)=>bits&8?[l.slice(at).join(''),0]:[[...l.slice(0,Math.max(0,at-1)),...l.slice(at)].join(''),Math.max(0,at-1)],
    Delete:(l,at)=>[[...l.slice(0,at),...l.slice(at+1)].join(''),at]}
  if(moves[name]){edit(el,moves[name]);return true}
  if(name==='Enter'){
    el.dispatchEvent(new Event('change'))
    return true
  }
  return !(bits&10)
}
function step(by){
  const root=[...document.querySelectorAll('dialog[open]')].at(-1)??document.body
  const list=root.querySelectorAll('button,input,select,a[href]').filter(e=>!e.disabled&&e.getBoundingClientRect().width)
  if(!list.length)return
  const old=document.activeElement
  old.removeAttribute('data-focus-ring')
  const next=list[(list.indexOf(old)+by+list.length)%list.length]
  next.setAttribute('data-focus-ring','')
  next.focus()
  next.scrollIntoView({block:'nearest'})
}

// ---- The list of a select ----
const menu={
  box:undefined,select:undefined,at:0,
  open(select){
    this.close()
    const r=select.getBoundingClientRect(),options=select.options
    // A finger needs taller rows, and a phone has no room at its edges.
    const coarse=matchMedia('(pointer:coarse)').matches,row=coarse?44:24,edge=coarse?innerHeight*.08:8
    const box=document.createElement('div')
    box.id='native-menu'
    this.at=Math.max(0,select.selectedIndex)
    for(const [i,o] of options.entries()){
      const item=document.createElement('div')
      item.textContent=o.textContent
      item.setAttribute('aria-selected',String(i===this.at))
      item.onclick=()=>this.pick(i)
      box.append(item)
    }
    // Like the system, put the current row over the control.
    const tall=Math.min(innerHeight-edge*2,options.length*row+12)
    const top=Math.min(innerHeight-edge-tall,Math.max(edge,r.y+r.height/2-6-(this.at+.5)*row))
    box.setAttribute('style',`left:${Math.max(8,r.x-6)}px;top:${top}px;width:${r.width+12}px;height:${tall}px`)
    box.setAttribute('open','')
    document.body.append(box)
    call(26,box.id_,1)
    this.box=box;this.select=select
    box.children[this.at]?.scrollIntoView({block:'nearest'})
  },
  close(){this.box?.remove();this.box=this.select=undefined},
  pick(i){
    const {select}=this
    this.close()
    if(!select||i===select.selectedIndex)return
    select.selectedIndex=i
    select.dispatchEvent(new Event('input'));select.dispatchEvent(new Event('change'))
  },
  key(name){
    if(name==='Escape'||name==='Tab')return this.close()
    if(name==='Enter'||name===' ')return this.pick(this.at)
    const by={ArrowDown:1,ArrowUp:-1}[name]
    if(!by)return
    const items=this.box.children
    items[this.at]?.setAttribute('aria-selected','false')
    this.at=Math.min(items.length-1,Math.max(0,this.at+by))
    items[this.at].setAttribute('aria-selected','true')
    items[this.at].scrollIntoView({block:'nearest'})
  }
}

globalThis.ui={pointer,wheel,text,compose,replace,done,key,flush:flushCanvases,revision:domRevision,
  get typing(){return !!typing()||!!menu.box}}
