// Entry of the bundle. Evaluate once per context after defining __native,
// then call globalThis.game from the native event loop.
import {tick,errors,drain,layout,media,setVoices,spoken,win,pending} from './page.js'
import {Event,domRevision,fromHandle,handle,snapshot} from './dom.js'
import {current} from './game.js'
import {state} from './state.js'
import {useWorld} from './world.js'
import {prefs} from '../../../../src/ui.ts'
import '../../../../src/seoul/main.ts'

const modifiers=bits=>({shiftKey:!!(bits&1),ctrlKey:!!(bits&2),altKey:!!(bits&4),metaKey:!!(bits&8)})
const find=target=>typeof target==='number'?fromHandle(target):document.querySelector(target)
const dialog=()=>[...document.querySelectorAll('dialog')].findLast(d=>d.open)

globalThis.game={
  tick,errors,drain,setVoices,spoken,pending,useWorld,prefs,
  get current(){return current},
  /** Physical key by DOM code. Returns whether the page consumed it. */
  key(code,down,repeat=false,bits=0){
    const event=new Event(down?'keydown':'keyup',{code,key:code==='Escape'?'Escape':'',repeat,...modifiers(bits)})
    const open=dialog()
    if(down&&open&&code==='Escape'){open.close();return true}
    if(down)globalThis.onkeydown?.(event)
    win.emit(event)
    return event.defaultPrevented
  },
  /** Mouse on the driving view, in CSS pixels. */
  pointer(type,x,y,buttons=0,id=1,pointerType='mouse'){
    document.querySelector('#view')?.dispatchEvent(new Event(type,
      {clientX:x,clientY:y,offsetX:x,offsetY:y,buttons,button:0,pointerId:id,pointerType}))
  },
  wheel(x,y,deltaX,deltaY,bits=0){
    document.querySelector('#view')?.dispatchEvent(new Event('wheel',
      {clientX:x,clientY:y,offsetX:x,offsetY:y,deltaX,deltaY,deltaMode:0,...modifiers(bits)}))
  },
  /** Pointer events of a control. Released pointers are reported to the window. */
  press(target,type,x=0,y=0,id=1,pointerType='mouse'){
    const event=new Event(type,{offsetX:x,offsetY:y,clientX:x,clientY:y,button:0,buttons:1,pointerId:id,pointerType})
    const el=find(target)
    if(el?.disabled&&type==='pointerdown')return
    el?.dispatchEvent(event)
    if(!event.stopped)win.emit(event)
  },
  /** A finished click, or the activation of a button without a pointer. */
  click(target,detail=1,x=0,y=0){
    const el=find(target)
    el?.click({detail,offsetX:x,offsetY:y})
    return !!el
  },
  /** New value of a form field, as if entered by the user. */
  set(target,value){
    const el=find(target)
    if(!el||el.disabled)return false
    if(el.getAttribute('type')==='checkbox')el.checked=value
    else el.value=value
    el.focus()
    el.dispatchEvent(new Event('input'))
    el.dispatchEvent(new Event('change'))
    return true
  },
  blur(){win.emit(new Event('blur'))},
  visibility(visible){
    document.hidden=!visible
    document.onvisibilitychange?.()
  },
  resize(width,height,ratio=1,touch=false){
    Object.assign(globalThis,{innerWidth:width,innerHeight:height,devicePixelRatio:ratio})
    media.touch=touch
    win.emit(new Event('resize'))
  },
  layout(target,x,y,width,height){
    const el=find(target)
    if(el)layout(el,x,y,width,height)
  },
  state:()=>JSON.stringify(state(current)),
  /** The page for the native UI. Null when nothing changed since `seen`. */
  page(seen=-1){
    const revision=domRevision()
    if(revision===seen)return null
    const focus=document.activeElement
    return JSON.stringify({revision,focus:handle(focus),root:snapshot(document.body)})
  }
}
