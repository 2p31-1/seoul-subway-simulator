// What src/ui/touch/trip.rs needs of a trip which still runs in the web
// code. Evaluated in the page by touch_link.rs and by the reference tool.
globalThis.touchLink=(()=>{
const text=q=>document.querySelector(q)?.textContent??''
const keys=o=>Object.entries(o??{}).filter(([,v])=>v!=null)
const serials=new WeakMap()
let serial=0
/** Changes with everything that journey() returns. */
function version(g){
  if(!serials.has(g))serials.set(g,++serial)
  return serials.get(g)*2+(g.hud.guide?1:0)
}
function journey(g){
  const s=g.sim,c=s.course,line=c.line,service=s.plan.service
  return {
    line:{code:line.code,name:text('.trip-name'),short:text('.trip-title .badge'),color:line.color,cars:line.train.count,
      twin:text('#handle-layout')==='투핸들'},
    stations:c.stations.map(p=>({i:p.i,name:p.stop.name,d:p.d,doorSide:c.doorSide(p)})),
    calls:s.calls.map(p=>p.index),
    service:service?{
      times:Object.fromEntries(keys(service.times).map(([k,v])=>[k,{arrive:v[1]??0,depart:v[2]??0,other:v[4]??null}])),
      passes:Object.fromEntries(keys(service.passTimes))
    }:null,
    changeover:!!s.changeover,changes:g.hud.guide?.profile??[]
  }
}
function trip(g){
  const s=g.sim,c=s.course,b=s.brakes,ch=s.changeover
  return {
    mode:s.mode,phase:s.phase,position:s.position,speed:s.speed,notch:s.notch,reverser:s.reverser,autoDoors:s.autoDoors,buzzer:s.buzzer,
    dwell:s.dwell,headlight:s.headlight,foglight:s.foglight,ato:s.ato,atoAvailable:s.atoAvailable,canDispatch:s.canDispatch,
    tractionReady:s.tractionReady,autoBraking:s.autoBraking,driverAssist:s.driverAssist,overLimit:s.overLimit,atReverseBoundary:s.atReverseBoundary,
    lineSpeed:s.lineSpeed,reference:s.reference,suggested:c.suggested(s.position),derailLimit:s.derailLimit,derailRisk:s.derailRisk,
    brakingDistance:s.brakingDistance,terminal:s.terminalSignal??null,current:s.current.index,target:s.target.index,elapsed:s.elapsed,
    environmentStart:s.environmentStart,clock:g.hud.clock,serviceTime:s.serviceTime,
    changeover:ch?{power:ch.power,signal:ch.signal,neutral:ch.neutral,tractionBlocked:ch.tractionBlocked,distance:Number.isFinite(ch.distance)?ch.distance:null,
      notice:ch.notice,location:ch.location,canSwitchPower:ch.canSwitchPower,canSwitchSignal:ch.canSwitchSignal}:null,
    brakes:{regen:b.regen,air:b.air,cutOut:b.cutOut},results:s.results.slice(-1).map(r=>({name:r.name,error:r.error,score:r.score}))
  }
}
const shown=q=>{const e=document.querySelector(q);return !!e&&!e.hidden}
function show(g){
  const w=g.world,{speed=0,height=0}=w.person??{}
  return {
    view:w.mode,car:w.car??0,seated:!!w.sitting,
    dispatch:document.querySelector('#desk-view')?.getAttribute('aria-pressed')==='true',
    glide:{speed,height},hidden:g.hud.hidden,rate:g.rate,muted:true,
    fps:shown('#fps')?text('#fps'):null,score:shown('#leg-score'),
    branches:[...document.querySelectorAll('#heads-up #branch-choice button')].map(b=>b.textContent),
    lefty:false,fullscreen:!!document.fullscreenEnabled
  }
}
// The web game pulses exactly when a finger moves the controller.
let felt=null
if(globalThis.navigator)navigator.vibrate=()=>{felt=globalThis.game?.current?.sim?.notch??null;return true}
const read=g=>({version:version(g),journey:journey(g),trip:trip(g),show:show(g)})
/** Every frame. The page keeps its own controls, unseen. */
function frame(known){
  const g=globalThis.game?.current
  const on=!!g?.sim?.brakes&&g.hud&&g.world&&!['loading','off','chart'].includes(g.stage)
  for(const q of ['#heads-up','#hud-return']){
    const e=document.querySelector(q),want=on?'hidden':''
    if(e&&e.style.visibility!==want)e.style.visibility=want
  }
  if(!on||g.stage!=='on'||g.sim.derailment)return ''
  const step=felt
  felt=null
  const v=version(g),prefs=globalThis.game.prefs??{}
  return JSON.stringify({version:v,journey:v===known?null:journey(g),trip:trip(g),
    show:{...show(g),muted:!!prefs.muted,lefty:!!prefs.lefty},dialog:!!document.querySelector('dialog[open]'),felt:step})
}
/** Requests of the controls, by the names of the web game. */
const run={
  handle:(name,value)=>game.current?.hud.handle?.[name](value),
  action:name=>game.current?.action(name),
  view:mode=>game.current?.view(mode),
  sound:()=>game.current?.host.sound(),
  reset:()=>game.current?.world.reset(),
  fly(name,down){
    const held=game.current?.flightTouches
    if(down){held?.set('touch-'+name,name);game.current?.flightTaps.add(name)}
    else held?.delete('touch-'+name)
  },
  /** `Game`이 화면에서 읽는 것과 같은 자리로 옆 방향을 더한다. 드론은 밀지 않는다. */
  steer(key,x,y,left,back){
    const held=game.current?.flightTouches,name='touch-'+['forward','back','left','right'][key]
    if(!held?.has(name)||game.current.world.mode==='drone')return
    const side=x<back[0]?'left':x>back[2]?'right':'',ways=side?[side]:[]
    if(y<left[1])ways.push('forward')
    else if(y>left[3]||back[1]===left[1]&&!side)ways.push('back')
    held.set(name,ways.join(' '))
  },
  branch:i=>document.querySelectorAll('#heads-up #branch-choice button')[i]?.click()
}
return {read,frame,run}
})()
