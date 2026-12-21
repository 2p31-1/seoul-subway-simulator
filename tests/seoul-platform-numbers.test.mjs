import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import numbers from '../src/seoul/platform-numbers.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'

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
