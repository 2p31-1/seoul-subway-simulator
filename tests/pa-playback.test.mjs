import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {RailMixer} from '../public/audio/rail.js'
import index from '../public/audio/regions.json' with {type:'json'}
import {StationPA,bulletin} from '../src/seoul/announcement.ts'
import {transferLead,transferMusic} from '../src/seoul/transfer-music.ts'

const ride={plan:{line:{code:'K1'}},course:{dir:1,doorSide:()=>1},
  target:{stop:{code:'134',name:'남영',en:'Namyeong'}}}

function environment(t,voices){
  t.mock.timers.enable({apis:['setTimeout']})
  const spoken=[],captions=[]
  const synth=voices&&Object.assign(new EventTarget(),{
    speak:line=>spoken.push(line),getVoices:()=>voices,cancel(){}
  })
  const globals={
    speechSynthesis:synth,
    SpeechSynthesisUtterance:class {constructor(text){this.text=text}},
    document:{
      getElementById:()=>({append:el=>captions.push(el)}),
      createElement:()=>({style:{},setAttribute(){},remove(){captions.splice(captions.indexOf(this),1)}})
    }
  }
  for(const [key,value] of Object.entries(globals)){
    const saved=Object.getOwnPropertyDescriptor(globalThis,key)
    Object.defineProperty(globalThis,key,{configurable:true,value})
    t.after(()=>saved?Object.defineProperty(globalThis,key,saved):delete globalThis[key])
  }
  return {spoken,captions,pa:new StationPA({}),synth}
}

test('missing Korean voice uses a caption plus the installed English voice, including door close',t=>{
  const {pa,spoken,captions}=environment(t,[{lang:'en_US',name:'Samantha'}])
  pa.say('approach',ride,.8,4)
  t.mock.timers.tick(251)
  assert.match(captions[0].textContent,/남영역.*오른쪽/)
  assert.equal(spoken[0].lang,'en-US')
  assert.match(spoken[0].text,/Namyeong.*right/)
  pa.say('close',ride,.8,1)
  t.mock.timers.tick(251)
  assert.equal(spoken[1].text,'Doors closing.')
  pa.setVolume(0)
  assert.equal(captions.length,0)
  t.mock.timers.tick(5000)
  assert.equal(spoken.length,2)
})
test('a silent or missing engine preserves the station and exit in both languages',t=>{
  const {pa,captions}=environment(t)
  pa.say('approach',ride,1,1)
  assert.match(captions[0].textContent,/남영역.*오른쪽.*\nNamyeong.*right/)
  t.mock.timers.tick(9100)
  assert.equal(captions.length,0)
})
test('a voice that never starts cannot block the other language or replay a cancelled utterance',t=>{
  const {pa,spoken,captions}=environment(t,[{lang:'ko-KR',name:'유나'},{lang:'en-US',name:'Samantha'}])
  pa.say('approach',ride,1,4)
  pa.setVolume(.2)
  t.mock.timers.tick(800)
  assert.match(captions[0].textContent,/남영/)
  assert.equal(spoken[1].lang,'en-US')
  assert.equal(spoken[1].volume,.27)
  spoken[0].onend()
  pa.stop()
  t.mock.timers.tick(5000)
  assert.equal(captions.length,0)
  assert.equal(spoken.length,2)
})
test('fast announcements retain transfers, terminal and branch direction without station repetitions',()=>{
  for(const rate of [2,4]){
    const target={stop:{code:'136',name:'노량진',en:'Noryangjin',transfers:['K9']}}
    const fast=bulletin('approach',{...ride,target,final:target},rate)
    assert.match(fast.ko,/종착역.*노량진역.*오른쪽.*9호선/)
    assert.match(fast.en,/Last stop.*Noryangjin.*right.*Line 9/)
    assert.equal(fast.en.match(/Noryangjin/g).length,1)
    const guro=bulletin('approach',{...ride,target:{stop:{code:'141',name:'구로',en:'Guro'}}},rate)
    assert.match(guro.ko,/수원 방면/)
    assert.match(guro.en,/Suwon/)
  }
})
test('the 4x door cue spans the lock and keeps its pitch when changing speed',()=>{
  const wav=readFileSync('public/audio/field.wav')
  const pcm=wav.buffer.slice(wav.byteOffset,wav.byteOffset+wav.byteLength)
  const mix=new RailMixer(48000,{code:'K1',index,pcm})
  const frame={type:'frame',position:0,at:0,speed:0,rate:1,paused:false}
  mix.receive(frame)
  mix.event({name:'close',side:-1,at:0})
  const voice=mix.voices.find(v=>v.door==='krClose')
  voice.cursor=index.rate
  for(const rate of [2,4]){
    mix.receive({...frame,rate,at:1})
    assert.equal(voice.cursor,index.rate/rate)
    assert.equal(voice.frames,Math.ceil(3.82*index.rate/rate))
    assert.equal(mix.regions['krOpen'+rate][1],Math.ceil(2.36*index.rate/rate))
    const tone=f=>{
      const n=index.rate*.12
      let x=0,y=0
      for(let i=0;i<n;i++){
        const a=2*Math.PI*f*i/index.rate
        const sample=mix.samples[2*(voice.start+voice.cursor+i)]/32768
        x+=sample*Math.cos(a);y+=sample*Math.sin(a)
      }
      return 2*Math.hypot(x,y)/n
    }
    assert.ok(tone(541)>.04)
    assert.ok(tone(541*rate)<.018)
  }
})
test('transfer lead, ducking and live volume follow playback controls',()=>{
  const updates=[],source={connect(){},start(){},stop(){}}
  const ctx={currentTime:1,createBuffer:(_,n)=>({getChannelData:()=>new Float32Array(n)}),
    createBufferSource:()=>source,
    createGain:()=>({connect(){},gain:{setTargetAtTime:v=>updates.push(v),setValueAtTime(){},linearRampToValueAtTime(){}}})}
  assert.ok(transferLead(4)<transferLead(2))
  const stop=transferMusic(ctx,false,.9,4)
  stop.setVolume(.3)
  stop()
  stop.setVolume(.7)
  assert.deepEqual(updates,[.3])
})
