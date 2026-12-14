import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Simulation} from '../src/simulation.ts'
import {gapAt} from '../src/scene/way.ts'
import {aspectFor,postPosition} from '../src/scene/wayside.ts'
import {controlAt,waysidePlan,sitesIn} from '../src/scene/waysidePlan.ts'

function ride(key,dir=1){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Simulation(new Course(plan.line,dir,tracks),plan,'drive')
}
const forward=ride('K1'),reverse=ride('K1',-1)
const signals=c=>waysidePlan(c).filter(s=>s.kind==='signal').map(s=>s.signal)

test('control changes are symmetric at operator and signalling boundaries',()=>{
  for(const [key,a,b,system] of [
    ['K1','124','125','metro-ats'],['K1S','133','134','ats'],['K1','100-3','100-2','ats'],
    ['K2D','234','234-1','mixed'],['K4','442','443','atc'],['K4','443','444','ats'],
    ['Kd','K251','K252','ats'],['Ki','S15','S16','atp'],['Ki','S16','S17','atp']
  ]){
    assert.equal(controlAt(key,a,b),system)
    assert.equal(controlAt(key,b,a),system)
  }
  for(const dir of [1,-1]){
    const signals=waysidePlan(ride('K4',dir).course).filter(s=>s.kind==='transition')
    assert.deepEqual(signals.map(s=>s.to),[dir===1?'ats':'atc'])
  }
})
test('Seohae through services use ATP balises on both sides of Sosa',()=>{
  for(const dir of [1,-1]){
    const c=ride('Ki',dir).course,sites=waysidePlan(c)
    const sosa=c.stations.find(s=>s.stop.name==='소사')
    assert.ok(sites.some(s=>s.kind==='balise'&&s.d<sosa.d))
    assert.ok(sites.some(s=>s.kind==='balise'&&s.d>sosa.d))
    assert.ok(!sites.some(s=>s.kind==='transition'||s.kind==='tag'))
    assert.ok(signals(c).every(s=>s.control==='atp'))
  }
})
test('metre boards, grade breaks and speed boards use the actual directional course',()=>{
  for(const {course:c} of [forward,reverse]){
    let n=0
    for(const m of waysidePlan(c)){
      if(m.kind==='metres'){
        assert.ok(Math.abs(c.chainage(m.d)-m.hundreds*100)<.005)
        if(!c.tunnel(m.d))assert.equal(m.hundreds%2,0)
      }
      if(m.kind==='grade'){
        assert.ok(Math.abs(m.gradient)<=30)
        assert.ok(Math.abs(c.grade(m.d+m.length/2)*1000-m.gradient)<.06)
        n++
      }
      if(m.kind==='speed')assert.equal(m.limit,c.limit(m.d+3))
    }
    assert.ok(n>20)
  }
})
test('bend signs recover a known radius and suppress brief alignment noise',()=>{
  const c={stations:[],length:1800,track:{zones:[],profile:[]},
    curvature:d=>d<40?.01:d>=200&&d<650?1/400:d>800&&d<=1500?-1/850:0}
  assert.deepEqual(waysidePlan(c).map(m=>[m.kind,m.radius,m.left]),[['curve',400,true],['curve',850,false]])
})
test('track batches never double-render a sign or beacon at a split',()=>{
  const c=forward.course,all=waysidePlan(c),out=[]
  for(let d=-180;d<c.length+180;d+=60)sitesIn(c,d,d+60,x=>out.push(x))
  assert.deepEqual(out,all)
})
test('both directions on a shared road put masts outside the single set of rails',()=>{
  for(const sim of [forward,reverse]){
    const c=sim.course
    const [a,b]=c.track.sections.find(s=>s.single).single
    const d=(a+b)/2
    assert.equal(gapAt(c,d),0)
    assert.ok(postPosition(c,d,false,.22)<-1.92)
    assert.ok(postPosition(c,d,true,.22)>1.92)
    const all=signals(c)
    const out=all.find(s=>!s.reverse&&s.single?.[0]===a)
    const inbound=all.find(s=>s.reverse&&s.single?.[0]===a)
    assert.ok(out.d<a&&inbound.d>b)
    assert.ok(out.end>out.d&&inbound.end<inbound.d)
    const occupied={position:d,course:c,plan:sim.plan,serviceTime:0}
    assert.equal(aspectFor(inbound,occupied),'R')
    const crossing=Object.create(sim)
    crossing.position=out.d-c.halfTrain-12
    crossing.phase='driving'
    crossing.plan={...sim.plan,service:{start:100,opposing:[[[b,0,50],[a,150,150]]]}}
    assert.equal(aspectFor(out,crossing),'R')
    crossing.elapsed=80
    assert.notEqual(aspectFor(out,crossing),'R')
  }
})
test('player departure, occupied block and next scheduled stop affect the signal lamps',()=>{
  const sim=Object.create(forward),c=sim.course
  const head=signals(c).find(s=>!s.reverse&&s.role==='departure'&&s.station===sim.current.index)
  assert.equal(aspectFor(head,sim),'R')
  sim.phase='closed'
  assert.equal(aspectFor(head,sim),'G')
  sim.position=head.d
  assert.equal(aspectFor(head,sim),'R')
  const home=signals(c).find(s=>!s.reverse&&s.role==='home'&&s.station===sim.target.index)
  assert.equal(aspectFor(home,sim),'Y')
  sim.target=sim.final
  assert.notEqual(aspectFor(home,sim),'Y')
})
