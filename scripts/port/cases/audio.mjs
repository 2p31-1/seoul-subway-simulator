// src/audio.ts와 seoul/announcement.ts: 한 구간을 운행하며 믹서와 방송에 전달되는 것을 차례로 기록한다.
// 음향 장치, 음성 합성, 자막, 타이머는 대역이다. 시각은 틱마다 .0167초 흐른다(타이머와 같은 순간을 피한다).
import fs from 'node:fs'
import {RailAudio} from '../../../src/audio.ts'
import {loadDynamics} from '../../../src/seoul/dynamics.ts'
import {Simulation} from '../../../src/simulation.ts'
import {trip} from '../fixture.mjs'

if(await loadDynamics(fs.readFileSync(new URL('../../../public/wasm/rail_core.wasm',import.meta.url)))!=='wasm')throw Error('rail_core.wasm')
const tick=.0167
const yuna={voiceURI:'ko.yuna',name:'Yuna',lang:'ko-KR',localService:true},eddy={voiceURI:'ko.eddy',name:'Eddy (한국어)',lang:'ko_KR',localService:true}
const albert={voiceURI:'en.albert',name:'Albert',lang:'en-US',localService:true,default:true},daniel={voiceURI:'gb.daniel',name:'Daniel',lang:'en-GB',localService:true}
const samantha={voiceURI:'en.samantha',name:'Samantha',lang:'en-US',localService:true},thomas={voiceURI:'fr.thomas',name:'Thomas',lang:'fr-FR',localService:true}
const all=[thomas,albert,daniel,eddy,samantha,yuna]
// [노선, 역, 방향, 설정]. voices는 [틱, 목록], speech는 발화마다 [시작까지, 끝까지, 끝난 방식]을 차례로 되풀이한다.
const well=[[6,200,'end']]
const trips={
  interchange:['K3','잠원',1,{camera:'cab',voices:[[0,all]],speech:well,ticks:9000}],
  'fast 2':['K2','교대',1,{camera:'window',car:4,rate:2,voices:[[0,all]],speech:well,ticks:6000}],
  'fast 4':['K1','구로',1,{camera:'passenger',car:20,rate:4,voices:[[0,all]],speech:well,ticks:4000}],
  express:['K9X',3,-1,{camera:'front',voices:[[0,[daniel,albert,eddy]]],speech:well,ticks:9000}],
  'no voices':['K4','사당',-1,{camera:'exterior',voices:[],speech:well,ticks:9000}],
  'late voices':['K5','천호',1,{camera:'cab',voices:[[610,[thomas]],[640,all]],speech:well,ticks:9000}],
  'Korean only':['Ke','김포공항',-1,{camera:'cab',voices:[[0,[yuna]]],speech:well,ticks:9000}],
  'first voice fails':['K7','건대입구',1,{camera:'cab',voices:[[0,all]],speech:[[0,3,'error'],[5,90,'end']],ticks:9000}],
  'no voice starts':['Kc','용산',1,{camera:'cab',voices:[[0,all]],speech:[[0,0,'never']],ticks:9000}],
  'stops half way':['Kn',0,1,{camera:'cab',voices:[[0,all]],speech:[[4,60,'error']],ticks:9000}],
  'pause and volume':['K6','약수',1,{camera:'cab',voices:[[0,all]],speech:well,ticks:9000,
    paused:[[330,420],[4000,4100]],volume:[[0,.74],[3000,.3],[3400,.5],[6000,0],[6200,1]]}],
  // 환승 음악이 나오는 동안에도 음량이 바뀌고 꺼진다.
  'volume in the music':['K3','잠원',1,{camera:'cab',voices:[[0,all]],speech:well,ticks:9000,volume:Array.from({length:450},(_,i)=>[i*20,i%2?.3:1.4])}],
  'music cut off':['K3','잠원',1,{camera:'cab',voices:[[0,all]],speech:well,ticks:9000,volume:Array.from({length:60},(_,i)=>[[i*150,.6],[i*150+149,0]]).flat()}],
  // 자막 설정. 소리가 나는 동안의 자막은 말하는 데 맞추어 나뉘어 넘어간다.
  'captions with voices':['K3','잠원',1,{camera:'cab',voices:[[0,all]],speech:[[6,900,'end']],ticks:9000,captions:[[0,true]]}],
  'captions switched':['K2','교대',1,{camera:'cab',rate:2,voices:[[0,all]],speech:[[6,700,'end'],[9,400,'end']],ticks:6000,
    captions:[[0,true],[300,false],[420,true],[2500,null],[4000,false],[5000,true]]}],
  'captions off without voices':['K4','사당',-1,{camera:'cab',voices:[],speech:well,ticks:9000,captions:[[0,null],[2500,false],[7500,true]]}],
  'captions and a voice that fails':['K7','건대입구',1,{camera:'cab',voices:[[0,all]],speech:[[0,3,'error'],[5,90,'error'],[5,800,'end']],ticks:9000,captions:[[0,true]]}],
  'captions in silence':['K6','약수',1,{camera:'cab',voices:[[0,all]],speech:[[6,500,'end']],ticks:9000,captions:[[0,true]],volume:[[0,0],[3000,.3],[5000,0],[7000,1]]}],
  ...Object.fromEntries(['overspeed','collision','buffer'].map((cause,i)=>['derailed '+cause,['K3','옥수',1,{camera:'cab',voices:[[0,all]],speech:well,
    ticks:3200,rate:i?1:2,derail:[2700-200*i,cause,2*i,i%2?-1:1]}]])),
}
const listener=({type,at,speed,position,camera,half,earOffset,passing,rate,paused,volume,station,tunnel,curve,power,regen,air,cutOut,pump,pumpAt,turnouts,
  carIndex,motor,cylinder,side,doors,drive,notch,derailment:d})=>type==='frame'&&Float64Array.from([at,speed,position,['cab','passenger','window','exterior','front'].indexOf(camera),
  half,earOffset,passing,rate,paused,volume,station,tunnel,curve,power,regen,air,cutOut,pump,pumpAt,carIndex,motor,cylinder,side,doors,drive,notch,
  d?['overspeed','collision','buffer'].indexOf(d.cause):-1,d?.speed??0,d?.side??0,d?.elapsed??0,d?.duration??0,d?.car??0,
  ...turnouts.flatMap(t=>[t.toe,t.frog,t.side,t.turn,t.number])],Number)

async function ride([route,station,dir,setup]){
  const {plan,course,input}=await trip(route,station,dir)
  if(plan.service||plan.train)throw Error('시각표 없는 운행이어야 한다')
  const saved=Object.fromEntries(['setTimeout','clearTimeout','speechSynthesis','SpeechSynthesisUtterance','document','AudioWorkletNode','fetch']
    .map(k=>[k,Object.getOwnPropertyDescriptor(globalThis,k)]))
  const put=(k,value)=>Object.defineProperty(globalThis,k,{value,configurable:true,writable:true})
  let now=0,k=0,timers=[],spoken=0
  const log=[],frames=[]
  const say=(...row)=>log.push([k,...row])
  const music={source:undefined}
  const context={state:'running',sampleRate:48000,destination:{},audioWorklet:{addModule:async()=>{}},get currentTime(){return now},
    createBuffer:(_,length,sampleRate)=>{const data=[0,1].map(()=>new Float32Array(length));return {length,sampleRate,getChannelData:i=>data[i]}},
    createGain:()=>{
      const gain={level:1,get value(){return gain.level},set value(v){gain.level=v},cancelScheduledValues(){},setValueAtTime(){},
        linearRampToValueAtTime(v,at){if(!v)music.fade=Math.round((at-now)*1e6)/1e6},
        setTargetAtTime(v,_,seconds){gain.level=v;say('music-volume',v,seconds)}}
      music.gain=gain
      return {gain,connect(){},disconnect(){}}
    },
    createBufferSource:()=>{
      const gain=()=>music.gain
      const source={connect(){},disconnect(){},start(){
        say('music',gain().level,source.buffer.length)
        source.timer=setTimeout(()=>source.onended(),source.buffer.length/source.buffer.sampleRate*1000)
      },stop(){clearTimeout(source.timer);say('music-stop',music.fade)}}
      return source
    }}
  try{
    put('fetch',async()=>({ok:true,json:async()=>({}),arrayBuffer:async()=>new ArrayBuffer(0)}))
    put('AudioWorkletNode',class{port={postMessage(m){
      if(m.type==='event')say('event',m.name,m.at,m.side)
      if(m.type==='frame'&&(k%25===0||m.derailment&&k<setup.derail[0]+4))frames.push([k,listener(m)])
    },close(){}};connect(){};disconnect(){}})
    const heard=new Set()
    let line
    put('speechSynthesis',{voices:[],getVoices(){return this.voices},addEventListener:(_,f)=>heard.add(f),removeEventListener:(_,f)=>heard.delete(f),
      cancel(){say('silence');clearTimeout(line?.timer)},
      speak(u){
        line=u
        say('speak',u.text,u.voice.voiceURI,u.rate,u.volume)
        const [start,end,how]=setup.speech[spoken++%setup.speech.length]
        if(how==='never')return
        const finish=()=>{u.timer=setTimeout(()=>u['on'+how](),(end-start+.5)*tick*1000)}
        if(start)u.timer=setTimeout(()=>{u.onstart();finish()},(start+.5)*tick*1000)
        else finish()
      }})
    put('SpeechSynthesisUtterance',class{constructor(text){this.text=text}})
    const hud={append(el){el.hud=true}}
    put('document',{getElementById:id=>id==='heads-up'?hud:null,createElement:kind=>{
      const parts=[]
      return kind==='span'?{}:{style:{},setAttribute(){},get textContent(){return parts.join()},remove(){say('caption',[])},
        append(p){if(p!=='\n'){parts.push(p);say('caption',parts.map(p=>[p.lang,p.textContent]))}}}
    }})
    const audio=new RailAudio(context,plan.line)
    await audio.init()
    if(!audio.ready)throw Error('RailAudio')
    // 여기부터 타이머는 이 함수가 움직인다.
    put('setTimeout',(f,ms=0)=>{const t={f,due:now+ms/1000};timers.push(t);return t})
    put('clearTimeout',t=>{timers=timers.filter(x=>x!==t)})
    const sim=new Simulation(course,plan,setup.derail?'drive':'ride')
    sim.events=name=>audio.event(name,sim)
    const value=(list,fallback)=>list?.findLast(([at])=>at<=k)?.[1]??fallback
    for(;k<setup.ticks&&sim.phase!=='end';k++){
      now=k*tick
      const voices=setup.voices.find(([at])=>at===k)?.[1]
      if(voices){speechSynthesis.voices=voices;for(const f of [...heard])f()}
      const paused=!!setup.paused?.some(([a,b])=>a<=k&&k<b),rate=sim.derailment?1:setup.rate??1
      if(setup.derail){
        if(k===60)sim.useDoor()
        if(k===400)sim.setNotch(5)
        if(k===setup.derail[0])sim.derail(...setup.derail.slice(1))
      }
      if(!paused)sim.step(tick*rate)
      audio.captions=value(setup.captions)??undefined
      audio.update(sim,setup.camera,paused,value(setup.volume,.74),sim.derailment?1:rate,setup.car??0,k%3?Infinity:500-k/20)
      for(let t;t=timers.filter(t=>t.due<=now).sort((a,b)=>a.due-b.due)[0];){timers=timers.filter(x=>x!==t);t.f()}
    }
    if(!setup.captions&&!log.some(r=>r[1]==='speak'||r[1]==='caption'))throw Error('방송 없음 '+route)
  }finally{
    for(const [k,d] of Object.entries(saved))d?Object.defineProperty(globalThis,k,d):delete globalThis[k]
  }
  return {input:{...input,start:plan.start,stops:plan.stopIndices??null,tick,ended:k,setup},
    // 자막은 줄마다 붙고 지워진다. 그 순간에 남는 것만 본다.
    output:{log:log.filter((r,i)=>r[1]!=='caption'||log[i+1]?.[1]!=='caption'||log[i+1][0]!==r[0]),frames}}
}
export default Object.fromEntries(Object.entries(trips).map(([name,spec])=>[name,()=>ride(spec)]))
