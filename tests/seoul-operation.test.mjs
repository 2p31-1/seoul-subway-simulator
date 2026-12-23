import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import db from '../public/data/seoul.json' with {type:'json'}
import {seoulNetwork,departure} from '../src/seoul/network.ts'
import {branchOptions} from '../src/seoul/branches.ts'
import {Course} from '../src/course.ts'
import {Simulation} from '../src/simulation.ts'
import {acousticFrame} from '../src/audio.ts'
import {announcement} from '../src/seoul/announcement.ts'
import {RailMixer} from '../public/audio/rail.js'

const network=seoulNetwork(db)
function ride(key,origin,dir=1,number='312025'){
  const i=network[key].stops.findIndex(s=>s.name===origin)
  const {plan,tracks}=departure(db,key,i,dir,undefined,number)
  return new Simulation(new Course(plan.line,dir,tracks),plan,'drive')
}
test('junction options are symmetric, stop after divergence and include the return to either loop direction',()=>{
  const options=(...args)=>branchOptions(network,...args).map(o=>o.key)
  assert.deepEqual(options('K1','용산',1),['K1S','K1D'])
  assert.deepEqual(options('K1','구로',1),['K1S','K1D','K1G'])
  assert.deepEqual(options('K1','구일',1),[])
  assert.deepEqual(options('K1S','병점',1),['K1D'])
  assert.deepEqual(options('K1D','병점',1),['K1S'])
  assert.deepEqual(options('K5','강동',1),['K5M'])
  assert.deepEqual(options('K5M','강동',1),['K5'])
  assert.deepEqual(options('K5M','강동',-1),[])
  assert.deepEqual(options('Kc','가좌',1),['KcS'])
  assert.deepEqual(options('Kf','상봉',-1),['KfG'])
  assert.deepEqual(options('K9','김포공항',1),[])
  for(const [key,station] of [['K2S','성수'],['K2D','신도림']]){
    const routes=branchOptions(network,key,station,-1)
    assert.deepEqual(routes.map(r=>r.dir),[1,-1])
    assert.notEqual(routes[0].destination,routes[1].destination)
    for(const r of routes)assert.equal(ride(r.key,station,r.dir).current.stop.name,station)
  }
})
test('free 1호선 car number, spoken station name and side follow the selected service',()=>{
  for(const n of ['312025','311047','5111','312014']){
    const s=ride('K1S','용산',1,n)
    assert.equal(s.plan.line.train.number,n)
    assert.match(announcement('depart',s),/신창(행| 가는) /)
    const text=announcement('approach',s)
    assert.match(text,/노량진역/)
    assert.ok(text.includes(s.course.doorSide(s.target)<0?'왼쪽':'오른쪽'))
    assert.equal(acousticFrame(s,'cab',false,1,1).tunnel,0)
  }
  assert.doesNotMatch(announcement('approach',ride('K1','남영',-1)),/역역/)
})
test('intermediate mountain bores, surface and underground platforms are distinct in both directions',()=>{
  for(const dir of [1,-1]){
    for(const [key,a,b] of [['K1','청산','소요산'],['K4','수리산','대야미'],['Kh','곤지암','신둔도예촌'],['Ki','신현','시흥시청']]){
      const c=ride(key,dir>0?a:b,dir).course
      const x=c.stations.find(s=>s.stop.name===a).d,y=c.stations.find(s=>s.stop.name===b).d
      assert.equal(c.tunnel(x),key==='Ki')
      assert.equal(c.tunnel(y),key==='Ki')
      assert.notEqual(c.tunnel(.6*x+.4*y),key==='Ki',key+' '+dir)
    }
    const c=ride('K2','성수',dir).course
    assert.equal(c.tunnel(c.stations.find(s=>s.stop.name==='신도림').d),true)
    assert.equal(c.tunnel(c.stations.find(s=>s.stop.name==='성수').d),false)
  }
})
test('Seoul door audio uses generated door regions, preserves other banks and obeys mute outdoors',()=>{
  const index=JSON.parse(readFileSync('public/audio/regions.json'))
  const file=readFileSync('public/audio/field.wav')
  const pcm=file.buffer.slice(file.byteOffset,file.byteOffset+file.length)
  const s=ride('K1','용산')
  for(const code of ['K1','K2']){
    const engine=new RailMixer(48000,{code,index,pcm,length:20})
    engine.receive(acousticFrame(s,'cab',false,0,1))
    for(const [name,id] of [['close','krClose'],['unlock','krOpen']]){
      engine.event({name,at:0,side:1})
      assert.ok(engine.voices.some(v=>v.start===engine.regions[id][0]&&v.frames>0))
      const [start]=engine.regions[id]
      assert.ok(engine.samples.slice(2*start+3.5*index.rate,2*start+3.5*index.rate+800).some(x=>Math.abs(x)>300))
      assert.equal(index.regions[id],undefined)
    }
    const l=new Float32Array(128),r=new Float32Array(128)
    engine.render(l,r,0,l.length)
    assert.ok(l.every(x=>x===0)&&r.every(x=>x===0))
    let peak=0
    for(let i=0;i<1500;i++){
      if(i%15===0)engine.receive({...acousticFrame(s,'cab',false,.8,1),station:0,at:i*128/48000})
      engine.render(l,r)
      for(const channel of [l,r])for(const x of channel)peak=Math.max(peak,Math.abs(x))
    }
    assert.ok(peak>.01&&peak<=1)
  }
})
test('Gyeonggang line keeps Choweol covered and stops between the outer sidings',()=>{
  for(const dir of [1,-1]){
    const c=ride('Kh','경기광주',dir).course
    const at=name=>c.stations.find(s=>s.stop.name===name)
    const d=at('초월').d
    assert.ok(c.tunnel(d)&&c.tunnel(d-dir*250)&&c.tunnel(d+dir*45))
    assert.ok(!c.tunnel(d+dir*90)&&c.tunnel(d+dir*2700))
    // Six-car platforms below ground, wholly inside Chowol's bore.
    for(const name of ['판교','성남','이매','초월'])assert.equal(at(name).half,72)
    for(let u=-72;u<=72;u+=2)assert.ok(c.tunnel(d+u))
    for(const name of ['곤지암','부발']){
      assert.equal(at(name).siding,'inner')
      assert.equal(at(name).side,-1)
    }
    assert.equal(at('여주').layout,'island')
    for(let d=0;d<c.length;d+=2)assert.ok(Math.abs(c.grade(d))<=.03)
  }
})
