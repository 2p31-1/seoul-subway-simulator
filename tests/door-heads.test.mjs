import test from 'node:test'
import assert from 'node:assert/strict'
import {doorHead,doorPanes} from '../src/scene/stations/door-heads.ts'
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
test('Lines 5 and 6 have leaves without a bar and a push bar on the fixed panes',()=>{
  for(const [route,id] of [['K5','510'],['K5M','545'],['K5M','P553'],['K6','610']]){
    const panes=doorPanes(route,id),finish=doorFinish(route,id)
    assert.equal(finish.rim,panes.rim,id)
    assert.equal(finish.bar,panes.bar,id)
  }
  // Only the emergency exit beside a door has a bar in the west.
  assert.equal(doorPanes('K5','522').every,false)
  assert.equal(doorPanes('K6','647').every,true)
  assert.ok(doorPanes('K5','546').ads&&!doorPanes('K5','510').ads)
  assert.notEqual(doorPanes('K5','556').frame,undefined)
  for(const [route,id] of [['K6','648'],['K7','725'],['K8','815']])assert.equal(doorPanes(route,id),undefined)
})
