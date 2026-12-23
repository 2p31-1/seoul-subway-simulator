import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {RailMixer} from '../public/audio/rail.js'
import index from '../public/audio/regions.json' with {type:'json'}
import {StationPA,bulletin,subtitles} from '../src/seoul/announcement.ts'
import {transferLead,transferMusic} from '../src/seoul/transfer-music.ts'

const ride={plan:{line:{code:'K1'}},course:{dir:1,doorSide:()=>1},
  target:{stop:{code:'134',name:'남영',en:'Namyeong'}}}

function environment(t,voices,Utterance=class {constructor(text){this.text=text}}){
  t.mock.timers.enable({apis:['setTimeout']})
  const spoken=[],captions=[]
  const synth=voices&&Object.assign(new EventTarget(),{
    speak:line=>spoken.push(line),getVoices:()=>voices,cancel(){}
  })
  const globals={
    speechSynthesis:synth,
    SpeechSynthesisUtterance:Utterance,
    document:{
      getElementById:()=>({append:el=>captions.push(el)}),
      createElement:()=>({
        style:{},children:[],textContent:'',setAttribute(){},
        append(...parts){
          for(const part of parts){
            if(typeof part!=='string')this.children.push(part)
            this.textContent+=part.textContent??part
          }
        },
        remove(){captions.splice(captions.indexOf(this),1)}
      })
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
test('a permanently empty voice list never invokes the platform default',t=>{
  const {pa,spoken,captions}=environment(t,[])
  pa.say('approach',ride,1,1)
  t.mock.timers.tick(950)
  assert.deepEqual(spoken,[])
  assert.match(captions[0].textContent,/남영역.*오른쪽.*\nNamyeong.*right/)
  assert.deepEqual(captions[0].children.map(el=>el.lang),['ko','en'])
})
test('a Korean-only system captions English, including when an English voice disappears',t=>{
  const ko={lang:'ko-KR',name:'유나',default:true}
  const voices=[ko,{lang:'en-US',name:'Samantha'}]
  const {pa,spoken,captions}=environment(t,voices)
  pa.say('approach',ride,1,1)
  voices.pop()
  spoken[0].onend()
  t.mock.timers.tick(180)
  t.mock.timers.tick(250)
  assert.deepEqual(spoken.map(u=>u.voice),[ko])
  assert.match(captions[0].textContent,/Namyeong.*right/)
  assert.equal(captions[0].children[0].lang,'en')
})
test('a late British English voice can read a departure without changing the Korean voice',t=>{
  const ko={lang:'ko_KR',name:'유나',default:true}
  const en={lang:'en_GB',name:'Daniel'}
  const voices=[ko]
  const {pa,spoken,synth,captions}=environment(t,voices)
  const current={}
  pa.say('depart',{...ride,current,calls:[current],final:{stop:{name:'인천',en:'Incheon'}}},1,1)
  spoken[0].onend()
  t.mock.timers.tick(200)
  voices.push({lang:'ja-JP',name:'Kyoko'})
  synth.dispatchEvent(new Event('voiceschanged'))
  assert.equal(spoken.length,1)
  voices.push(en)
  synth.dispatchEvent(new Event('voiceschanged'))
  assert.deepEqual(spoken.map(u=>u.voice),[ko,en])
  assert.deepEqual(spoken.map(u=>u.lang),['ko-KR','en-GB'])
  assert.match(spoken[1].text,/bound for Incheon/)
  assert.doesNotMatch(spoken[1].text,/\p{Script=Hangul}/u)
  spoken[1].onend()
  t.mock.timers.tick(2000)
  assert.deepEqual(captions,[])
})
test('an English failure retries only another English voice and then switches to subtitles',t=>{
  const ko={lang:'ko-KR',name:'기본',default:true,localService:true}
  const us={lang:'en-US',name:'Samantha',voiceURI:'v1',localService:true}
  const au={lang:'en-AU',name:'Karen',voiceURI:'v2',localService:true}
  const {pa,spoken,captions}=environment(t,[ko,us,{...us},au])
  pa.say('approach',ride,1,1)
  spoken[0].onend()
  t.mock.timers.tick(181)
  spoken[1].onerror()
  t.mock.timers.tick(51)
  assert.deepEqual(spoken.map(u=>u.voice),[ko,us,au])
  assert.equal(spoken[2].lang,'en-AU')
  assert.equal(spoken[2].text,spoken[1].text)
  spoken[2].onerror()
  t.mock.timers.tick(600)
  assert.equal(spoken.length,3)
  assert.match(captions[0].textContent,/Namyeong.*right/)
})
test('failure of the sole English voice never issues an unvoiced retry',t=>{
  const {pa,spoken,captions}=environment(t,[{lang:'ko-KR',name:'유나'},{lang:'en-US',name:'Samantha'}])
  pa.say('approach',ride,1,1)
  spoken[0].onend()
  t.mock.timers.tick(181)
  spoken[1].onerror()
  t.mock.timers.tick(600)
  assert.equal(spoken.length,2)
  assert.match(captions[0].textContent,/Namyeong.*right/)
})
test('a browser that silently substitutes its Korean default is not sent the English prompt',t=>{
  const ko={lang:'ko-KR',name:'유나'}
  class FixedVoice {
    constructor(text){this.text=text}
    set voice(value){}
    get voice(){return ko}
  }
  const {pa,spoken,captions}=environment(t,[ko,{lang:'en-US',name:'Samantha'}],FixedVoice)
  pa.say('approach',ride,1,1)
  spoken[0].onend()
  t.mock.timers.tick(180)
  t.mock.timers.tick(50)
  assert.equal(spoken.length,1)
  assert.match(captions[0].textContent,/Namyeong.*right/)
})
test('mute cancels a pending English voice lookup as well as speech',t=>{
  const voices=[{lang:'ko-KR',name:'유나'}]
  const {pa,spoken,captions,synth}=environment(t,voices)
  pa.say('approach',ride,1,1)
  spoken[0].onend()
  t.mock.timers.tick(181)
  pa.setVolume(0)
  voices.push({lang:'en-US',name:'Samantha'})
  synth.dispatchEvent(new Event('voiceschanged'))
  t.mock.timers.tick(600)
  assert.deepEqual(captions,[])
  assert.equal(spoken.length,1)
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
const speaker=updates=>({currentTime:1,createBuffer:(_,n)=>({getChannelData:()=>new Float32Array(n)}),
  createBufferSource:()=>({connect(){},start(){},stop(){}}),
  createGain:()=>({connect(){},gain:{setTargetAtTime:v=>updates.push(v),setValueAtTime(){},linearRampToValueAtTime(){}}})})
test('transfer lead, ducking and live volume follow playback controls',()=>{
  const updates=[],ctx=speaker(updates)
  assert.ok(transferLead(4)<transferLead(2))
  const stop=transferMusic(ctx,false,.9,4)
  stop.setVolume(.3)
  stop()
  stop.setVolume(.7)
  assert.deepEqual(updates,[.3])
})

const both=[{lang:'ko-KR',name:'유나'},{lang:'en-US',name:'Samantha'}]
test('captions follow the voice line by line, then go',t=>{
  const {pa,spoken,captions}=environment(t,both)
  pa.captions=true
  pa.say('approach',ride,1,1)
  assert.equal(captions.length,0,'the voice has not begun')
  spoken[0].onstart()
  const {ko,en}=bulletin('approach',ride,1)
  const parts=subtitles(ko,'ko-KR',1)
  assert.equal(parts.map(p=>p.text).join(' '),ko)
  assert.equal(captions[0].textContent,parts[0].text)
  assert.equal(captions[0].children[0].lang,'ko')
  spoken[0].onend()
  t.mock.timers.tick(181)
  spoken[1].onstart()
  assert.equal(captions.length,1)
  assert.equal(captions[0].textContent,subtitles(en,'en-US',1)[0].text)
  spoken[1].onend()
  t.mock.timers.tick(801)
  assert.equal(captions.length,0)
})
test('a long line is shown in parts at the pace of the voice',t=>{
  const {pa,spoken,captions}=environment(t,both)
  Object.assign(pa.context,speaker([]))
  pa.captions=true
  const long={...ride,target:{stop:{code:'133',name:'서울역',en:'Seoul Station',transfers:['K4','Kc','Ke']}}}
  pa.say('approach',long,1,1)
  t.mock.timers.tick(1000*transferLead(1)+20)
  spoken[0].onstart()
  const parts=subtitles(bulletin('approach',long,1).ko,'ko-KR',1)
  assert.ok(parts.length>2&&parts[0].at===0)
  for(const [i,p] of parts.entries()){
    assert.equal(captions[0].textContent,p.text)
    if(parts[i+1])t.mock.timers.tick(Math.ceil((parts[i+1].at-p.at)*1000)+1)
  }
  // Turned off and on again in the middle of the line.
  pa.captions=false
  assert.equal(captions.length,0)
  pa.captions=true
  assert.equal(captions[0].textContent,parts.at(-1).text)
  pa.setVolume(0)
  assert.equal(captions.length,0)
})
test('captions turned off stay away without a voice, and turned on they come in silence',t=>{
  const {pa,captions}=environment(t,[])
  pa.captions=false
  pa.say('approach',ride,1,1)
  t.mock.timers.tick(2000)
  assert.equal(captions.length,0)
  pa.captions=undefined
  pa.say('approach',ride,0,1)
  assert.equal(captions.length,0)
  pa.captions=true
  pa.say('approach',ride,0,1)
  assert.match(captions[0].textContent,/남영역.*\nNamyeong/)
  t.mock.timers.tick(9001)
  assert.equal(captions.length,0)
})
test('a spoken caption gives way to the short one when the voice breaks off',t=>{
  const {pa,spoken,captions}=environment(t,both)
  pa.captions=true
  pa.say('approach',ride,1,1)
  spoken[0].onstart()
  spoken[0].onerror()
  assert.equal(captions.length,1)
  assert.equal(captions[0].textContent,bulletin('approach',ride,4).ko)
})
