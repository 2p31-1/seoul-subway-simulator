import {FarBridges} from '../src/scene/far-bridges.ts'
import test from 'node:test'
import assert from 'node:assert/strict'
import {gunzipSync} from 'node:zlib'
import {readFileSync} from 'node:fs'
import * as T from 'three'
import {Batch} from '../src/scene/geometry.ts'
import {estates,ichonEstate,officeCrown,onHorizon,pavement,ridgeRoof,towerType} from '../src/scene/seoul-landmarks.ts'

test('apartment contact shadows lie on the rendered 32 m triangles even across the prime tile boundary',()=>{
  const land={ground:(x,z)=>(x+32)*z/1024}
  assert.equal(pavement(land,-24,8),0)
  assert.equal(pavement(land,-16,16),0)
  assert.equal(pavement(land,-8,24),.5)
  assert.equal(pavement(land,0,24),.75)
  assert.ok(Math.abs(pavement(land,-.00001,24)-pavement(land,.00001,24))<.00001)
})

function batch(){
  const materials=new Map([['base',new T.MeshStandardMaterial()]])
  return new Batch({},{has:id=>materials.has(id),set:(id,mat)=>materials.set(id,mat),material:id=>materials.get(id)})
}

test('all Ichon labels and Yeouido crowns still have a matching footprint in the shipped OSM bank',()=>{
  const rows=JSON.parse(gunzipSync(readFileSync('public/data/seoul-buildings.bin')))
  // Seobinggo's grounds are tagged building=no (OSM 1571979552).
  assert.ok(!rows.some(([x,z,w,d])=>x===587&&z===5266&&w===177&&d===128))
  const apartments=rows.filter(([x,z])=>ichonEstate(x,z)!==undefined)
  assert.deepEqual(estates.map((_,i)=>apartments.filter(([x,z])=>ichonEstate(x,z)===i).length),[4,6,4,2])
  assert.ok(apartments.every(r=>r[6]===1&&r[8]>0))
  const towers=rows.filter(([x,z])=>towerType(x,z))
  assert.equal(towers.length,6)
  assert.equal(towers.filter(([x,z])=>towerType(x,z)==='parc').length,2)
  const b=batch()
  for(const row of towers){
    const [x,z,,,,h]=row
    assert.ok(onHorizon(x,z,h))
    officeCrown(b,row,14,'night')
  }
  assert.ok(!onHorizon(-2800,4120,39))
  assert.ok(onHorizon(-4020,4390,39))
  for(const row of apartments)if(ichonEstate(row[0],row[1])===0)ridgeRoof(b,row,76)
  b.finish()
  const bounds=new T.Box3().setFromObject(b.group)
  assert.ok(bounds.max.y>340&&bounds.max.y<350)
  assert.ok(b.group.children.length<8)
  b.dispose()
})

test('Wonhyo crosses the river and continues onto both banks in one draw',()=>{
  const scene=new T.Scene()
  const bridges=new FarBridges(scene,{line:{code:'Kc'},track:{}})
  bridges.update(-3000,4338,'night',true,0)
  const model=scene.getObjectByName('원효대교')
  assert.ok(model?.isInstancedMesh)
  const bounds=new T.Box3().setFromObject(model)
  assert.ok(bounds.min.y<4.6&&bounds.max.y>18)
  assert.ok(bounds.min.x<-3720&&bounds.max.x>-2320)
  assert.ok(bounds.min.z<3980&&bounds.max.z>4910)
  bridges.dispose()
  assert.equal(scene.children.length,0)
})
