// Reference output of the web mixer for src/audio/rail/parity.rs.
// node scripts/audio-parity.mjs <output directory> [scenario ...]
// Each scenario drives the web Simulation, feeds acousticFrame and the
// simulation events to RailMixer and writes the raw stereo samples together
// with the exact commands, so that the native mixer can replay them.
// node scripts/audio-parity.mjs --replay <messages.json>
// The other way round: what the web mixer makes of messages recorded in the
// app, as <messages.json>.f32.
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import db from '../../../public/data/seoul.json' with {type:'json'}
import index from '../../../public/audio/regions.json' with {type:'json'}
import {RailMixer} from '../../../public/audio/rail.js'
import {acousticFrame} from '../../../src/audio.ts'
import {Course} from '../../../src/course.ts'
import {Simulation} from '../../../src/simulation.ts'
import {departure,routes} from '../../../src/seoul/network.ts'

const hz=48000,block=128
const wav=readFileSync(new URL('../../../public/audio/field.wav',import.meta.url))
const pcm=wav.buffer.slice(wav.byteOffset,wav.byteOffset+wav.byteLength)
const [out,...only]=process.argv.slice(2)
const interleave=(l,r)=>{
  const pair=new Float32Array(l.length*2)
  for(let i=0;i<l.length;i++){pair[2*i]=l[i];pair[2*i+1]=r[i]}
  return Buffer.from(pair.buffer)
}
if(out==='--replay'){
  const {frames,commands}=JSON.parse(readFileSync(only[0]))
  const l=new Float32Array(frames),r=new Float32Array(frames)
  let mix,next=0
  for(let i=0;i<frames;i+=block){
    for(;commands[next]?.[0]*block<=i;next++){
      const {type,...msg}=commands[next][1]
      if(type==='open')mix=new RailMixer(hz,{...msg,index,pcm})
      // JSON has no infinity.
      else mix?.receive({type,...msg,...type==='frame'&&{passing:msg.passing??Infinity,clearance:msg.clearance??Infinity}})
    }
    mix?.render(l,r,i,block)
  }
  writeFileSync(only[0]+'.f32',interleave(l,r))
  process.exit()
}
mkdirSync(out,{recursive:true})

function trip(key,station,dir,vehicle){
  const start=db[key==='K9X'?'K9':key].stops.findIndex(([,name])=>name===station)
  const {plan,tracks}=departure(db,key,Math.max(0,start),dir,undefined,vehicle)
  return new Simulation(new Course(plan.line,dir,tracks),plan,'drive')
}
// Hold a notch at a set speed while running between stations.
function cruise(sim,kmh,notch,ahead=0){
  sim.phase='driving'
  sim.doors=sim.buzzer=0
  sim.position+=ahead
  sim.speed=kmh/3.6
  sim.notch=notch
}
const scenarios={
  // P5 from rest to 60 km/h, with the door cycle and departure buzzer.
  'k3-oksu-power':{sim:()=>trip('K3','옥수',1),seconds:22,camera:'cab',
    at:(sim,t)=>{if(t===0)sim.useDoor();if(t>=4.6)sim.setNotch(sim.velocity<60?5:0)}},
  'k1-312025-brake':{sim:()=>{const s=trip('K1','용산',1,'312025');cruise(s,60,-5,300);return s},seconds:20,camera:'passenger',car:1},
  ...Object.fromEntries(['K5','K7','K1','K2','K9'].map(key=>[key.toLowerCase()+'-doors',{
    sim:()=>trip(key,{K5:'광화문',K7:'건대입구',K1:'종각',K2:'강남',K9:'여의도'}[key],1),seconds:9,camera:'passenger',
    at:(sim,t)=>{if(t===0)sim.useDoor();if(t===5.5)sim.useDoor()}}])),
  // 2x and 4x change during one closing, then a pause and resume.
  'k4-rates':{sim:()=>trip('K4','사당',1),seconds:6,camera:'window',at:(sim,t)=>{if(t===0||t===3)sim.useDoor()},
    rate:t=>t<.6?1:t<1?2:4,paused:t=>t>4.2&&t<4.6},
  // Opposing train, listener moves around the train, emergency brake.
  'k2-crossing':{sim:()=>{const s=trip('K2','강남',1);cruise(s,54,0,350);return s},seconds:10,
    camera:t=>['passenger','window','cab','front','exterior'][Math.min(4,Math.floor(t/2))],car:t=>t<4?3:0,
    passing:t=>Math.abs(170-38*t),at:(sim,t)=>{if(t===7)sim.setNotch(-9)}},
  'k1-regen-cutout':{sim:()=>{const s=trip('K1','서울역',1,'312014');cruise(s,42,-6,300);return s},seconds:6,camera:'cab',
    at:(sim,t)=>{if(t===2)sim.toggleRegen()}},
  ...Object.fromEntries(['overspeed','collision','buffer'].map((cause,i)=>['derail-'+cause,{
    sim:()=>{const s=trip('K1','용산',1);cruise(s,90,0,400);return s},seconds:4.5,camera:'cab',
    at:(sim,t)=>{if(t===.5)sim.derail(cause,i,i%2?-1:1)}}])),
}
// Every service with its own vehicle: power, coast and brake.
for(const key of Object.keys(routes))scenarios['fleet-'+key]={
  sim:()=>{const s=trip(key,routes[key][1],1);cruise(s,4,5,250);return s},seconds:7,camera:'passenger',
  at:(sim,t)=>{if(t===4.5)sim.setNotch(-5);if(t===4)sim.setNotch(0)}}
for(const number of ['311047','5111'])scenarios['fleet-'+number]={
  sim:()=>{const s=trip('K1','용산',1,number);cruise(s,4,5,250);return s},seconds:7,camera:'exterior',
  at:(sim,t)=>{if(t===4)sim.setNotch(-5)}}

const list=[]
for(const [name,s] of Object.entries(scenarios)){
  if(only.length&&!only.includes(name))continue
  const sim=s.sim(),{train}=sim.course.line
  const mix=new RailMixer(hz,{code:train.code,number:train.number,length:train.length,index,pcm})
  const frames=Math.ceil(s.seconds*hz/block)*block
  const l=new Float32Array(frames),r=new Float32Array(frames)
  const commands=[]
  let block0=0
  const send=msg=>{commands.push([block0,msg]);mix.receive(msg)}
  const value=(v,t)=>typeof v==='function'?v(t):v
  // As in RailAudio.event: an incident reaches the mixer as a frame only.
  sim.events=event=>{if(event!=='derail'&&!sim.derailment)
    send({type:'event',name:event,at:sim.elapsed,side:sim.course.doorSide(sim.current)})}
  let tick=0,previous=0
  for(let i=0;i<frames;i+=block){
    block0=i/block
    if(i*60>=tick*hz){
      const t=tick/60
      s.at?.(sim,t)
      const rate=value(s.rate,t)??1,paused=value(s.paused,t)??false
      if(!paused)sim.step((t-previous)*rate)
      previous=t
      send(acousticFrame(sim,value(s.camera,t),paused,.74,rate,value(s.car,t)??0,s.passing?value(s.passing,t):Infinity))
      tick++
    }
    mix.render(l,r,i,block)
  }
  writeFileSync(join(out,name+'.f32'),interleave(l,r))
  writeFileSync(join(out,name+'.json'),JSON.stringify({code:train.code,number:String(train.number),length:train.length,commands}))
  list.push(name)
}
writeFileSync(join(out,'index.json'),JSON.stringify(list))
// Where the web places the listener, for the adapter of the native
// simulation (src/audio/drive.rs).
const places=[]
for(const key of ['K1','K2','K3','K5','K9X','Kc','Kf','Kj','Kk','Kp'])for(const dir of [1,-1]){
  const base=db[key==='K9X'?'K9':key]
  const {plan,tracks}=departure(db,key,dir>0?0:base.stops.length-1,dir)
  const sim=new Simulation(new Course(plan.line,dir,tracks),plan,'drive')
  for(let d=150;d<sim.course.length-150;d+=733){
    sim.position=d
    for(const camera of ['cab','passenger']){
      const f=acousticFrame(sim,camera,false,1,1)
      places.push([key,dir,d,camera,f.position,f.earOffset,f.half,f.station,f.clearance,f.tunnel,f.curve,f.side])
    }
  }
}
writeFileSync(join(out,'places.json'),JSON.stringify(places))
// The same for BrakeBlend: cars, service brake notch, km/h, then the result.
const blends=[]
for(const key of ['K1','K4','K5','K8','Kh','Kb'])for(const notch of [0,-2,-5,-8,-9])for(const kmh of [0,5,9,30]){
  const sim=trip(key,db[key].stops[0][1],1)
  cruise(sim,kmh,notch,300)
  sim.updateBrakes(.1)
  const {regen,air,cars}=sim.brakes
  blends.push([sim.course.line.train.code,cars.length,notch,kmh,regen,air,cars.map(c=>+c.motor),cars.map(c=>c.bc)])
}
writeFileSync(join(out,'blends.json'),JSON.stringify(blends))
