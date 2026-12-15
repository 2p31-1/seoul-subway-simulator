import test from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {DistantCity,towerVisible} from '../src/scene/distant-city.ts'
import {Clearance} from '../src/scene/clearance.ts'
import {SeoulLand} from '../src/scene/seoul-land.ts'

test('the clear-weather skyline retains towers on low quality and yields to close geometry',()=>{
  const scene=new T.Scene()
  const city=new DistantCity(scene,()=>16)
  city.add([5200,90,40,36,0,135])
  city.add([4800,0,60,21,100,38])
  city.add([4800,0,60,21,100,19])
  city.add([245,0,60,21,100,120],true)
  city.add([12001,0,60,21,100,121])
  assert.ok(towerVisible(9500,110,true))
  city.update(0,0,'day',true,true,(_,__,___,background)=>background)
  const mesh=scene.getObjectByName('Seoul distant buildings')
  assert.equal(mesh.count,1)
  const transform=new T.Matrix4()
  mesh.getMatrixAt(0,transform)
  const roof=new T.Vector3(0,.5,0).applyMatrix4(transform)
  assert.deepEqual(roof.toArray(),[5200,151,90])
  city.update(0,0,'night',true,false,(_,__,___,background)=>background)
  assert.equal(mesh.count,2)
  assert.equal(scene.children.length,1)
  city.update(0,0,'night',false,false,()=>false)
  assert.equal(mesh.visible,false)
  city.dispose()
  assert.equal(scene.children.length,0)
})

test('footprint scans reject unbounded grid coordinates',()=>{
  for(const x of [Infinity,-Infinity,NaN]){
    assert.throws(()=>Clearance.prototype.floor.call({},x,0,1,1,0),RangeError)
  }
})

test('DEM edge nodes use the previous tile when no adjacent tile exists',()=>{
  const values=Array.from({length:65*65},(_,i)=>i)
  const raw=(i,j)=>SeoulLand.prototype.raw.call({raster:{'-1,-1':values}},i,j)
  assert.equal(raw(0,0),4224)
  assert.equal(raw(0,-64),64)
  assert.equal(raw(-64,0),4160)
  assert.equal(raw(1,0),0)
})
