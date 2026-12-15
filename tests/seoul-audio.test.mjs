import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {RailMixer} from '../public/audio/rail.js'
import index from '../public/audio/regions.json' with {type:'json'}
import {StationPA,bulletin} from '../src/seoul/announcement.ts'
import {transferLead,transferMusic} from '../src/seoul/transfer-music.ts'

function approach(code,name,dir=1){
  const target={stop:{code:'141',name,en:'Guro'}}
  return {target,plan:{line:{code}},course:{dir,doorSide:()=>-1}}
}
test('the PA names the other corridor only where the train is about to diverge',()=>{
  for(const [key,station,other] of [
    ['K1','구로','수원'],['K1D','구로','인천'],['K1S','금천구청','광명'],
    ['K1G','금천구청','수원'],['K1S','병점','서동탄'],['K1D','병점','천안'],
    ['Kc','가좌','서울역'],['KcS','가좌','용산'],
  ]){
    const trip=approach(key,station)
    const pa=bulletin('approach',trip)
    assert.ok(pa.transfer&&pa.ko.includes(other+' 방면'),pa.ko)
    assert.ok(!bulletin('approach',approach(key,station,-1)).transfer)
    assert.ok(!bulletin('approach',{...trip,final:trip.target}).transfer)
  }
})

test('a late voice list, missing voice or cancelled retry cannot suppress a new Korean message',async t=>{
  const globals=['speechSynthesis','SpeechSynthesisUtterance']
  const old=globals.map(k=>Object.getOwnPropertyDescriptor(globalThis,k))
  t.after(()=>globals.forEach((k,i)=>{
    if(old[i])Object.defineProperty(globalThis,k,old[i])
    else delete globalThis[k]
  }))
  const voices=[],spoken=[]
  const synth=globalThis.speechSynthesis=Object.assign(new EventTarget(),{
    getVoices:()=>voices,speak:line=>spoken.push(line),cancel(){}
  })
  globalThis.SpeechSynthesisUtterance=class {constructor(text){this.text=text}}
  const pa=new StationPA({})
  const trip=approach('K1','종로5가')
  pa.say('approach',trip,1,1)
  pa.stop()
  pa.say('approach',trip,1,1)
  voices.push({name:'Google',lang:'ko-KR'},{name:'유나',lang:'ko_KR',localService:true})
  synth.dispatchEvent(new Event('voiceschanged'))
  assert.equal(spoken.length,1)
  assert.equal(spoken[0].voice,voices[1])
  assert.match(spoken[0].text,/종로오가/)
  spoken[0].onerror()
  await new Promise(r=>setTimeout(r,90))
  assert.equal(spoken[1].lang,'ko-KR')
  assert.equal(spoken[1].voice,voices[0])
  pa.say('close',trip,1,1)
  spoken[2].onerror()
  pa.stop()
  await new Promise(r=>setTimeout(r,90))
  assert.equal(spoken.length,3)
})

test('the warning has the measured carrier bands, distinct from the mechanical opening',()=>{
  const wav=readFileSync('public/audio/field.wav')
  const pcm=wav.buffer.slice(wav.byteOffset,wav.byteOffset+wav.byteLength)
  for(const [code,first,second] of [['K1',541,541],['K4',823,671],['K5',836,698],['K9',532,532]]){
    const engine=new RailMixer(48000,{code,index,pcm})
    const tone=(key,t,f)=>{
      const start=engine.regions[key][0]+Math.round(index.rate*t)
      const n=Math.round(index.rate*.145)
      let x=0,y=0
      for(let i=0;i<n;i++){
        const sample=engine.samples[(start+i)*2]/32768
        x+=sample*Math.cos(2*Math.PI*f*i/index.rate)
        y+=sample*Math.sin(2*Math.PI*f*i/index.rate)
      }
      return 2*Math.hypot(x,y)/n
    }
    for(const [t,f] of [[.99,first],[code==='K5'?1.29:1.65,second]]){
      assert.ok(tone('krClose',t,f)>.045,code+' '+f)
      assert.ok(tone('krOpen',t,f)<.018)
      assert.ok(tone('krClose',t,985)<.018)
    }
    const played=[]
    engine.play=key=>played.push(key)
    for(const name of ['arrival','unlock','opened','close','lock','depart'])engine.event({name,at:0,side:1})
    assert.deepEqual(played.filter(k=>!['valve','breathe','release'].includes(k)),['krOpen','krClose'])
  }
})

test('both transfer arrangements duck underneath the voice and end within eight seconds',()=>{
  const source={connect(){},start(){},stop(){this.stops++},stops:0}
  const ctx={
    createBuffer:(channels,n,rate)=>{
      const data=Array.from({length:channels},()=>new Float32Array(n))
      return {rate,getChannelData:c=>data[c]}
    },
    createBufferSource:()=>source,
    createGain:()=>({connect(){},gain:{setValueAtTime(){},linearRampToValueAtTime(){}}})
  }
  for(const [i,korail] of [true,false].entries()){
    const stop=transferMusic(ctx,korail,.8,1)
    const {buffer}=source
    const signal=buffer.getChannelData(0)
    assert.equal(signal.length,8*buffer.rate)
    const peak=t=>signal.slice(t*buffer.rate,(t+1)*buffer.rate).reduce((p,x)=>Math.max(p,Math.abs(x)),0)
    assert.ok(peak(0)>.12&&peak(0)<.4)
    assert.ok(peak(4)<.35*peak(0))
    assert.ok(transferLead(1)<4&&transferLead(1)>2&&transferLead(2)<transferLead(1))
    stop();stop()
    assert.equal(source.stops,i+1)
  }
})
