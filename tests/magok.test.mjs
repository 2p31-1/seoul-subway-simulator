import assert from 'node:assert/strict'
import {test} from 'node:test'
import {readFileSync} from 'node:fs'
import * as T from 'three'
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {spans} from '../src/scene/bridges.ts'
import {waterLevel} from '../src/scene/riverside.ts'
import {magokBridge,banghwaDeck} from '../src/scene/magok.ts'
import {Batch} from '../src/scene/geometry.ts'

const db=JSON.parse(readFileSync(new URL('../public/data/seoul.json',import.meta.url)))
for(const dir of [1,-1])test(`AREX Magok approaches, deck and surface clearance in direction ${dir}`,()=>{
  const {plan,tracks}=departure(db,'Ke',dir===1?3:4,dir)
  const c=new Course(plan.line,dir,tracks)
  const from=c.stations.find(v=>v.stop.code==='A042').d
  const at=offset=>from-dir*offset
  const bridges=spans(c).sort((a,b)=>c.frame(b.mid).x-c.frame(a.mid).x)
  assert.equal(bridges.length,2)
  const [{a,b},sea]=bridges
  const south=c.frame(dir===1?b:a),north=c.frame(dir===1?a:b)
  assert.ok(Math.hypot(south.x+12565,south.z+1099)<10)
  assert.ok(Math.hypot(north.x+11145,north.z+3022)<10)
  assert.equal(waterLevel(c,a,b),5.7)
  assert.equal(waterLevel(c,sea.a,sea.b),0)
  assert.ok(Math.abs(sea.b-sea.a-4420)<1)
  assert.equal(c.tunnel(at(960)),true)
  assert.equal(c.tunnel(at(1060)),false)
  assert.equal(c.tunnel(at(5850)),true)
  for(let d=a;d<=b;d+=5){
    assert.equal(c.tunnel(d),false)
    assert.ok(c.frame(d).y>15)
  }
  for(let d=0;d<c.length;d+=2)assert.ok(Math.abs(c.grade(d))<=.03)
  const surface=new T.MeshBasicMaterial()
  const batch=magokBridge(new Batch(c,{material:()=>surface}),a,b)
  for(const mesh of batch.group.children){
    assert.ok(Number.isFinite(mesh.geometry.boundingSphere?.radius??mesh.boundingSphere.radius))
    if(mesh.isInstancedMesh)assert.ok(mesh.instanceMatrix.array.every(Number.isFinite))
  }
  batch.dispose()
  surface.dispose()
})

test('Banghwa arch follows the motorway rather than unrelated riverbank streets',()=>{
  const lane=[-13398,-2436,-13365,-2469,10,1,3,0,1]
  assert.deepEqual(banghwaDeck(lane),{y:22,end:22,truss:true})
  assert.equal(banghwaDeck([...lane.slice(0,8),0]),undefined)
  assert.equal(banghwaDeck([-13510,-2510,...lane.slice(2)]),undefined)
})
