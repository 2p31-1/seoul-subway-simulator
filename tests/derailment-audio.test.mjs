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
      engine.receive({...frame,at:elapsed,quiet:!!derailment.quiet,derailment:{...derailment,elapsed}})
    }
    engine.render(l,r,i,Math.min(128,n-i))
  }
  return {l,r}
}

const blows=[[0,.8,1],[.6,.5,2],[1.4,1,1]].map(([at,force,car],i)=>({at,force,car,kind:i===2?'break':'crash'}))
const after=(engine,seconds,from,extra={})=>{
  const n=Math.floor(hz*seconds),l=new Float32Array(n),r=new Float32Array(n)
  for(let i=0;i<n;i+=128){
    if(i%1024===0)engine.receive({...frame,...extra,at:from,after:from+i/hz,derailment:{...incident(),impacts:blows,elapsed:3.6}})
    engine.render(l,r,i,Math.min(128,n-i))
  }
  return {l,r}
}

test('impacts replace all queued cues, pan to the affected side and stay below full scale',()=>{
  const levels=new Set()
  for(const cause of ['collision','overspeed','buffer']){
    const engine=mixer()
    engine.receive(frame)
    engine.receive({type:'event',name:'close',at:0,side:1})
    assert.ok(engine.voices.some(voice=>voice.frames))
    const {l,r}=render(engine,3.5,{...incident(cause,cause==='collision'?-1:1),quiet:true})
    assert.ok(!engine.voices.some(voice=>voice.frames))
    for(const s of [l,r])assert.ok(s.every(x=>Math.abs(x)<.6))
    assert.equal(rms(l)>rms(r),cause==='collision')
    const level=(a,b)=>rms(l.subarray(hz*a,hz*b))
    assert.ok(level(0,.5)>.01)
    assert.ok(level(0,.5)>level(2.8,3.4)*3)
    levels.add(level(.1,.2))
  }
  assert.equal(levels.size,3)
})

test('each blow of the scene is heard when it falls',()=>{
  const {l}=render(mixer(),2,{...incident(),impacts:blows,quiet:true})
  const level=at=>rms(l.subarray(hz*at,hz*(at+.06)))
  for(const {at} of blows.slice(1))assert.ok(level(at)>level(at-.1)*1.5,String(at))
})

test('voices call out, and the setting leaves them out',()=>{
  const loud=mixer(),quiet=mixer()
  const a=render(loud,3,{...incident(),impacts:blows}),b=render(quiet,3,{...incident(),impacts:blows,quiet:true})
  for(const s of [a.l,a.r])assert.ok(s.every(x=>Math.abs(x)<.85))
  assert.ok(loud.derailment.crowd.frames&&loud.derailment.called>=3)
  assert.ok(rms(a.l.subarray(hz*2))>rms(b.l.subarray(hz*2))*3)
})

test('sirens arrive after the train has stopped, and fade in the end',()=>{
  const engine=mixer()
  render(engine,3.6,{...incident(),impacts:blows,quiet:true})
  assert.ok(rms(after(engine,.2,0,{quiet:true}).l)<.002)
  const near=rms(after(engine,3,5,{quiet:true}).l)
  assert.ok(near>.003&&near<.06)
  assert.ok(rms(after(engine,1,80,{quiet:true}).l.subarray(hz/2))<1e-9)
})

test('a pause or mute holds the sequence, and it goes on from there',()=>{
  for(const command of [{paused:true},{volume:0}]){
    const engine=mixer()
    const current={...frame,derailment:{...incident(),impacts:blows}}
    engine.receive(current)
    assert.ok(rms(render(engine,.24).l)>.01)
    engine.receive({...current,...command})
    render(engine,.3)
    const age=engine.derailment.age
    assert.ok(rms(render(engine,.2).l)<1e-4)
    assert.equal(engine.derailment.age,age)
    engine.receive({...current,derailment:{...current.derailment,elapsed:.3}})
    assert.ok(rms(render(engine,.4).l)>.003)
  }
})

test('disposal and a missing foreground heartbeat are silent, and going back restores the ride',()=>{
  const gone=mixer()
  const current={...frame,derailment:incident()}
  gone.receive(current);render(gone,.2)
  gone.receive({type:'dispose'});gone.receive(current)
  assert.equal(rms(render(gone,.2).l),0)
  const lost=mixer()
  lost.receive(current);render(lost,1.4)
  assert.ok(rms(render(lost,.2).l)<1e-4)
  const engine=mixer()
  engine.receive(current);render(engine,.3)
  engine.receive({type:'rewind',at:2})
  assert.equal(rms(render(engine,.1).l),0)
  engine.receive({...frame,at:2})
  assert.ok(rms(render(engine,.3).l)>.01)
  assert.equal(engine.derailment,null)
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
