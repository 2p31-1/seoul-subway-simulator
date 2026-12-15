import {test} from 'node:test'
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {readFileSync} from 'node:fs'
import {RailMixer} from '../public/audio/rail.js'
import index from '../public/audio/regions.json' with {type:'json'}
import {acousticFrame,RailAudio} from '../src/audio.ts'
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

// A matched coast pass cancels the seeded bogie, rail, fan and wind beds.
// Inspect the dry drive here so the room filter and output limiter cannot
// conceal a click or a runaway state in the oscillator bank.
function isolated(code,number,speed,power=1,regen=0) {
  const coast=motor(code,number,speed,0,0)
  return motor(code,number,speed,power,regen).map((v,i)=>v-coast[i])
}
const electrical=(speed,gear=6.31)=>speed*2*gear/(Math.PI*.86)

test('312025 has moving power sidebands and the converging 1400 Hz braking pair',()=>{
  for(const speed of [5,8]){
    const drive=isolated('K1','312025',speed)
    const brake=isolated('K1','312025',speed,0,.8)
    const f=electrical(speed)
    for(const sign of [-1,1]){
      const p=tone(drive,1300+sign*2*(f+2.25))
      const b=tone(brake,1400+sign*2*(f-1.8))
      assert.ok(p>.001&&p>4*tone(drive,1300+sign*3*(f+2.25)))
      assert.ok(b>.003&&b>4*tone(brake,1400+sign*3*(f-1.8)))
    }
    if(speed===8){
      // First and third carrier groups are present below the main ridge.
      for(const center of [650,1950]){
        const peak=tone(drive,center+3*(f+2.25))
        assert.ok(peak>.0005&&peak<.5*tone(drive,1300))
      }
    }
  }
})
test('311047 changes pulse pattern by exchanging two voices without a falling pitch sweep',()=>{
  const x=isolated('K1','311047',5.3)
  for(const f of [228,390,580,962]){
    assert.ok(tone(x,f)>.004&&tone(x,f)>8*tone(x,771),String(f))
  }
})
test('Line 2 selects the Sinjeong and Seongsu sounds by the actual train number',()=>{
  const branch=(route,power=1,regen=0)=>{
    const train=getTrainSpec(route)
    return isolated(train.code,train.number,3.6,power,regen)
  }
  const main=branch('K2'),seongsu=branch('K2S')
  assert.ok(tone(main,574)>5*tone(main,592))
  assert.ok(tone(seongsu,592)>.012&&tone(seongsu,1111)>.006)
  assert.ok(tone(seongsu,1111)>10*tone(seongsu,1600))
  for(const sinjeong of [branch('K2D'),branch('K2D',0,.8)]){
    assert.ok(tone(sinjeong,1600)>.007)
    assert.ok(tone(sinjeong,1600)>10*tone(sinjeong,1111))
  }
})
test('second-batch 762 and 817 rise above 1.2 kHz then change to the 800 Hz region',()=>{
  for(const [line,number,early,late] of [['K7','7062',1266,780],['K8','8017',1298,774]]){
    const train=getTrainSpec(line)
    assert.equal(train.number,number)
    const x=isolated(train.code,number,4),y=isolated(train.code,number,6)
    assert.ok(tone(x,early)>.01&&tone(x,early)>5*tone(x,late))
    assert.ok(tone(y,late)>.005&&tone(y,late)>5*tone(y,early))
  }
})
test('at speed the drive follows the rotor and the Line 5 synchronous order has no slip',()=>{
  // Stay clear of 31 m/s, where the sixth electrical order itself
  // crosses the last sampled asynchronous ridge at 880 Hz.
  for(const speed of [28,30,32]){
    const x=isolated('K1','312025',speed)
    const running=tone(x,6*(electrical(speed)+2.25))
    assert.ok(running>.007&&running>12*Math.max(tone(x,880),tone(x,1860)))
  }
  const x=isolated('K5',undefined,15)
  const f=electrical(15,7.07)
  assert.ok(tone(x,6*f)>10*tone(x,6*(f+2.25)))
  assert.ok(isolated('K1','312025',0).every(n=>n===0))
})

test('drive steps stay bounded at different block boundaries and decay on coast',()=>{
  for(const [rate,block] of [[24000,128],[44100,128],[48000,128],[48000,1024],[96000,128]]){
    const make=()=>new RailMixer(rate,{code:'K1',number:'312025'})
    const active=make(),coast=make()
    const left=new Float32Array(block),right=new Float32Array(block)
    const offL=new Float32Array(block),offR=new Float32Array(block)
    let prev=0,seams=0,peak=0,dc=0,diff=0,boundary=0,maxStep=0,tail=0
    const samples=rate*2
    for(let i=0;i<samples;i+=block){
      const t=i/rate,n=Math.min(block,samples-i)
      active.speed=coast.speed=6+1.2*t
      active.power=+(t<.48||t>1.3&&t<1.65)
      active.regen=+(t>.5&&t<1.21)
      active.goal=coast.goal={regen:0,air:0}
      left.fill(0);right.fill(0);offL.fill(0);offR.fill(0)
      active.traction(left,right,0,n,n/rate)
      coast.traction(offL,offR,0,n,n/rate)
      for(let j=0;j<n;j++){
        const v=left[j]-offL[j],w=right[j]-offR[j]
        peak=Math.max(peak,Math.abs(v),Math.abs(w))
        dc+=v
        const d=v-prev
        diff+=d*d
        if(j===0){
          seams++
          boundary+=d*d
          maxStep=Math.max(maxStep,Math.abs(d))
        }
        if(i+j>rate*1.96)tail=Math.max(tail,Math.abs(v),Math.abs(w))
        prev=v
      }
    }
    const label=rate+' Hz / '+block
    assert.ok(peak>.02&&peak<.18&&Math.abs(dc/samples)<.0002,label)
    assert.ok(maxStep<.024&&boundary/seams<1.6*diff/samples,label)
    assert.ok(tail<.00001,label)
  }
})

test('full stereo mix has headroom through a tunnel pass and settles on pause',()=>{
  const wav=readFileSync('public/audio/field.wav')
  const pcm=wav.buffer.slice(wav.byteOffset,wav.byteOffset+wav.byteLength)
  const rate=48000
  const mix=new RailMixer(rate,{code:'K1',number:'312025',index,pcm})
  const sim=simulation()
  sim.course.nearest=()=>({d:-300,half:110})
  sim.course.tunnel=()=>true
  sim.course.curvature=()=>1/325
  sim.speed=21
  const channels=[new Float32Array(rate*2),new Float32Array(rate*2)]
  for(let i=0;i<channels[0].length;i+=128){
    const t=sim.elapsed=i/rate
    sim.position=t*sim.speed
    sim.notch=t<.7?5:-6
    sim.brakes.update(128/rate,t<.7?0:.75,sim.speed*3.6,false,true)
    mix.receive(acousticFrame(sim,t<1?'passenger':'exterior',t>=1.7,1,1,1,193-44*t))
    mix.render(channels[0],channels[1],i,128)
  }
  for(const samples of channels){
    let peak=0,sum=0,squares=0
    for(const x of samples){
      peak=Math.max(peak,Math.abs(x))
      sum+=x
      squares+=x*x
    }
    const rms=Math.sqrt(squares/samples.length)
    assert.ok(peak<.93&&rms>.01&&rms<.30)
    assert.ok(Math.abs(sum/samples.length)<.002)
    assert.ok(samples.subarray(-4800).every(x=>x===0))
  }
})

test('the post-lock departure buzzer follows simulation seconds at a fixed 420 Hz',()=>{
  for(const rate of [1,2,4]){
    const mix=new RailMixer(hz,{code:'K1',number:'312025'})
    mix.event({name:'buzzer',at:3.6,side:-1})
    const n=Math.round(.8*hz/rate)
    const l=new Float32Array(n+480),r=l.slice()
    for(let i=0;i<l.length;i+=128){
      mix.time=3.6+i*rate/hz
      mix.buzzer(l,r,i,Math.min(128,l.length-i),rate)
    }
    assert.ok(tone(l.subarray(0,n),420)>.04)
    assert.ok(tone(l.subarray(0,n),541)<.003)
    assert.ok(r.subarray(n-400,n-80).some(x=>Math.abs(x)>.02))
    assert.ok(l.subarray(n).every(x=>x===0))
    assert.equal(mix.buzzerAt,-Infinity)
  }
})

test('a paused departure buzzer keeps its position, follows rate changes and cancels on reopening',()=>{
  const mix=new RailMixer(hz,{code:'K2',number:'2045'})
  const l=new Float32Array(hz),r=l.slice()
  mix.event({name:'buzzer',at:0,side:1})
  mix.buzzer(l,r,0,4800,1)
  mix.time=.2
  mix.buzzer(l,r,0,hz,0)
  assert.equal(mix.buzzerAt,0)
  l.fill(0)
  mix.buzzer(l,r,0,hz,4)
  assert.ok(tone(l.subarray(0,3600),420)>.04)
  assert.ok(l.subarray(3600).every(x=>x===0))
  mix.event({name:'buzzer',at:2,side:1})
  mix.event({name:'unlock',at:2.1,side:1})
  assert.equal(mix.buzzerAt,-Infinity)
  const tokyo=new RailMixer(hz,{code:'G'})
  tokyo.event({name:'buzzer',at:0,side:1})
  assert.equal(tokyo.buzzerAt,-Infinity)
})

test('the departure event reaches the stereo mixer without interrupting the PA',()=>{
  const wav=readFileSync('public/audio/field.wav')
  const pcm=wav.buffer.slice(wav.byteOffset,wav.byteOffset+wav.byteLength)
  for(const rate of [1,4]){
    const mix=new RailMixer(hz,{code:'K1',number:'312025',index,pcm})
    const sim=simulation()
    sim.phase='closed'
    sim.notch=sim.speed=0
    sim.elapsed=3.6
    const audio=new RailAudio({},sim.course.line)
    audio.pa={say:()=>assert.fail('no speech for the buzzer'),stop:()=>{},setVolume:()=>{}}
    audio.post=msg=>mix.receive(msg)
    audio.update(sim,'cab',false,1,rate)
    audio.event('buzzer',sim)
    const length=Math.round(hz*1.2/rate)
    const l=new Float32Array(length),r=l.slice()
    for(let i=0;i<length;i+=128){
      sim.elapsed=3.6+i*rate/hz
      audio.update(sim,'cab',false,1,rate)
      mix.render(l,r,i,Math.min(128,length-i))
    }
    for(const x of [l,r]){
      assert.ok(tone(x.subarray(0,.8*hz/rate),420)>.04)
      assert.ok(tone(x.subarray(.9*hz/rate),420)<.007)
    }
    audio.dispose()
  }
})
