import {test} from 'node:test'
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {readFileSync} from 'node:fs'
import {RailMixer} from '../public/audio/rail.js'
import index from '../public/audio/regions.json' with {type:'json'}
import {acousticFrame} from '../src/audio.ts'
import {BrakeBlend} from '../src/seoul/brake-blend.ts'
import {getTrainSpec} from '../src/train/fleet.ts'
import {stock} from '../src/seoul/stock.ts'

const hz=24000
function simulation(){
  const train=getTrainSpec('K1S','312025')
  const course={line:{train,accel:3,brake:3.5},halfTrain:100,lengthOfCar:20,
    nearest:()=>({d:0,half:110}),doorSide:()=>-1,curvature:()=>0,tunnel:()=>false}
  return {course,brakes:new BrakeBlend(train),speed:5,elapsed:0,position:0,
    mode:'drive',phase:'driving',doors:0,notch:5,accel:.83}
}
function tone(x,f){
  let re=0,im=0
  for(let i=0;i<x.length;i++){
    const a=2*Math.PI*i*f/hz
    re+=x[i]*Math.cos(a)
    im+=x[i]*Math.sin(a)
  }
  return 2*Math.hypot(re,im)/x.length
}
function motor(code,number,speed,power=1,regen=0){
  const mix=new RailMixer(hz,{code,number})
  mix.speed=speed
  mix.power=power
  mix.regen=regen
  mix.goal={regen,air:0}
  const left=new Float32Array(hz),right=new Float32Array(hz)
  for(let i=0;i<hz;i+=128){
    const n=Math.min(128,hz-i)
    mix.traction(left,right,i,n,n/hz)
  }
  return left
}

test('four Line 1 formations have distinct measured bands and 312025 changes band during regeneration',()=>{
  for(const [number,speed,peak] of [['312025',5,1300],['312014',5,1332],['311047',5.2,962],['5111',4.6,830]]){
    const x=motor('K1',number,speed)
    assert.ok(tone(x,peak)>.009,number+' '+peak)
    assert.ok(tone(x,peak)>3*tone(x,peak+29),number)
  }
  const powered=motor('K1','312025',5)
  const regen=motor('K1','312025',5,0,.8)
  assert.ok(tone(powered,1300)>5*tone(powered,1400))
  assert.ok(tone(regen,1400)>5*tone(regen,1300))
})
test('selected car, electric braking, cylinder pressure and coasting reach the audio frame',()=>{
  const sim=simulation()
  const at=car=>acousticFrame(sim,'passenger',false,1,1,car)
  sim.notch=-4
  sim.brakes.update(.02,.5,18,false,true)
  assert.equal(at(0).motor,false)
  assert.equal(at(1).motor,true)
  assert.ok(at(0).cylinder>at(1).cylinder)
  assert.equal(at(1).regen,sim.brakes.regen)
  assert.equal(at(1).air,sim.brakes.air)
  sim.brakes.cutOut=true
  sim.brakes.update(.02,.5,18,false,true)
  assert.equal(at(1).cutOut,true)
  assert.equal(at(1).regen,0)
  assert.equal(at(1).air,.5)
  assert.ok(at(1).cylinder>0)
  sim.notch=5
  assert.equal(at(0).power,1)
  sim.changeover={tractionBlocked:true}
  assert.equal(at(0).power,0)
  sim.mode='ride'
  sim.notch=0
  sim.changeover=undefined
  assert.equal(at(0).power,0)
})

test('regen cut-out mutes the inverter but keeps air, wheels and forward traction',()=>{
  const wav=readFileSync('public/audio/field.wav')
  const pcm=wav.buffer.slice(wav.byteOffset,wav.byteOffset+wav.byteLength)
  const mix=new RailMixer(hz,{code:'K1',number:'312025',index,pcm})
  const sim=simulation()
  const played=[]
  const play=mix.play.bind(mix)
  mix.play=(key,...args)=>{played.push(key);play(key,...args)}
  const sample=()=>{
    const l=new Float32Array(hz),r=new Float32Array(hz)
    for(let i=0;i<hz;i+=128){
      const n=Math.min(128,hz-i)
      mix.receive(acousticFrame(sim,'cab',false,1,1,1))
      mix.render(l,r,i,n)
      sim.elapsed+=n/hz
      sim.position+=sim.speed*n/hz
    }
    assert.ok(l.every(x=>Math.abs(x)<.94))
    return l.subarray(hz/2)
  }
  sim.notch=-4
  sim.brakes.update(.02,.5,18,false,true)
  const regen=sample()
  assert.ok(!played.includes('breathe'))
  sim.brakes.cutOut=true
  sim.brakes.update(.02,.5,18,false,true)
  const air=sample()
  assert.ok(played.includes('breathe'))
  assert.ok(mix.air>.45&&mix.regen<.001)
  assert.ok(tone(regen,1400)>4*tone(air,1400))
  assert.ok(air.some(x=>Math.abs(x)>.035))
  sim.notch=5
  sim.brakes.update(.02,0,18,false,true)
  const powered=sample()
  assert.ok(played.includes('release'))
  assert.ok(tone(powered,1300)>4*tone(air,1300))
})
test('Seoul fleets render finite distinct motor signals and linear trains have no geared mesh',()=>{
  const signals=new Set()
  for(const code of [...Object.keys(stock),'KeX']){
    const spec=getTrainSpec(code)
    const x=motor(code,spec.number,6)
    assert.ok(x.every(Number.isFinite),code)
    assert.ok(x.some(n=>Math.abs(n)>.02),code)
    const digest=createHash('sha256').update(x).digest('hex')
    assert.ok(!signals.has(digest),code)
    signals.add(digest)
    const mix=new RailMixer(hz,{code})
    if(['Kk','Kp'].includes(code))assert.ok(mix.linear)
    mix.goal={clearance:30}
    mix.joints(0,26,12,1)
    assert.equal(mix.impact===0,['Kj','Kn','Kp'].includes(code),code)
  }
})
