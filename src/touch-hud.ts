import type {Simulation} from './simulation.ts'
import type {NotchAction} from './seoul/driving-keys.ts'
import {icon,identityNotice,prefs,type Icon} from './ui.ts'
import {tr} from './i18n.ts'

/** Phones and tablets, including a 13-inch iPad held sideways. */
export const touchScreen=()=>matchMedia('(pointer:coarse) and (max-width:1400px)').matches

// Service range on the lever. Emergency is past a detent, not the next step.
const top=5,bottom=-8
const longPress=300,detent=1.6,detentHold=180,idleAfter=4000,sheetIdle=9000

export interface HandleHost {
  /** Move the controller to an absolute step. */
  notch:(n:number)=>void
  /** One step now, then repeat until release(). */
  press:(action:NotchAction)=>void
  step:(action:NotchAction)=>void
  release:()=>void
  hint:(text:string)=>void
}
interface Grip {id:number;y:number;base:number;act?:string;moved:boolean;held:boolean;past:boolean}
type Sheet='views'|'cab'|'menu'

const tile=(attrs:string,label:string,ic:Icon|'',title=label)=>
  `<button type="button" class="tile" ${attrs} title="${title}" aria-label="${title}" data-label="${label}">${ic?icon(ic,20):''}</button>`
const ghost=(sheet:Sheet,label:string,ic:Icon)=>
  `<button type="button" class="ghost" data-sheet="${sheet}" aria-expanded="false" aria-controls="sheet-${sheet}" aria-label="${label}">${icon(ic,22)}<span>${label}</span></button>`

/** The ids and data attributes match the desktop HUD, so one update() feeds
 * both. Only the next stop, speed and controller are drawn while running. */
export function touchHTML(sim:Simulation,views:readonly (readonly [string,string,string,Icon])[]){
  const desk=/^K[2-8]/.test(sim.plan.line.code)
  return `
    <div class="game-top">
      <div class="trip-context">
        <button class="trip" data-act="line" title="${tr('停車駅と走行位置','Stops and current position (L)')}">
          <div class="trip-title"></div>
          <div class="next-stop"><span id="when"></span><b id="next-name"></b><small id="next-id"></small><em id="meters"></em></div>
          <div id="journey-progress"><i></i></div>
          <div id="drive-guide" hidden>
            <div id="guide-pass" hidden><span>통과</span><b id="pass-name"></b><span id="pass-distance"></span><time id="pass-time"></time></div>
            <div id="guide-limit" hidden><span id="limit-kind"></span><b id="upcoming-limit"></b><strong id="limit-notice" role="status"></strong><span id="limit-distance"></span></div>
          </div>
        </button>
        <div class="identity-notice hud-identity"><time id="watch"></time><span id="hud-operator"></span>${identityNotice()}
          <span id="fps" hidden></span></div>
      </div>
      ${ghost('menu','메뉴','Ellipsis')}
    </div>
    <div class="drive-bottom seoul-controls">
      <div class="cues">
        <div id="leg-score" hidden></div>
        <div id="state-pill"><i></i><span id="state-label" role="status"></span></div>
        ${sim.changeover?`<div id="change-alert" hidden>
          <div><span id="change-location"></span><b id="change-distance"></b></div>
          <strong id="change-notice" role="status"></strong></div>`:''}
        <div id="hint"></div>
        <div id="in-car" hidden>
          <button data-act="prev-car" aria-label="앞 차량">${icon('ChevronLeft',20)}</button><span id="car-id"></span>
          <button data-act="next-car" aria-label="뒤 차량">${icon('ChevronRight',20)}</button><button data-act="seat" id="sit"></button>
        </div>
        <div class="context"></div>
      </div>
      <div id="flight" role="group" aria-label="카메라 조작" hidden></div>
      <div class="speedo">
        <strong id="kmh">0</strong>
        <div class="speed-limit" title="제한 속도 (km/h)"><span id="limit"></span></div>
        <svg viewBox="0 0 100 3" preserveAspectRatio="none" aria-hidden="true"><path d="M0 1.5H100"/><path id="gauge-fill" d="M0 1.5H100" pathLength="100"/></svg>
        <div id="guidance"><span>목표 <b id="ideal"></b></span><span id="braking"></span></div>
      </div>
      <div class="thumb-row">${ghost('views','시점','Camera')}${ghost('cab','운전대','Gamepad2')}</div>
    </div>
    <div id="driver" class="keys-drive" role="group" aria-label="주간제어기">
      <button data-act="power" aria-label="역행 쪽으로 한 단계">${icon('ChevronUp',20)}</button>
      <button data-act="neutral" aria-label="노치 N 타행"><i>N</i></button>
      <button data-act="brake" aria-label="제동 쪽으로 한 단계">${icon('ChevronDown',20)}</button>
      <button data-act="emergency" aria-label="비상제동 · 길게 누르기"><i>비상</i></button>
      <div class="knob" aria-hidden="true"><b id="notch">N</b></div><span id="brake-kind" class="unseen"></span>
    </div>
    <div class="sheet" id="sheet-views" role="group" aria-label="시점 선택" hidden><div class="views">
      ${views.map(([key,ja,en,ic])=>tile(`data-view="${key}"`,tr(ja,en),ic)).join('')}
      ${desk?tile('id="desk-view" data-act="dispatch"','열차 위치','LocateFixed','열차 위치·시각표'):''}
      ${tile('data-view="drone"','드론','Drone')}${tile('data-view="free"','자유','Move')}${tile('data-view="glide"','비행','Navigation')}
    </div></div>
    <div class="sheet console" id="sheet-cab" role="group" aria-label="운전대" hidden>
      <button id="mode-swap" data-act="swap"></button>
      <div id="reverser" role="group" aria-label="역전기 · 정차 후 N이나 제동에서 전환">
        <button data-act="forward">전진</button><button data-act="direction-neutral">중립</button><button data-act="reverse">후진</button></div>
      <div class="departure-keys"><button class="key-action" data-act="door" id="door"></button><button class="key-action" data-act="ato" id="ato" hidden></button></div>
      <div id="cab-aux">
        ${tile('data-act="door-auto"','자동문','DoorOpen')}${tile('data-act="headlight"','전조등','Sun')}
        ${tile('data-act="foglight"','안개등','CloudFog')}${tile('data-act="assist" id="assist"','제동 보조','CircleCheck')}
      </div>
      <div id="brake-blend" role="group" aria-label="최대 상용제동 대비 제동량">
        <span id="regen-state"></span><b id="regen-level"></b><span>공기 제동</span><b id="air-level"></b>
        <button data-act="regen">회생 <span id="regen-action"></span></button>
      </div>
      ${sim.changeover?`<div id="changeover" role="group" aria-label="전원·신호 절환">
        <button data-act="switch-power" disabled>전원 <b id="supply"></b></button>
        <button data-act="switch-signal" disabled>신호 <b id="signal-system"></b></button></div>`:''}
      <button id="ride-info" data-act="line"></button><button id="follow" data-act="follow" hidden></button>
    </div>
    <div class="sheet game-buttons" id="sheet-menu" role="group" aria-label="메뉴" hidden>
      ${tile('data-act="pause"','일시 정지','Pause')}
      <button type="button" class="tile" id="time-rate" data-act="speed" aria-label="시간 배속" data-label="배속">1×</button>
      <button type="button" class="tile sound" data-do="sound" aria-label="소리 전환" data-label="소리">${icon(prefs.muted?'VolumeOff':'Volume2',19)}</button>
      ${tile('data-act="chart"','지도','MapIcon','노선도에서 위치 보기')}${tile('data-act="line"','정차역','Route')}
      ${tile('data-act="settings"','설정','Settings')}${tile('data-act="help"','도움말','CircleHelp')}
      ${document.fullscreenEnabled?tile('data-act="full"','전체 화면','Fullscreen'):''}
      ${tile('data-act="hide"','계기 숨김','EyeOff')}
    </div>`
}

/** Sheets, fading labels and the one-thumb master controller. */
export class TouchHud {
  private root:HTMLElement
  private sim:Simulation
  private host:HandleHost
  private abort=new AbortController()
  private lever:HTMLElement
  private idle=0
  private closing=0
  private cabOpen=false
  private timer=0
  private grip?:Grip
  private homes:[HTMLElement,HTMLElement,()=>boolean][]=[]
  constructor(root:HTMLElement,sim:Simulation,host:HandleHost){
    this.root=root;this.sim=sim;this.host=host
    const q=<T extends HTMLElement>(s:string)=>root.querySelector<T>(s)!
    const signal=this.abort.signal
    this.lever=q('#driver')
    const context=q('.context')
    // These appear by the thumb only when the train can act on them.
    const still=()=>sim.mode==='drive'&&sim.phase!=='driving'
    const move=(selector:string,when:()=>boolean)=>{
      const el=root.querySelector<HTMLElement>(selector)
      if(!el)return
      const home=document.createComment('')
      el.before(home)
      this.homes.push([el,context,when])
      this.back.set(el,home)
    }
    move('#reverser',()=>sim.mode==='drive'&&!sim.speed&&(sim.phase==='missed'||sim.reverser!==1&&sim.phase!=='open'))
    move('#changeover',()=>sim.mode==='drive'&&!!sim.changeover?.notice)
    move('#door',()=>still()&&['open','stopped'].includes(sim.phase))
    move('#ato',()=>sim.mode==='drive'&&(sim.ato||sim.atoAvailable&&sim.phase==='closed'&&!sim.buzzer))
    root.addEventListener('pointerdown',e=>this.touched(e),{signal,capture:true})
    root.addEventListener('click',e=>{
      const target=e.target as Element
      if(target.closest('#incident-tools'))return
      const toggle=target.closest<HTMLElement>('[data-sheet]')
      if(toggle)this.open(toggle.getAttribute('aria-expanded')==='true'?undefined:toggle.dataset.sheet as Sheet)
      else if(target.closest('#sheet-menu')&&!target.closest('.sound,#time-rate'))this.open()
      else if(target.closest('#desk-view,[data-view]'))this.open('views',3200)
    },{signal})
    const canvas=q('#view')
    let start:[number,number,number]|undefined
    canvas.addEventListener('pointerdown',e=>{start=[e.clientX,e.clientY,e.timeStamp]},{signal})
    canvas.addEventListener('pointerup',e=>{
      if(start&&Math.hypot(e.clientX-start[0],e.clientY-start[1])<9&&e.timeStamp-start[2]<300)this.wake()
      start=undefined
    },{signal})
    const lever=this.lever
    lever.addEventListener('pointerdown',e=>this.grab(e),{signal})
    lever.addEventListener('pointermove',e=>this.drag(e),{signal})
    lever.addEventListener('pointerup',e=>this.drop(e),{signal})
    for(const name of ['pointercancel','lostpointercapture'] as const)
      lever.addEventListener(name,e=>{if(this.grip?.id===e.pointerId)this.cancel()},{signal})
    // A finger has already acted on release. Leave keyboard and screen reader
    // activation, which has no pointer, to the common action handler.
    lever.addEventListener('click',e=>{if(e.detail)e.stopPropagation()},{signal,capture:true})
    this.wake(8000)
  }
  private back=new Map<HTMLElement,Comment>()
  private touched(e:PointerEvent){
    if((e.target as Element).id==='view'){this.open();return}
    // Waking adds a line above these. Do not move one out from under a tap.
    if(!(e.target as Element).closest('.context,#in-car,#flight,#branch-choice'))this.wake()
    if(this.closing)this.scheduleClose(sheetIdle)
  }
  /** Show names and secondary readings for a moment after a tap. */
  wake(ms=idleAfter){
    this.root.classList.add('awake')
    clearTimeout(this.idle)
    this.idle=window.setTimeout(()=>this.settle(),ms)
  }
  settle(){clearTimeout(this.idle);this.root.classList.remove('awake')}
  private open(name?:Sheet,ms=sheetIdle){
    for(const el of this.root.querySelectorAll<HTMLElement>('.sheet'))el.hidden=el.id!=='sheet-'+name
    for(const el of this.root.querySelectorAll<HTMLElement>('[data-sheet]'))el.setAttribute('aria-expanded',String(el.dataset.sheet===name))
    this.root.classList.toggle('sheet-open',!!name&&name!=='menu')
    this.cabOpen=name==='cab'
    this.update()
    clearTimeout(this.closing);this.closing=0
    if(name)this.scheduleClose(ms)
  }
  private scheduleClose(ms:number){
    clearTimeout(this.closing)
    this.closing=window.setTimeout(()=>this.open(),ms)
  }
  private grab(e:PointerEvent){
    if(this.grip||e.button!==0)return
    e.preventDefault()
    this.lever.setPointerCapture(e.pointerId)
    const button=(e.target as Element).closest<HTMLButtonElement>('button')
    const act=button?.disabled?undefined:button?.dataset.act
    const grip:Grip=this.grip={id:e.pointerId,y:e.clientY,base:this.sim.ato?0:this.sim.notch,act,moved:false,held:false,past:false}
    this.lever.classList.add('gripped')
    if(act==='power'||act==='brake')this.timer=window.setTimeout(()=>{grip.held=true;this.host.press(act)},longPress)
    if(act==='emergency'){
      this.lever.classList.add('arming')
      this.timer=window.setTimeout(()=>{grip.held=true;this.emergency()},longPress)
    }
  }
  private drag(e:PointerEvent){
    const grip=this.grip
    if(!grip||grip.id!==e.pointerId)return
    const dy=e.clientY-grip.y
    if(grip.held){
      // A thumb that rested first can still pull. Stop repeating and carry on
      // from the step it reached.
      if(Math.abs(dy)<8)return
      this.host.release()
      const past=this.sim.notch===-9
      Object.assign(grip,{held:false,moved:true,past,y:e.clientY,base:past?bottom-2:this.sim.notch})
      return
    }
    if(!grip.moved){
      if(Math.abs(dy)<8)return
      grip.moved=true
      clearTimeout(this.timer)
      this.lever.classList.remove('arming')
    }
    const step=parseFloat(getComputedStyle(this.lever).getPropertyValue('--step'))||13
    const raw=grip.base-dy/step
    const past=raw<bottom-detent
    if(past!==grip.past){
      grip.past=past
      clearTimeout(this.timer)
      this.lever.classList.toggle('arming',past)
      if(past)this.timer=window.setTimeout(()=>this.emergency(),detentHold)
    }
    // Emergency stays applied until the finger pulls back above the detent.
    if(past&&this.sim.notch===-9)return
    const next=Math.max(bottom,Math.min(top,Math.round(raw)))
    if(next!==this.sim.notch)this.host.notch(next)
  }
  private drop(e:PointerEvent){
    const grip=this.grip
    if(!grip||grip.id!==e.pointerId)return
    const {act}=grip,tap=!grip.moved&&!grip.held
    this.cancel()
    if(!tap)return
    if(act==='power'||act==='brake')this.host.step(act)
    else if(act==='neutral')this.host.notch(0)
    else if(act==='emergency')this.host.hint('비상제동은 길게 누르거나 레버를 끝까지 당기세요.')
  }
  cancel(){
    clearTimeout(this.timer)
    this.grip=undefined
    this.lever.classList.remove('gripped','arming')
    this.host.release()
  }
  private emergency(){
    this.lever.classList.remove('arming')
    this.host.notch(-9)
  }
  update(){
    const {sim,root}=this
    for(const [el,context,when] of this.homes){
      const here=el.parentElement===context
      // An open cab sheet holds every switch, so nothing is left beneath it.
      if((!this.cabOpen&&when())===here)continue
      if(here)this.back.get(el)!.after(el)
      else context.append(el)
    }
    this.lever.style.setProperty('--at',String(sim.notch===-9?bottom-2:sim.notch))
    root.classList.toggle('approach',sim.mode==='drive'&&sim.phase==='driving'&&sim.remaining<sim.brakingDistance*1.6+60)
  }
  dispose(){
    this.abort.abort();this.cancel()
    clearTimeout(this.idle);clearTimeout(this.closing)
    this.root.classList.remove('awake','approach','sheet-open')
  }
}
/** Short pulses where the browser has them. iOS Safari does not. */
export function haptic(n:number){
  navigator.vibrate?.(n===-9?[45,25,45]:n===0?[14]:6)
}
