import {test} from 'node:test'
import assert from 'node:assert/strict'
import {SeoulLand} from '../src/scene/seoul-land.ts'

test('road cut matches both triangles of the terrain mesh across negative tile edges',()=>{
  const land=new SeoulLand({}, {line:{code:'K1'}}, {}, {})
  land.level=()=>15
  const sampled=[]
  assert.equal(land.ground(-16,-16),15)
  land.roadSurface={cut(x,z,y){
    assert.equal(y,15)
    assert.equal(x%32===0 && z%32===0,true)
    sampled.push([x,z])
    return x===0&&z===0?3:15
  }}
  assert.equal(land.ground(-24,-24),15)
  assert.equal(land.ground(-16,-16),15)
  assert.equal(land.ground(-8,-8),9)
  assert.equal(land.ground(0,0),3)
  assert.equal(sampled.length,4)
  for(const side of [-1,1]){
    assert.ok(Math.abs(land.ground(side*1e-7,-16)-9)<1e-6)
  }
  assert.equal(land.roadBase(-8,-8),15)
  assert.equal(new Set(sampled.map(p=>p.join())).size,sampled.length)
})
