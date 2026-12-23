import {loadDynamics} from './seoul/dynamics.ts'
import {NotchHold,nextNotch,notchKeys,type NotchAction} from './seoul/driving-keys.ts'
import {handleLayout} from './train/handle-layout.ts'
import {environmentalStart,environmentKey} from './seoul/environment.ts'
import type {Network,Journey,Vehicle} from './lines.ts'
import type {Mode} from './simulation.ts'
export interface Host {
  tracks?:Tracks
  branch?:(sim:Simulation)=>void
  back:()=>void
  chart:(line:Journey['line'],d:number,dir:Journey['dir'])=>void
  restart:(mode:Mode,plan:Journey)=>void
  help:()=>void
  settings:()=>void
  message:(text:string)=>void
  full:()=>void
  sound:()=>void
  vehicles:()=>{vehicles:Vehicle[];now:number}
  /** Keep this moment to go on from later, or if undefined none any more. */
  keep?:(sim:Simulation|undefined,look:Look)=>void
  /** The moment to begin with, standing still. */
  saved?:Saved
}
import {restore,settle,type Look,type Saved} from './seoul/saved.ts'
import {flightKey,type FlightMode} from './scene/flight.ts'
export type CameraType=FlightMode|'cab'|'passenger'|'window'|'exterior'|'front'|'side'|'top'|'scene'

import {loadTracks,Course,type Tracks} from './course.ts'
import {Simulation} from './simulation.ts'
import {RailWorld} from './scene/world.ts'
import {RailAudio} from './audio.ts'
import {Hud,incidentViews,views} from './hud.ts'
import {haptic} from './touch-hud.ts'
import {$,prefs,toast,savePrefs} from './ui.ts'
import {isKorean,tr} from './i18n.ts'
import './hud.css'
import './touch-hud.css'

/** Own one local copy of a service. A later live observation must never
 * teleport a player or silently change their braking distance. */
export class Game {
  audioContext?:AudioContext
  private audio:RailAudio
  private net:Network
  private plan:Journey
  private mode:Mode
  private host:Host
  private game:HTMLElement
  private sim!:Simulation
  private world!:RailWorld
  private hud!:Hud
  private stage:'loading'|'on'|'pause'|'route'|'chart'|'finish'|'off'='loading'
  private keys=new Set<string>()
  private flightTouches=new Map<number,string>()
  /** Pressed since the last frame. A quick tap may be over before the next. */
  private flightTaps=new Set<string>()
  /** How often each was pressed since the last frame, and what that frame held. */
  private flightPresses=new Map<string,number>()
  private flightWas=new Set<string>()
  private clearInput(){
    this.world?.releaseMouse()
    this.keys.clear()
    this.hold.release()
    this.hud?.touch?.cancel()
    this.flightTouches.clear()
    this.flightTaps.clear()
    this.flightPresses.clear()
  }
  private flyingHeld=(key:string)=>{
    if(this.flightTaps.has(key))return true
    for(const code of this.keys)if(flightKey(this.world.mode,code)===key)return true
    for(const held of this.flightTouches.values())if(held.split(' ').includes(key))return true
    return false
  }
  /** People take off and land by themselves, which changes the view. */
  private moveFlight(dt:number,held:(key:string)=>boolean){
    const {mode}=this.world
    this.world.moveFlight(dt,held)
    if(this.world.mode!==mode)this.hud.view(this.world.mode,this.world.car)
  }
  /** The keys of a frame. Pressed twice before a slow frame counts as twice. */
  private stepFlight(dt:number){
    let left=dt
    const slice=dt*.01,held=this.flyingHeld,counted=['up','forward','crouch']
    for(const key of counted){
      const presses=Math.min(this.flightPresses.get(key)??0,3)
      for(let i=0;i<presses;i++){
        if(i>0||this.flightWas.has(key)){this.moveFlight(slice,k=>k!==key&&held(k));left-=slice}
        if(i<presses-1){this.moveFlight(slice,held);left-=slice}
      }
    }
    this.moveFlight(left,held)
    // A frame without time moves nobody. The tap waits for the next.
    if(!(dt>0))return
    this.flightWas.clear()
    for(const key of counted)if(held(key))this.flightWas.add(key)
    this.flightTaps.clear()
    this.flightPresses.clear()
  }
  private pressFlight(key:string){
    this.flightTaps.add(key)
    this.flightPresses.set(key,(this.flightPresses.get(key)??0)+1)
  }
  private abort=new AbortController()
  private raf=0
  private last=0
  private rate=1
  private lastUiTime=0
  private unloading=0
  private lastObservation=-500
  private hold=new NotchHold()
  /** Earlier moments of the drive, one a second, to go back to. */
  private past:Simulation[]=[]
  /** Seconds since a derailed train has come to rest. */
  private after=0
  /** When this moment was kept last, on the clock of the frames. */
  private keptAt=0
  /** The trip and how it is seen, for the report of a problem. */
  get now(){return this.sim&&this.world?{sim:this.sim,view:this.world.mode}:undefined}
  /** The page may be gone at any time without a word. */
  keep(){
    const s=this.sim,w=this.world
    if(!this.host.keep||!s?.brakes||s.derailment||s.phase==='end'||!['on','pause','route','chart'].includes(this.stage))return
    this.keptAt=this.last
    this.host.keep(s,{view:w.mode,car:w.car,sitting:w.sitting})
  }
  /** Where to go back to from a derailment that began at this time. */
  private before(began:number){
    // Early enough to brake, and before the warning if there was one.
    return this.past.findLast(p=>began-p.elapsed>=9&&p.derailRisk<.05)??this.past[0]
  }
  private remember(){
    const s=this.sim,last=this.past.at(-1)
    if(!s.brakes||s.mode!=='drive'||s.derailment||s.phase!=='driving'&&s.phase!=='closed')return
    if(last&&s.elapsed-last.elapsed<1)return
    this.past.push(s.snapshot())
    if(this.past.length>16)this.past.shift()
  }
  /** Take the controls again some seconds before the derailment. */
  private rewind(){
    const s=this.sim
    if(!s.derailment)return
    const to=this.before(s.derailment.began??s.elapsed)
    // Nothing to go back to so soon after the departure.
    if(!to){this.host.restart(s.mode,this.plan);return}
    this.past=this.past.slice(0,this.past.indexOf(to))
    s.restore(to)
    s.notch=0
    this.after=0;this.rate=1
    this.world.restore()
    this.audio.rewind(s)
    $('#pause-layer').hidden=true
    this.stage='on';this.last=performance.now()
    this.view('cab')
    this.hud.incident()
    this.hud.resetFps();this.hud.update(this.rate)
    toast(isKorean()?'탈선 전으로 돌아왔습니다. 속도를 줄이세요.':tr('脱線前に戻りました。減速してください。','Back before the derailment. Slow down.'),2600)
  }
  private skip(){
    const s=this.sim
    if(!s.derailment||this.stage!=='on')return
    s.step(s.derailment.duration)
  }
  private settingsKey=environmentKey(prefs)
  private timeKey=prefs.time+prefs.light
  constructor(net:Network,plan:Journey,mode:Mode,audio:AudioContext|undefined,host:Host){
    this.net=net;this.plan={...plan};this.mode=mode;this.host=host
    this.audioContext=audio;this.audio=new RailAudio(audio,plan.line)
    this.game=$('#game')
  }
  async open(){
    this.host.message(tr('線路を読み込み中','Loading tracks'))
    const initAudio=this.audio.init()
    const dynamics=this.plan.line.code.startsWith('K')?loadDynamics():Promise.resolve('js')
    const tracks=this.host.tracks??await loadTracks()
    if(this.abort.signal.aborted)return
    this.sim=new Simulation(new Course(this.plan.line,this.plan.dir,tracks),this.plan,this.mode)
    if(this.plan.line.code.startsWith('K'))this.sim.environmentStart=environmentalStart(prefs,0,Date.now(),this.plan.service?.start)
    const {saved}=this.host
    if(saved){restore(this.sim,saved);settle(this.sim,saved,prefs,this.plan)}
    this.sim.driverAssist=prefs.assist
    this.sim.events=name=>{
      if(name==='derail'){
        this.rate=1
        this.clearInput()
        this.world.crash()
        this.world.switchTo('exterior')
        this.hud.view('exterior')
        this.hud.incident()
        this.hud.update(1)
        // Do not come back to the wreck.
        const to=this.before(this.sim.elapsed)?.snapshot()
        if(to){to.notch=0;this.host.keep?.(to,{view:'cab',car:0,sitting:false})}
      }
      if(name==='arrival'||name==='lock'||name==='miss'){this.hold.release();this.hud.touch?.cancel()}
      this.audio.event(name,this.sim)
      if(name==='arrival')this.hud.arrival()
      if(name==='arrival'||name==='depart')this.keptAt=-Infinity
    }
    this.hud=new Hud(this.game,this.sim,this.plan.service?(this.plan.service.start-32400)*1000:Date.now(),{
      notch:n=>this.setHandle(n),step:action=>this.stepHandle(action),
      press:action=>this.hold.press('lever',()=>this.stepHandle(action)),
      release:()=>this.hold.release('lever'),hint:text=>toast(text,1700)
    })
    this.world=new RailWorld($<HTMLCanvasElement>('#view'),this.sim,this.net,this.sim.mode==='ride'?'passenger':'cab',this.host.vehicles())
    this.hud.view(this.world.mode)
    this.world.onDrag=()=>{if(this.stage==='pause')this.world.render()}
    this.install()
    const [engine]=await Promise.all([dynamics,this.world.open(this.host.message),initAudio])
    if(!this.abort.signal.aborted)this.game.dataset.dynamics=engine
  }
  continueTrip(previous:Simulation){
    this.sim.results=previous.results.slice()
    this.sim.distanceTravelled=previous.distanceTravelled
    this.sim.environmentStart=previous.environmentStart
    this.sim.elapsed=previous.elapsed
    this.sim.continueAtStation(previous)
  }
  begin(){
    if(this.abort.signal.aborted)return
    this.stage='on';this.last=performance.now();this.hud.resetFps()
    this.hud.update(this.rate)
    this.host.branch?.(this.sim)
    this.frame(this.last)
    const look=this.host.saved?.look
    if(look){
      this.view(look.view)
      if(look.view==='passenger'||look.view==='window'){
        this.world.passengerChoice(look.car,look.sitting)
        this.hud.view(this.world.mode,this.world.car,this.world.sitting)
      }
      this.pause()
      this.world.render()
    }else this.keep()
    if(!this.audioContext||!this.audio.ready)toast(tr('音声を開始できませんでした。サウンド設定をご確認ください。','Audio couldn’t start. Check your sound settings.'))
  }
  private frame=(t:number)=>{
    if(this.stage==='off')return
    this.raf=requestAnimationFrame(this.frame)
    const dt=Math.max(0,(t-this.last)/1000)
    this.last=Math.max(t,this.last)
    // Keep the platform moving behind the results without changing trip time.
    if(this.stage==='finish'&&this.sim.brakes&&!this.sim.derailment&&prefs.passengers&&this.unloading<45){
      this.unloading+=Math.min(.2,dt)
      if(t-this.lastUiTime>=50){
        this.world.render(t,this.unloading)
        this.lastUiTime=t
      }
    }
    // Smoke, beacons and the camera go on behind the report.
    if(this.stage==='finish'&&this.sim.derailment){
      this.after+=Math.min(.2,dt)
      if(this.keys.size)this.adjustView(Math.min(.09,dt))
      this.world.render(t,this.after)
      if(t-this.lastUiTime>40){this.lastUiTime=t;this.playAudio()}
      return
    }
    if(this.stage!=='on')return
    // The integrator already substeps at 60 Hz. Consume the entire visible
    // frame interval, including a loading hitch. A long OS suspension is
    // a real pause, never an unseen drive past a station.
    if(dt>2){this.autoPause();return}
    const s=this.sim
    if(s.plan.train?.basis==='live'&&t-this.lastObservation>=300){
      const data=this.host.vehicles()
      s.observe(data.vehicles.find(v=>v.id===s.plan.train?.id),data.now,Date.now(),this.rate)
      this.lastObservation=t
    }
    if(this.keys.size)this.adjustView(Math.min(.09,dt))
    if(s.brakes)this.world.trackMouse(Math.min(.1,dt))
    if(this.world.flying){
      this.stepFlight(dt)
    }else if(this.keys.size){
      const n=(k:string)=>Number(this.keys.has(k))
      this.world.walk((n('KeyS')-n('KeyW'))*dt*1.57,(n('KeyD')-n('KeyA'))*dt)
    }
    const phase=s.phase
    this.remember()
    s.step(dt*this.rate)
    if(s.phase!==phase)this.host.branch?.(s)
    this.world.render(t)
    this.hud.frame(t)
    if(dt>0)this.world.checkContact()
    if(t-this.lastUiTime>40||dt===0){
      this.hud.update(this.rate);this.lastUiTime=t
      if(this.world.mode==='glide')this.hud.gliding(this.world.person)
      this.playAudio()
    }
    if(s.phase==='end')this.pause(true)
    else if(t-this.keptAt>=5000)this.keep()
  }
  private playAudio(){
    this.audio.oldChime=prefs.oldChime
    this.audio.captions=prefs.captions
    if(this.sim&&this.world)this.audio.update(this.sim,this.world.audioMode,this.stage!=='on'&&!(this.stage==='finish'&&this.sim.derailment),prefs.muted?0:prefs.volume*this.world.audibility,this.rate,this.world.listenerCar,this.world.traffic?.distance,this.after,prefs.quietDerail)
  }
  private install(){
    const signal=this.abort.signal
    const canvas=$('#view')
    canvas.addEventListener('pointermove',e=>{
      if(!prefs.mouseLook||!this.sim.brakes||this.stage!=='on'||e.pointerType!=='mouse'||e.buttons)return
      const r=canvas.getBoundingClientRect()
      this.world.followMouse((e.clientX-r.left)*2/r.width-1,(e.clientY-r.top)*2/r.height-1)
    },{signal})
    canvas.addEventListener('pointerleave',()=>this.world.followMouse(0,0),{signal})
    canvas.addEventListener('pointerdown',()=>this.world.followMouse(0,0),{signal})
    const resize=()=>{if(this.hud.layoutControls())this.hud.update(this.rate);this.world.resize();if(this.stage!=='loading')this.world.render()}
    window.addEventListener('resize',resize,{signal})
    window.addEventListener('keyup',e=>{
      this.keys.delete(e.code)
      this.hold.release(e.code)
    },{signal})
    window.addEventListener('blur',()=>{this.clearInput()},{signal})
    for(const event of ['pointerup','pointercancel','lostpointercapture'] as const)
      window.addEventListener(event,e=>{
        this.flightTouches.delete(e.pointerId)
        this.hold.release('pointer'+e.pointerId)
      },{signal})
    this.game.addEventListener('click',e=>{
      const button=(e.target as HTMLElement).closest<HTMLButtonElement>('button')
      if(!button||button.disabled)return
      button.blur()
      const {act,view,flight}=button.dataset
      if(flight&&this.stage==='on'&&this.world.flying){
        if(flight==='reset')this.world.reset()
        else if(e.detail===0)this.moveFlight(.16,k=>k===flight)
      }
      if(view&&this.stage!=='finish')this.view(view as CameraType)
      if(act==='brake'||act==='power'){
        // Pointer activation was handled on press. Keyboard and screen reader
        // clicks have no preceding pointerdown.
        if(e.detail===0)this.stepHandle(act)
      }else if(act)this.action(act)
    },{signal})
    // A thumb resting on the pad steers by sliding: past the edge of the
    // middle column it adds a sideways step, so forward turns into a diagonal.
    let steering:{id:number,left:DOMRect,back:DOMRect}|undefined
    this.game.addEventListener('pointermove',e=>{
      if(steering?.id!==e.pointerId||!this.flightTouches.has(e.pointerId))return
      const {left,back}=steering,ways:string[]=[]
      const side=e.clientX<back.left?'left':e.clientX>back.right?'right':''
      if(e.clientY<left.top)ways.push('forward')
      // A short screen has back in the same row as left and right.
      else if(e.clientY>left.bottom||back.top===left.top&&!side)ways.push('back')
      if(side)ways.push(side)
      this.flightTouches.set(e.pointerId,ways.join(' '))
    },{signal})
    this.game.addEventListener('pointerdown',e=>{
      const btn=(e.target as HTMLElement).closest<HTMLButtonElement>('button')
      if(btn?.dataset.flight&&this.stage==='on'&&this.world.flying){
        btn.setPointerCapture(e.pointerId)
        this.flightTouches.set(e.pointerId,btn.dataset.flight)
        this.pressFlight(btn.dataset.flight)
        const pad=btn.closest('.flight-pad.person')
        if(pad&&['forward','back','left','right'].includes(btn.dataset.flight))steering={id:e.pointerId,
          left:pad.querySelector('[data-flight=left]')!.getBoundingClientRect(),
          back:pad.querySelector('[data-flight=back]')!.getBoundingClientRect()}
        else if(steering?.id===e.pointerId)steering=undefined
        return
      }
      const act=btn?.dataset.act
      // The touch controller owns its pointer from press to release.
      if(btn?.closest('.touch-cab #driver'))return
      if(btn?.disabled||!act||!['brake','power'].includes(act))return
      if(e.button!==0||this.stage!=='on')return
      btn.setPointerCapture(e.pointerId)
      this.hold.press('pointer'+e.pointerId,()=>this.stepHandle(act as 'power'|'brake'))
    },{signal})
    this.game.addEventListener('contextmenu',e=>e.preventDefault(),{signal})
    $('#view').addEventListener('webglcontextlost',e=>{
      e.preventDefault();this.autoPause()
      toast(tr('3D 描画を中断しました。再開できない場合は、設定を軽量にしてやり直してください。','3D rendering stopped. If you can’t resume, lower the graphics quality in Settings and restart your trip.'),7000)
    },{signal})
  }
  private adjustView(dt:number,only?:string){
    const held=(k:string)=>Number(only?only===k:this.keys.has(k))
    const x=held('ArrowLeft')-held('ArrowRight'),y=held('ArrowUp')-held('ArrowDown')
    if(x||y)this.world.turnHead(x*.91*dt,y*.68*dt)
    const z=held('PageDown')-held('PageUp')
    if(z)this.world.moveCab(z*.49*dt)
    const wheel=held('Minus')-held('Equal')
    if(wheel)this.world.zoom(wheel*1010*dt)
  }
  private stepHandle(action:NotchAction){
    const s=this.sim
    if(this.stage!=='on'||s.derailment||s.mode!=='drive')return
    const line=s.course.line
    const n=nextNotch(s.ato?0:s.notch,action,handleLayout(line.code,line.train.number))
    if(s.brakes&&!s.tractionReady&&(action==='power'||action==='masterUp'))this.hold.release()
    this.setHandle(n)
  }
  private setHandle(n:number){
    const s=this.sim
    if(this.stage!=='on'||s.derailment||s.mode!=='drive')return
    const before=s.notch
    // A lever dragged past N stops there while traction is interlocked.
    if(n>0&&before<0&&s.brakes&&!s.tractionReady)n=0
    if(n!==before||s.ato)s.setNotch(n)
    if(this.hud.touch&&s.notch!==before)haptic(s.notch)
    this.hud.update(this.rate)
  }
  private changeDirection(direction:1|0|-1,direct=false){
    this.hold.release()
    const s=this.sim
    if(!(direct?s.selectReverser(direction):direction&&s.moveReverser(direction))){
      if(s.reverser!==direction)toast('정차 후 자동운전을 해제하고 노치를 N이나 제동에 놓으세요.',1700)
      return
    }
    this.hud.update(this.rate)
  }
  private view(mode:CameraType){
    this.world.switchTo(mode);this.hud.view(mode,this.world.car);this.clearInput();this.playAudio()
  }
  private speed(){this.rate=this.rate===1?2:this.rate===2?4:1;this.hud.update(this.rate)}
  private swap(){
    const s=this.sim
    const previous=s.mode
    s.switchMode()
    if(previous===s.mode){toast(s.phase==='missed'?'정차 범위까지 직접 후진하세요.':'후진 중에는 정차 후 승객 모드로 전환하세요.',1700);return}
    this.hud.mode();this.view(s.mode==='ride'?'passenger':'cab')
    this.hud.update(this.rate)
  }
  private action(k:string){
    const s=this.sim
    if(this.stage==='loading'||this.stage==='off')return
    this.hold.release()
    if(s.derailment&&!['pause','resume','restart','exit','settings','sound','full','help','rewind','skip'].includes(k))return
    switch(k){
      case 'pause':case 'resume':this.togglePause();return
      case 'exit':this.forget();this.host.back();return
      case 'rewind':this.rewind();return
      case 'skip':this.skip();return
      case 'chart':
        if(this.stage==='on'){
          this.stage='chart';this.clearInput();this.playAudio();this.keep()
          this.host.chart(s.course.line,s.course.chainage(s.position),s.course.dir)
        }
        return
      case 'line':this.route();return
      case 'route-close':this.resume();return
      case 'restart':this.host.restart(s.mode,this.plan);return
      case 'turn':this.host.restart(s.mode,{line:this.plan.line,start:s.final.i,dir:this.plan.dir===1?-1:1});return
      case 'settings':this.host.settings();return
      case 'help':this.host.help();return
      case 'full':this.host.full();return
      case 'sound':this.host.sound();return
    }
    if(this.stage!=='on')return
    switch(k){
      case 'hide':this.hud.toggle();break
      case 'prev-car':case 'next-car':case 'seat':{
        const car=this.world.car+(k==='prev-car'?-1:k==='next-car'?1:0)
        this.world.passengerChoice(car,k==='seat'?!this.world.sitting:this.world.sitting)
        this.hud.view(this.world.mode,this.world.car,this.world.sitting)
        break
      }
      case 'speed':this.speed();break
      case 'follow':
        s.followEnabled=!s.followEnabled
        if(s.followEnabled)this.rate=1
        this.lastObservation=-500
        break
      case 'swap':this.swap();break
      case 'assist':
        prefs.assist=!prefs.assist;s.driverAssist=prefs.assist;savePrefs()
        toast(prefs.assist?tr('ブレーキ補助をオンにしました','Brake assist on'):tr('ブレーキ補助をオフにしました','Brake assist off'),1800);break
      case 'dispatch':
        if(!/^K[2-8]/.test(s.plan.line.code))return
        this.view('cab');this.world.focusDispatch()
        $('#desk-view').setAttribute('aria-pressed','true')
        $('[data-view=cab]').setAttribute('aria-pressed','false')
        break
      case 'ato':s.operateATO();break
      case 'switch-power':s.switchPower();break
      case 'switch-signal':s.switchSignal();break
      case 'regen':s.toggleRegen();break
      case 'forward':this.changeDirection(1,true);return
      case 'direction-neutral':this.changeDirection(0,true);return
      case 'reverse':this.changeDirection(-1,true);return
      case 'door-auto':s.toggleAutoDoors();break
      case 'headlight':case 'foglight':{
        const on=s[k]=!s[k]
        toast((k==='headlight'?'전조등':'안개등')+(on?' 켜짐':' 꺼짐'),1200)
        break
      }
      case 'neutral':s.setNotch(0);break
      case 'emergency':s.setNotch(-9);break
      case 'door':
        if(s.mode==='ride')return
        if(!s.brakes&&(s.phase==='missed'||s.phase==='driving'))s.recover()
        else s.useDoor()
        break
    }
    this.hud.update(this.rate)
    if(k==='door')this.host.branch?.(s)
  }
  /** Control runs, except where Control and W would close the tab. */
  private sprinting(code:string){
    return this.world.flying&&this.world.mode!=='drone'&&/Mac|iPhone|iPad/.test(navigator.platform)&&!!flightKey(this.world.mode,code)
  }
  /** After a derailment the keys only move the camera. */
  private watch(ev:KeyboardEvent){
    const {code}=ev
    if(ev.ctrlKey&&!this.sprinting(code)||ev.metaKey||ev.altKey||this.stage!=='on'&&this.stage!=='finish')return
    if(code==='Backspace'&&!ev.repeat){ev.preventDefault();return this.rewind()}
    if(['ArrowLeft','ArrowRight','ArrowUp','ArrowDown','Minus','Equal'].includes(code)||this.world.flying&&flightKey(this.world.mode,code)){
      ev.preventDefault()
      this.keys.add(code)
      return
    }
    if(ev.repeat||this.stage!=='on')return
    if(code==='Enter'||code==='NumpadEnter'){ev.preventDefault();return this.skip()}
    if(/^(Digit|Numpad)[0-9]$/.test(code)){
      ev.preventDefault()
      const modes:CameraType[]=['glide','side','cab','passenger','window','exterior','front','top','drone','free']
      return this.view(modes[Number(code.slice(-1))])
    }
    if(code==='KeyV'){
      const cycle=incidentViews.map(v=>v[0])
      return this.view(cycle[(cycle.indexOf(this.world.mode)+1)%cycle.length])
    }
    if(code==='KeyR'){this.clearInput();this.world.reset()}
  }
  key(ev:KeyboardEvent){
    if(this.stage==='off'||this.stage==='loading')return
    const code=ev.code
    if(['Space','ArrowUp','ArrowDown','ArrowLeft','ArrowRight','Tab'].includes(code)&&code!=='Tab')ev.preventDefault()
    if(code==='Escape'||code==='KeyP'){
      if(!ev.repeat)this.togglePause()
      return
    }
    if(this.sim.derailment)return this.watch(ev)
    if(this.stage!=='on'||ev.ctrlKey&&!this.sprinting(code)||ev.metaKey||ev.altKey)return
    const flight=this.world.flying&&flightKey(this.world.mode,code)
    if(flight){
      ev.preventDefault()
      this.keys.add(code)
      if(ev.repeat)this.flightTaps.add(flight)
      else this.pressFlight(flight)
      return
    }
    if(this.sim.mode==='ride'&&['KeyW','KeyS','KeyA','KeyD'].includes(code)){
      this.keys.add(code);return
    }
    const seoul=this.plan.line.code.startsWith('K')
    if(seoul){
      if(!ev.repeat&&this.sim.mode==='drive'){
        const control:Record<string,string>={BracketLeft:'forward',Backslash:'direction-neutral',BracketRight:'reverse',KeyX:'door-auto'}
        if(control[code]){ev.preventDefault();return this.action(control[code])}
      }
      if(code==='KeyY'){
        if(ev.repeat)return
        prefs.mouseLook=!prefs.mouseLook;savePrefs()
        this.world.releaseMouse()
        toast('마우스 따라보기 '+(prefs.mouseLook?'켜짐':'꺼짐'),1200)
        return
      }
      if(code==='F3'){
        ev.preventDefault()
        if(!ev.repeat)this.hud.toggleFps()
        return
      }
      if(!ev.repeat&&(code==='KeyU'||code==='KeyO'))return this.action(code==='KeyU'?'headlight':'foglight')
      if(code==='ArrowUp'||code==='ArrowDown'){
        if(ev.repeat)return
        if(!ev.shiftKey&&this.sim.mode==='drive'){
          this.changeDirection(code==='ArrowUp'?1:-1)
          return
        }
      }
      if(['ArrowLeft','ArrowRight','ArrowUp','ArrowDown','PageUp','PageDown','Minus','Equal'].includes(code)){
        ev.preventDefault()
        if(!ev.repeat&&!this.keys.has(code)){
          this.keys.add(code)
          this.adjustView(.055,code)
        }
        return
      }
    }
    if(ev.repeat)return
    const move=notchKeys[code]??(code==='ArrowUp'?'power':code==='ArrowDown'?'brake':undefined)
    if(move){
      ev.preventDefault()
      this.hold.press(code,()=>this.stepHandle(move))
      return
    }
    const mapping:Record<string,string>={
      Slash:'emergency',
      KeyI:'regen',KeyJ:'switch-power',KeyK:'switch-signal',
      KeyF:'ato',KeyN:'neutral',Space:'door',KeyB:'emergency',KeyC:'swap',KeyH:'hide',KeyT:'speed',KeyL:'line',KeyG:'chart'
    }
    if(mapping[code])return this.action(mapping[code])
    if(seoul&&/^(Digit|Numpad)[0-9]$/.test(code)){
      const key=Number(code.slice(-1))
      ev.preventDefault()
      if(key===1)return this.action('emergency')
      if(key===7)return this.action('dispatch')
      if(key>=2&&key<=6)return this.view(views[key-2][0])
      return this.view(key===8?'drone':key===9?'free':'glide')
    }
    if(code==='KeyV'){
      const cycle=views.map(v=>v[0])
      if(seoul)cycle.push('drone','free','glide')
      return this.view(cycle[(cycle.indexOf(this.world.mode)+1)%cycle.length])
    }
    if(/^Digit[1-5]$/.test(code))return this.view(views[Number(code.slice(-1))-1][0])
    if(code==='KeyR'){this.clearInput();this.world.reset();this.hud.view(this.world.mode,this.world.car,this.world.sitting)}
  }
  private pause(end=false){
    if(this.hud.hidden)this.hud.toggle()
    this.stage=end?'finish':'pause'
    if(end&&this.sim.derailment){this.after=0;this.world.switchTo('scene')}
    this.clearInput();this.playAudio()
    this.hud.incident(end)
    this.hud.pause(end)
    if(end)this.host.branch?.(this.sim)
    if(end&&!this.sim.derailment)this.forget()
    else this.keep()
  }
  /** The trip has come to its end, or the player has ended it. */
  private forget(){this.host.keep?.(undefined,{view:'cab',car:0,sitting:false})}
  autoPause(){
    if(this.stage==='on')this.pause()
  }
  get onMap(){return this.stage==='chart'}
  refreshLanguage(){
    if(!this.hud||!this.world||this.stage==='off')return
    this.hud.refreshLanguage()
    this.world.refreshLanguage()
    this.hud.view(this.world.mode,this.world.car,this.world.sitting)
    this.hud.update(this.rate)
    if(this.stage==='pause'||this.stage==='finish')this.hud.pause(this.stage==='finish')
    if(this.stage==='route')this.hud.route()
  }
  fromMap(){
    if(!this.onMap)return
    this.world.resize()
    this.resume()
  }
  private togglePause(){
    if(this.stage==='on')this.pause()
    else if(this.stage==='pause'||this.stage==='route')this.resume()
  }
  private route(){
    this.stage='route';this.clearInput();this.hud.route();this.playAudio();this.keep()
  }
  private resume(){
    $('#route-layer').hidden=true;$('#pause-layer').hidden=true
    this.stage='on';this.last=performance.now();this.hud.resetFps()
    if(this.audioContext?.state==='suspended')void this.audioContext.resume().catch(()=>{})
    this.playAudio()
  }
  applySettings(){
    if(!this.world||!this.sim)return
    if(this.settingsKey!==environmentKey(prefs)){
      if(this.plan.line.code.startsWith('K')&&this.timeKey!==prefs.time+prefs.light){
        this.timeKey=prefs.time+prefs.light
        this.sim.environmentStart=environmentalStart(prefs,this.sim.elapsed,Date.now(),this.plan.service?.start)
      }
      this.world.updateSettings()
      this.settingsKey=environmentKey(prefs)
      if(this.stage!=='loading')this.world.render()
    }
    this.hud.resetFps()
    if(this.hud.layoutControls())this.hud.update(this.rate)
    this.sim.driverAssist=prefs.assist
    if(this.stage==='pause'||this.stage==='finish')this.hud.pause(this.stage==='finish')
    this.playAudio()
    this.keep()
  }
  dispose(reuseAudio=false){
    this.stage='off';this.abort.abort();cancelAnimationFrame(this.raf);this.clearInput()
    this.hud?.touch?.dispose()
    this.audio.dispose()
    if(!reuseAudio)void this.audioContext?.close().catch(()=>{})
    this.world?.dispose();this.game.replaceChildren()
  }
}
