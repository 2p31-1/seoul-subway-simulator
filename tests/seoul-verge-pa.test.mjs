import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {Simulation} from '../src/simulation.ts'
import {departure} from '../src/seoul/network.ts'
import {bulletin,StationPA} from '../src/seoul/announcement.ts'
import {barriers} from '../src/scene/verge.ts'

function ride(key,from,dir=1){
  const index=db[key==='K9X'?'K9':key].stops.findIndex(([,name])=>name===from)
  const {plan,tracks}=departure(db,key,index,dir)
  return new Simulation(new Course(plan.line,dir,tracks),plan,'ride')
}
test('Noryangjin PA uses the door side and transfer of the actual target on all through services',()=>{
  for(const key of ['K1','K1D','K1S'])for(const dir of [1,-1]){
    const sim=ride(key,dir===1?'용산':'대방',dir)
    const {transfer,korail,ko,en}=bulletin('approach',sim)
    assert.ok(transfer&&korail)
    assert.match(ko,/노량진역.*9호선으로/)
    assert.match(en,/Noryangjin.*1 3 6.*Line number 9/)
    assert.ok(en.includes(sim.course.doorSide(sim.target)<0?'left':'right'))
    assert.equal(bulletin('close',sim).transfer,false)
    assert.doesNotMatch(bulletin('depart',sim).ko,/undefined/)
  }
})
test('interchanges include renamed stations, avoid homonyms and deduplicate branches',()=>{
  const stations=key=>ride(key,db[key].stops[0][1]).plan.line.stops
  const links=(key,name)=>stations(key).find(s=>s.name===name).transfers
  assert.deepEqual(links('K2','신촌'),[])
  assert.deepEqual(links('K5','양평'),[])
  assert.deepEqual(links('K4','총신대입구'),['K7'])
  assert.deepEqual(links('K7','이수'),['K4'])
  assert.deepEqual(links('K2','신도림'),['K1'])
  const plain=bulletin('approach',ride('K1','용산',-1))
  assert.equal(plain.transfer,false)
  assert.match(plain.en,/Namyeong/)
  const metro=bulletin('approach',ride('K2','강남'))
  assert.ok(metro.transfer&&!metro.korail)
  assert.match(metro.en,/Line number 3/)
})
test('walls stay on their geographic side, end outside platforms and span both tracks at Banghak',()=>{
  for(const [from,to,dir,expected] of [['소사','역곡',-1,-1],['역곡','소사',1,1],['방학','도봉',-1,0],['도봉','방학',1,0]]){
    const {course,current,target}=ride('K1',from,dir)
    assert.equal(target.stop.name,to)
    const [run]=barriers(course,current.d,target.d)
    assert.ok(run.a>current.d+current.half&&run.z<target.d-target.half)
    const mid=(run.a+run.z)/2
    assert.equal(course.tunnel(mid),false)
    assert.ok(run.side*course.layoutSign(mid)===expected)
    assert.equal(barriers(course,mid-5,mid+5)[0].a,mid-5)
  }
})
test('a branch PA names the other branch only before the split',()=>{
  const main=bulletin('approach',ride('K5','천호'))
  const spur=bulletin('approach',ride('K5M','천호'))
  assert.ok(main.transfer&&spur.transfer)
  assert.match(main.ko,/마천행/)
  assert.match(spur.en,/Hanam Geomdansan/)
  assert.equal(bulletin('approach',ride('K5M','둔촌동',-1)).transfer,false)
  assert.match(bulletin('approach',ride('K5','화곡',1)).ko,/까치산역.*양천구청, 신도림 방면.*2호선 지선 열차/)
})
test('the PA queues English after Korean and never resumes a cancelled announcement',async t=>{
  const spoken=[]
  const globals=['speechSynthesis','SpeechSynthesisUtterance']
  const previous=globals.map(key=>Object.getOwnPropertyDescriptor(globalThis,key))
  t.after(()=>globals.forEach((key,i)=>{
    if(previous[i])Object.defineProperty(globalThis,key,previous[i])
    else delete globalThis[key]
  }))
  globalThis.SpeechSynthesisUtterance=class {constructor(text){this.text=text}}
  const voices=[{lang:'ko-KR',name:'유나'},{lang:'en-US',name:'Samantha'}]
  globalThis.speechSynthesis={getVoices:()=>voices,speak:u=>spoken.push(u),cancel:()=>{}}
  const sim=ride('K1','용산',-1)
  const pa=new StationPA({})
  pa.say('approach',sim,.8,1)
  assert.equal(spoken[0].lang,'ko-KR')
  spoken[0].onend()
  await new Promise(resolve=>setTimeout(resolve,230))
  assert.equal(spoken[1].lang,'en-US')
  assert.equal(spoken[1].voice,voices[1])
  assert.match(spoken[1].text,/Namyeong/)
  pa.say('approach',sim,.8,1)
  pa.stop()
  spoken[2].onend()
  await new Promise(resolve=>setTimeout(resolve,230))
  assert.equal(spoken.length,3)
})
