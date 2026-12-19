// Entry of the bundle. Evaluate once per context after defining native,
// then call globalThis.game from the native event loop.
import {tick,errors,drain,layout,media,notifyResized,setFullscreen,setVoices,spoken,win,pending} from './page.js'
import {Event,domRevision,fromHandle,handle,snapshot} from './dom.js'
import {current} from './game.js'
import {state} from './state.js'
import {useWorld} from './world.js'
import {routes} from '../../../../src/seoul/network.ts'
import {prefs} from '../../../../src/ui.ts'
import '../../../../src/seoul/main.ts'

const modifiers=bits=>({shiftKey:!!(bits&1),ctrlKey:!!(bits&2),altKey:!!(bits&4),metaKey:!!(bits&8)})
const find=target=>typeof target==='number'?fromHandle(target):document.querySelector(target)
const dialog=()=>[...document.querySelectorAll('dialog')].findLast(d=>d.open)

const tunes=new Map()
globalThis.game={
  tick,errors,drain,setVoices,spoken,pending,useWorld,prefs,notifyResized,setFullscreen,
  get current(){return current},
  /** Station codes offered for boarding, by service. */
  catalog(){
    return Object.fromEntries(Object.keys(routes).map(code=>{
      this.depart(code,1,'','none')
      return [code,[...document.querySelector('#station').options].map(o=>o.textContent.split('\u3000')[0])]
    }))
  },
  /** Fill in the start screen and leave. False if the form can't offer it. */
  depart(code,dir,station,mode){
    const main=document.querySelector(`[data-key="${code.slice(0,2)}"]`)
    if(main)main.click()
    else if(!this.set('#regional',code.slice(0,2)))return false
    if(!this.set('#route',code)||document.querySelector('#route').value!==code)return false
    // The return trip of the Line 6 loop starts at the second Eungam.
    const options=[...document.querySelector('#station').options].filter(o=>o.textContent.startsWith(station+'\u3000'))
    const option=dir<0?options.at(-1):options[0]
    if(!option)return false
    this.set('#station',option.value)
    const button=document.querySelector(`#direction [data-dir="${dir}"]`)
    if(button.disabled)return false
    button.click()
    if(mode!=='none')this.click('#'+mode)
    return true
  },
  /** Sound and speech messages since the last call, as JSON. The samples
   * of a melody are fetched separately with tune(). */
  sounds(){
    const list=drain()
    for(const m of list)if(m.type==='music'){
      tunes.set(m.id,m.channels)
      delete m.channels
    }
    return JSON.stringify(list)
  },
  /** Left and right samples one after the other, f32. */
  tune(id){
    const channels=tunes.get(id)
    tunes.delete(id)
    if(!channels)return new ArrayBuffer(0)
    const all=new Float32Array(channels[0].length*channels.length)
    channels.forEach((c,i)=>all.set(c,i*c.length))
    return all.buffer
  },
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
