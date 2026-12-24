import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import numbers from '../native/metal/src/port/data/platform-numbers.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'

const pairs=new Map()
function platforms(route,code){
  if(!pairs.has(route))pairs.set(route,departure(db,route,0,1))
  const {plan,tracks}=pairs.get(route)
  return tracks[route].map(t=>t.stops.find(s=>plan.line.stops[s.i].code===code)?.platform)
}

test('every numbered platform resolves to its stop in each direction',()=>{
  for(const [key,n] of Object.entries(numbers)){
    const [route,code]=key.split(' ')
    const pair=platforms(route,code)
    assert.equal(n.length,2,key)
    for(const [i,value] of n.entries()){
      if(value===null)continue
      assert.ok(Number.isInteger(value)&&value>0,key)
      assert.equal(pair[i],String(value),key)
    }
  }
})

test('Ansan line platforms distinguish shared stations and maintain the Geumjeong interchange',()=>{
  assert.deepEqual(platforms('K4','443'),['4','1'])
  assert.deepEqual(platforms('K4','444'),['2','3'])
  assert.deepEqual(platforms('K4','448'),['2','3'])
  assert.deepEqual(platforms('K4','449'),['3','2'])
  assert.deepEqual(platforms('Kd','K251'),['4','1'])
  assert.deepEqual(platforms('K4','450'),['2','1'])
  assert.deepEqual(platforms('K4','456'),['1','3'])
  assert.deepEqual(platforms('Kd','K258'),['2','4'])
})

test('branches have their own platform numbers',()=>{
  assert.deepEqual(platforms('K1D','P157'),['1','4'])
  assert.deepEqual(platforms('K1S','P157'),['2','3'])
  assert.deepEqual(platforms('K1S','P165'),['2','7'])
  assert.deepEqual(platforms('K1','103'),['3','2'])
  assert.deepEqual(platforms('K1','104'),['3','2'])
  assert.deepEqual(platforms('Kc','K322'),['1','4'])
  assert.deepEqual(platforms('Ki','S11'),['2','3'])
})

test('Bundang and Shinbundang trains keep to the middle pair between two islands',()=>{
  for(const [code,ids] of [['Kd',['K232','K233','K237','K241','K246','K249','K255','K256','K258','K260','K262','K264','K267']],['Kg',['D18']]]){
    const last=db[code].stops.length-1
    for(const dir of [1,-1]){
      const {plan,tracks}=departure(db,code,dir>0?0:last,dir),c=new Course(plan.line,dir,tracks)
      const pairs=c.stations.filter(s=>s.siding)
      assert.deepEqual(pairs.filter(s=>s.siding==='inner').map(s=>s.stop.code).sort(),ids)
      for(const s of pairs)if(ids.includes(s.stop.code)){
        assert.ok(gapAt(c,s.d)<4.6,s.stop.name)
        assert.ok(sidingAt(c,s.d)<-12,s.stop.name)
        assert.equal(s.side,-1)
      }
    }
  }
  // Both directions share the Bundang island at Wangsimni.
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'Kd',dir>0?0:db.Kd.stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    const st=c.stations.find(s=>s.stop.code==='K210')
    assert.deepEqual([st.layout,st.siding,st.side],['island',undefined,1])
    assert.ok(Math.abs(gapAt(c,st.d)-12.4)<.6)
  }
  for(const id of ['K232','K233','K237','K241','K246','K249','K260','K262','K264','K267'])assert.deepEqual(platforms('Kd',id),['2','3'])
})
