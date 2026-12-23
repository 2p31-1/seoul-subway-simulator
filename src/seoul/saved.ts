import {jst,type Dir,type Journey,type Network} from '../lines.ts'
import type {CameraType} from '../game.ts'
import type {Preferences} from '../ui.ts'
import {Simulation,type Phase} from '../simulation.ts'
import {boardable} from './network.ts'
import {available,readRuns,type Booking} from './service.ts'
import {environmentalStart} from './environment.ts'

// A trip that was cut short, to go on with. The app writes the same text,
// see native/metal/src/port/simulation/saved.rs.
export const version=1
const storage='ts:ride:v1'

/** How the trip was chosen. */
export type Choice={key:string;index:number;dir:Dir;vehicle:string;booking?:Booking}
export type Look={view:CameraType;car:number;sitting:boolean}
type Train={day:number;number:string;key:string;at:number;dep:number}
const flags=['headlight','foglight','autoDoors','ato','autoBraking','overLimit','announcer','corrected','manual','towing','terminalBrake'] as const
const plain=['position','speed','accel','notch','reverser','buzzer','doors','dwell','environmentStart','elapsed','stage','derailRisk',
  'distanceTravelled','lastError','legTime','maximum','sped','reverseBoundary',...flags] as const
const phases:Phase[]=['open','closing','closed','driving','stopped','opening','missed']
const views:CameraType[]=['cab','passenger','window','exterior','front','side','top','drone','free','glide']

function writeSimulation(s:Simulation){
  const c=s.changeover,b=s.brakes
  return {
    mode:s.mode,phase:s.phase,current:s.current.index,target:s.target.index,results:s.results,
    // Where the two stations were, should the line be measured anew.
    marks:[s.current.d,s.target.d],
    ...Object.fromEntries(plain.map(k=>[k,s[k as keyof Simulation]])),
    changeover:c&&{power:c.power,signal:c.signal,automatic:c.automatic,neutral:c.neutral,tractionBlocked:c.tractionBlocked,
      distance:Number.isFinite(c.distance)?c.distance:null,notice:c.notice,next:c['next'],active:!!c['active']},
    brakes:b&&{cutOut:b.cutOut,regen:b.regen,air:b.air,compressor:b.compressor,charging:b['charging'],cars:b.cars.map(c=>[c.bc,c.mr,c.regen])},
  }
}
/** "오금행" */
export const bound=(sim:Simulation,{key,dir,booking}:Pick<Choice,'key'|'dir'|'booking'>)=>
  key==='K2'&&!booking?(dir===1?'내선순환':'외선순환'):sim.final.stop.name+'행'
/** The stations between which the train is. The second is empty while it stands at the first. */
export const between=(sim:Simulation)=>({from:sim.current.stop.name,to:sim.stopped?'':sim.target.stop.name})
/** `clock` tells which time of day was set. */
export function write(sim:Simulation,choice:Choice,look:Look,clock:string,now:number){
  const {key,index,dir,vehicle,booking:b}=choice
  const train:Train|undefined=b&&{day:b.day,number:b.run[0],key:b.run[2],at:b.at,dep:b.run[4][b.at][2]}
  return JSON.stringify({version,saved:now,key,index,dir,vehicle,train,
    // For the start screen, and to notice when stations have moved.
    ...between(sim),origin:sim.calls[0].stop.name,
    bound:bound(sim,choice),
    clock,look,sim:writeSimulation(sim)})
}
export type Saved={
  version:number;saved:number;key:string;index:number;dir:Dir;vehicle:string;train?:Train
  from:string;to:string;origin:string;bound:string;clock:string;look:Look;sim:ReturnType<typeof writeSimulation>&Record<string,unknown>
}

const number=(v:unknown,low=-Infinity,high=Infinity)=>typeof v==='number'&&Number.isFinite(v)&&v>=low&&v<=high
const whole=(v:unknown,low:number,high:number)=>number(v,low,high)&&Number.isInteger(v)
const text=(v:unknown)=>typeof v==='string'
/** Nothing if it is damaged, of another version or of a line that is gone. */
export function read(json:string|null,net:Network):Saved|undefined{
  try{
    const r:Saved=JSON.parse(json??''),line=Object.hasOwn(net,r.key)?net[r.key]:undefined
    const s=r.sim,c=s.changeover,b=s.brakes,t=r.train
    const origin=line?.stops[r.index]
    const sound=r.version===version&&number(r.saved,0)&&line&&whole(r.index,0,line.stops.length-1)&&(r.dir===1||r.dir===-1)&&
      origin?.name===r.origin&&boardable(r.key,r.origin)&&[r.vehicle,r.from,r.to,r.bound,r.clock].every(text)&&
      (!t||available(r.key)&&text(t.number)&&text(t.key)&&whole(t.at,0,999)&&number(t.dep)&&(t.day===0||t.day===1))&&
      views.includes(r.look.view)&&whole(r.look.car,0,line.train.count-1)&&typeof r.look.sitting==='boolean'&&
      (s.mode==='ride'||s.mode==='drive')&&phases.includes(s.phase)&&whole(s.current,0,999)&&whole(s.target,0,999)&&
      s.marks.length===2&&s.marks.every(v=>number(v))&&
      plain.every(k=>(flags as readonly string[]).includes(k)?typeof s[k]==='boolean':number(s[k]))&&
      whole(s.notch,-9,5)&&whole(s.reverser,-1,1)&&number(s.speed,0,100)&&number(s.doors,0,1)&&
      s.results.every(x=>text(x.name)&&[x.error,x.time,x.maxSpeed,x.score].every(v=>number(v))&&
        typeof x.corrected==='boolean'&&typeof x.automatic==='boolean')&&
      (!c||(c.power==='AC'||c.power==='DC')&&(c.signal==='ATS'||c.signal==='ATC')&&whole(c.next,0,9)&&text(c.notice)&&
        (c.distance===null||number(c.distance,0))&&
        [c.automatic,c.neutral,c.tractionBlocked,c.active].every(v=>typeof v==='boolean'))&&
      b&&[b.cutOut,b.compressor,b.charging].every(v=>typeof v==='boolean')&&number(b.regen)&&number(b.air)&&
      b.cars.every(a=>a.length===3&&a.every(v=>number(v)))
    return sound?r:undefined
  }catch{return}
}
/** The train it followed. Throws if the timetable has it no more. */
export async function findBooking({key,dir,train:t}:Saved):Promise<Booking|undefined>{
  if(!t)return
  const runs=await readRuns(key,t.day)
  const run=runs.find(r=>r[0]===t.number&&r[2]===t.key&&r[3]===dir&&r[4][t.at]?.[2]===t.dep)
  if(!run)throw new Unfit()
  return {run,day:t.day,at:t.at,runs}
}
/** The saved trip does not go with the line as it is now. */
export class Unfit extends Error {}

/** Bring a new trip of the same choice to where the saved one was. */
export function restore(sim:Simulation,{sim:s,from,to}:Saved){
  const {stations}=sim.course,current=stations[s.current],target=stations[s.target]
  if(!sim.calls.includes(current)||!sim.calls.includes(target)||current.stop.name!==from||to&&target.stop.name!==to||
    s.target<s.current||!!sim.changeover!==!!s.changeover||sim.brakes?.cars.length!==s.brakes!.cars.length)throw new Unfit()
  sim.mode=s.mode;sim.phase=s.phase;sim.current=current;sim.target=target;sim.results=s.results
  for(const k of plain)Object.assign(sim,{[k]:s[k]})
  // Distances run along the line, which may have been measured anew.
  const [a,b]=s.marks
  if(a!==current.d||b!==target.d){
    const scale=b>a?(target.d-current.d)/(b-a):1
    const move=(d:number)=>current.d+(d-a)*scale
    sim.position=move(sim.position);sim['reverseBoundary']=move(sim['reverseBoundary'])
  }
  if(!(sim.position>=-200&&sim.position<=sim.course.length+200))throw new Unfit()
  const c=sim.changeover,b2=sim.brakes!,saved=s.changeover
  if(c&&saved){
    const section=c['sections'][saved.next]
    if(saved.next>c['sections'].length||saved.active&&!section)throw new Unfit()
    const {next,active,distance,...rest}=saved
    Object.assign(c,rest,{next,active:active?section:undefined,location:active?section.location:'',distance:distance??Infinity})
  }
  const {cars,...rest}=s.brakes!
  Object.assign(b2,rest)
  cars.forEach(([bc,mr,regen],i)=>Object.assign(b2.cars[i],{bc,mr,regen}))
}
/** The time of day goes on, unless another one was set since. */
export function settle(sim:Simulation,saved:Saved,p:Preferences,plan:Journey){
  if(saved.clock!==p.time+p.light)sim.environmentStart=environmentalStart(p,sim.elapsed,Date.now(),plan.service?.start)
}

/** "20:41 저장", with the date from the next day on. */
export function when(saved:number,now:number){
  const day=(t:number)=>new Date(t+9*3600000).toISOString().slice(0,10)
  const [,month,date]=day(saved).split('-').map(Number)
  return (day(saved)===day(now)?'':month+'월 '+date+'일 ')+jst(saved).slice(0,5)+' 저장'
}
export const place=(r:Pick<Saved,'from'|'to'>)=>r.to?r.from+' → '+r.to:r.from+' 정차 중'

export function keep(json:string){try{localStorage.setItem(storage,json)}catch{}}
export function forget(){try{localStorage.removeItem(storage)}catch{}}
/** What was kept, if it can be used. Anything else is thrown away. */
export function kept(net:Network){
  let json:string|null=null
  try{json=localStorage.getItem(storage)}catch{}
  const saved=json===null?undefined:read(json,net)
  if(json!==null&&!saved)forget()
  return saved
}
