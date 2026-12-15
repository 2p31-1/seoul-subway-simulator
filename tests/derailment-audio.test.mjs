import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {RailMixer} from '../public/audio/rail.js'
import index from '../public/audio/regions.json' with {type:'json'}
import {RailAudio} from '../src/audio.ts'

const wav=readFileSync('public/audio/field.wav')
const pcm=wav.buffer.slice(wav.byteOffset,wav.byteOffset+wav.byteLength)
const hz=24000
const mixer=()=>new RailMixer(hz,{code:'K1',index,pcm})
const incident=(cause='overspeed',side=1)=>({cause,side,speed:92,limit:55,elapsed:0,duration:3.6,car:1})
const frame={type:'frame',position:0,speed:25,carIndex:1,at:0,volume:1,rate:1,paused:false,camera:'cab',
  power:1,brake:0,station:0,doors:0,curve:0,tunnel:1,side:-1,passing:Infinity}
const rms=samples=>Math.sqrt(samples.reduce((s,x)=>s+x*x,0)/samples.length)
function render(engine,seconds,derailment){
  const n=Math.floor(hz*seconds)
  const l=new Float32Array(n),r=new Float32Array(n)
  for(let i=0;i<n;i+=128){
    if(derailment&&i%1024===0){
      const elapsed=i/hz
      engine.receive({...frame,at:elapsed,derailment:{...derailment,elapsed}})
    }
    engine.render(l,r,i,Math.min(128,n-i))
  }
  return {l,r}
}

test('three impact patterns replace all queued cues, pan to the affected side and decay to silence',()=>{
  const levels=new Set()
  for(const cause of ['collision','overspeed','buffer']){
    const engine=mixer()
    engine.receive(frame)
    engine.receive({type:'event',name:'close',at:0,side:1})
    assert.ok(engine.voices.some(voice=>voice.frames))
    const {l,r}=render(engine,4,incident(cause,cause==='collision'?-1:1))
    assert.ok(!engine.voices.some(voice=>voice.frames))
    assert.ok(l.every(x=>Math.abs(x)<.6)&&r.every(x=>Math.abs(x)<.6))
    assert.equal(rms(l)>rms(r),cause==='collision')
    const level=(a,b)=>rms(l.subarray(hz*a,hz*b))
    assert.ok(level(0,.5)>.02)
    assert.ok(level(0,.5)>level(1,2)*2)
    assert.ok(level(1,2)>level(2.8,3.5)*3)
    assert.equal(level(3.6,4),0)
    levels.add(level(.1,.2))
  }
  assert.equal(levels.size,3)
})

test('pause, mute, disposal and a missing foreground heartbeat cannot restart an impact',()=>{
  for(const command of [{paused:true},{volume:0},{type:'dispose'},null]){
    const engine=mixer()
    const current={...frame,derailment:incident()}
    engine.receive(current)
    assert.ok(rms(render(engine,.24).l)>.01)
    if(command)engine.receive({...current,...command})
    else render(engine,.9)
    engine.receive(current)
    engine.receive({type:'event',name:'brake',side:-1,at:1})
    assert.equal(rms(render(engine,.2).l),0)
  }
  const fresh=mixer()
  fresh.receive(frame)
  assert.ok(rms(render(fresh,.3).l)>.01)
})

test('the immediate 1x frame stops PA, clears pending events and snapshots elapsed time',()=>{
  const train={count:10,doors:[]}
  const line={code:'K1',accel:3,brake:3.5,train}
  const sim={course:{line,lengthOfCar:20,halfTrain:100,nearest:()=>({d:0,half:105}),curvature:()=>0,
    tunnel:()=>false,doorSide:()=>-1},phase:'driving',mode:'drive',speed:18,elapsed:0,
    position:0,doors:0,accel:0,notch:0}
  const audio=new RailAudio({},line)
  let stopped=0
  audio.pa={stop:()=>stopped++,setVolume(){},say(){}}
  audio.update(sim,'cab',false,.65,4)
  audio.event('approach',sim)
  assert.equal(audio.cues.length,1)
  const frames=[]
  audio.post=msg=>frames.push(msg)
  sim.derailment=incident()
  sim.phase='derailed'
  audio.event('derail',sim)
  assert.equal(stopped,1)
  assert.equal(audio.cues.length,0)
  assert.equal(frames[0].rate,1)
  assert.equal(frames[0].volume,.65)
  sim.derailment.elapsed=.3
  assert.equal(frames[0].derailment.elapsed,0)
  audio.event('arrival',sim)
  assert.equal(frames.length,1)
  audio.dispose()
  assert.equal(frames.at(-1).type,'dispose')
})
