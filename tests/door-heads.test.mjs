import test from 'node:test'
import assert from 'node:assert/strict'
import {doorHead} from '../src/scene/stations/door-heads.ts'
import {doorFinish} from '../src/scene/platform-finish.ts'

test('Line 6 and the later doors of Line 5 carry a slate name strip',()=>{
  for(let n=610;n<=647;n++)assert.notEqual(doorHead('K6',String(n))?.band,undefined,String(n))
  assert.equal(doorHead('K6','648'),undefined)
  for(const id of ['516','536','540','545','553','P549','P555'])assert.notEqual(doorHead('K5M',id)?.band,undefined,id)
  for(const id of ['510','522','534','537','539','544'])assert.deepEqual(doorHead('K5',id),{stripe:true},id)
  for(const id of ['554','555','556','557','558'])assert.deepEqual(doorHead('K5',id),{stripe:false},id)
  assert.equal(doorHead('K7','725'),undefined)
})
test('a slate strip sits in a metal head, other lines keep theirs',()=>{
  assert.notEqual(doorFinish('K6','615').head,doorFinish('K5','510').head)
  assert.equal(doorFinish('K6','615').head,doorFinish('K5','545').head)
  assert.equal(doorFinish('K7','725').head,doorFinish('K5','510').head)
  assert.notEqual(doorFinish('K8','815').head,doorFinish('K6','615').head)
})
