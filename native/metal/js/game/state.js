// Values the renderer, HUD and sound read after every tick. Lengths are in
// metres, speeds in m/s unless named kmh, and clocks in seconds. Infinite
// distances become null. docs/metal-parity/game.md lists the fields.
import {formatTime} from '../../../../src/seoul/service.ts'

const round=(v,n=1e4)=>Math.round(v*n)/n
const finite=v=>Number.isFinite(v)?v:null
const place=s=>({index:s.index,stop:s.i,code:s.stop.code,name:s.stop.name,d:s.d,half:s.half})
// Stations either side of the train, passed ones included. They convert the
// position to another chainage of the same line.
function span(sim){
  const from=sim.course.before(sim.position)
  return {from:place(from),to:place(sim.course.stations[from.index+1])}
}

function trip(sim){
  const {changeover:c,brakes:b,derailment,course,plan}=sim
  const terminal=sim.terminalSignal
  return {
    line:course.line.code,dir:course.dir,start:plan.start,
    // The circle line starts at the boarding station, in this order.
    origin:course.line.stops[0].code,
    train:plan.train&&{number:plan.train.number,type:plan.train.type},vehicle:course.line.train.number,
    mode:sim.mode,phase:sim.phase,stage:round(sim.stage),
    position:sim.position,speed:sim.speed,accel:sim.accel,notch:sim.notch,reverser:sim.reverser,
    doors:sim.doors,left:sim.left,right:sim.right,doorSide:course.doorSide(sim.stopped?sim.current:sim.target),
    autoDoors:sim.autoDoors,buzzer:sim.buzzer,dwell:round(sim.dwell),
    headlight:sim.headlight,foglight:sim.foglight,
    ato:sim.ato,atoAvailable:sim.atoAvailable,canDispatch:sim.canDispatch,tractionReady:sim.tractionReady,
    autoBraking:sim.autoBraking,overLimit:sim.overLimit,
    limit:sim.lineSpeed,reference:sim.reference,derailLimit:sim.derailLimit,derailRisk:sim.derailRisk,
    terminal:terminal??null,
    current:place(sim.current),target:place(sim.target),final:place(sim.final),span:span(sim),remaining:sim.remaining,
    stopped:sim.stopped,
    elapsed:sim.elapsed,travelled:sim.distanceTravelled,
    // Seconds after midnight (KST) shown outside, and the timetable clock.
    clock:((sim.environmentStart/1000+9*3600+sim.elapsed)%86400+86400)%86400,
    epoch:sim.environmentStart+sim.elapsed*1000,
    service:plan.service?{now:sim.serviceTime,departure:sim.departureTime??null,arrival:sim.arrivalTime??null,
      text:formatTime(sim.serviceTime)}:null,
    changeover:c?{power:c.power,signal:c.signal,neutral:c.neutral,blocked:c.tractionBlocked,
      distance:finite(c.distance),notice:c.notice,location:c.location,
      canSwitchPower:c.canSwitchPower,canSwitchSignal:c.canSwitchSignal}:null,
    brakes:b?{regen:b.regen,air:b.air,cutOut:b.cutOut,compressor:b.compressor,cars:b.cars}:null,
    derailment:derailment??null,
    results:sim.results.length,score:sim.results.at(-1)??null
  }
}

function view(world){
  const {camera}=world
  // Only the eye position in double precision matters far from the origin.
  return {mode:world.mode,eye:camera.position.toArray(),quaternion:camera.quaternion.toArray().slice(0,4),
    up:camera.up.toArray(),fov:camera.fov,near:camera.near,far:camera.far,
    distance:world.eyeDistance,detached:world.flying,
    car:world.car,sitting:world.sitting,desk:world.desk,interior:world.listenerCar,
    glide:world.mode==='glide'?{speed:world.glide.speed,height:world.glide.height,boost:world.glide.boost,
      boosting:world.glide.boosting}:null}
}

export function state(game){
  const sim=game?.sim,world=game?.world
  const ready=sim&&world&&game.stage!=='loading'&&game.stage!=='off'
  const loading=document.querySelector('#loading')
  return {
    screen:ready&&!game.onMap?'trip':loading&&!loading.hidden?'loading':'select',
    stage:ready?game.stage:null,rate:ready?game.rate:1,
    hudHidden:ready?game.hud.hidden:false,
    preferences:{...prefs()},
    trip:ready?trip(sim):null,view:ready?view(world):null,
    toast:text('#toast'),dialog:!!document.querySelector('dialog[open]')
  }
}
function text(selector){
  const el=document.querySelector(selector)
  return el&&!el.hidden?el.textContent:null
}
const prefs=()=>globalThis.game.prefs
