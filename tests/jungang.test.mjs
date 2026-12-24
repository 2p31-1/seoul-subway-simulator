import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {spans} from '../src/scene/bridges.ts'
import {railDecks} from '../src/scene/rail-ground.ts'
import {jungangBridge,jungangViaduct} from '../src/scene/jungang.ts'

function route(dir){
  const {plan,tracks}=departure(db,'Kc',dir===1?43:44,dir)
  return new Course(plan.line,dir,tracks)
}
const routes=[route(1),route(-1)]
function at(c,code,d){
  return c.stations.find(s=>s.stop.code===code).d+c.dir*d
}
function structures(c){
  const b=new Batch(c,{}),deck=[],cycle=[],braces=[]
  b.box=(key,d,x,y,w,h,len)=>deck.push({key,d,x,y,w,h,len})
  b.block=(key,x,y,z,w,h,len)=>cycle.push({key,x,y,z,w,h,len})
  b.rod=(key,a,z)=>braces.push([a,z])
  return {b,deck,cycle,braces}
}

test('the three surviving Yangsu trusses stay south of both running directions',()=>{
  const paths=[]
  for(const c of routes){
    const {b,deck,cycle,braces}=structures(c)
    const {a,b:z}=spans(c).find(q=>(q.mid-at(c,'K129',0))*c.dir>0)
    assert.ok(jungangBridge(b,a,z))
    assert.ok(deck.every(o=>o.y+o.h/2<-.44&&o.h>0&&o.w>0&&o.len>0))
    const chords=cycle.filter(o=>o.key==='paint'&&o.len>50&&o.y>45)
    assert.equal(chords.length,6)
    assert.ok(braces.length>=72)
    const west=at(c,'K129',310)
    const rail=c.frame(west)
    for(const {x,z} of cycle){
      const offset=(z-rail.z)*rail.dx-(x-rail.x)*rail.dz
      assert.ok(offset*c.dir>38)
    }
    paths.push(cycle)
  }
  assert.deepEqual(paths[0],paths[1])
})

test('the valley west of Ungilsan is a bank with one road under it',()=>{
  // OSM maps an embankment 390-851 m before the station and no bridge.
  for(const c of routes){
    const station=at(c,'K129',0)
    assert.ok(spans(c).every(q=>(q.mid-station)*c.dir>0||Math.abs(q.mid-station)>1600))
    const decks=railDecks(c).map(q=>[q.a,q.z].map(d=>(d-station)*c.dir).sort((a,b)=>a-b))
    const valley=decks.filter(([a,z])=>z>-1100&&a<-340)
    assert.equal(valley.length,1)
    assert.ok(valley[0][1]-valley[0][0]<30&&valley[0][0]<-576&&valley[0][1]>-576,valley[0].join(' '))
  }
})

test('mapped elevated sections clear the rails on each side of Yangpyeong and Guri',()=>{
  for(const c of routes){
    for(const [code,offset] of [['K118',750],['K119',-534],['K123',-502],['K123',510],['K125',-1115],
      ['K127',592],['K128',-1900],['K131',-825],['K133',701],['K134',702],['K135',1410],
      ['K136',1690],['K137',-803],['K137',1180],['K138',-680]]){
      const d=at(c,code,offset)
      const {b,deck}=structures(c)
      b.sweep=()=>{}
      assert.ok(jungangViaduct(b,d-20,d+20),code+' '+offset)
      assert.ok(deck.some(o=>o.key==='column'))
      assert.ok(deck.every(o=>o.y+o.h/2<-.25))
    }
    const d=at(c,'K129',-1280)
    assert.ok(c.tunnel(d))
    assert.equal(jungangViaduct(structures(c).b,d-20,d+20),false)
  }
})

test('short mapped bridges on high banks are open underneath',()=>{
  for(const c of routes)for(const [code,offset] of [['K334',-3707],['K334',1611],['K330',1992],
    ['K123',910],['K126',352],['K126',690],['K134',1722],['K135',5292],['K137',3211]]){
    const d=at(c,code,offset)
    assert.ok(railDecks(c).some(q=>q.a<d&&d<q.z),code+' '+offset)
  }
})
