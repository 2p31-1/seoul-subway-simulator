import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {Batch,random} from '../src/scene/geometry.ts'
import {streetTrees} from '../src/scene/street-trees.ts'
import {indexStreets} from '../src/scene/street-finish.ts'

const terrain={ground:()=>12,water:()=>false,onTrack:()=>false}
const open={floor:()=>-Infinity}
function draw(patch={},land=terrain,clearance=open,roads=[]){
  const kit={has:()=>true,material:name=>new T.MeshStandardMaterial({name})}
  const b=new Batch({},kit)
  indexStreets(kit,roads)
  const opts={at:(d,q,y)=>new T.Vector3(d,12+y,q),edge:6,sign:1,side:2.56,
    from:0,to:48,width:12,yaw:Math.PI/2,lampAt:Infinity,crossingAt:Infinity,
    blocked:()=>false,seed:random(43),...patch}
  streetTrees(b,land,clearance,opts)
  b.finish()
  const parts=name=>b.group.children.filter(m=>m.material.name===name)
  const pit=parts('Street grate')[0]
  const matrices=[]
  if(pit)for(let i=0;i<pit.count;i++){
    const m=new T.Matrix4()
    pit.getMatrixAt(i,m)
    matrices.push(m)
  }
  return {matrices,b,parts}
}

test('tree pits follow both sidewalk grades between the kerb and tactile strip',()=>{
  for(const sign of [-1,1]){
    const at=(d,q,y)=>new T.Vector3(d,12+y+d*.017,q)
    const {matrices,b}=draw({sign,edge:sign*6,at},terrain,open,[[0,0,48,0,12]])
    assert.equal(matrices.length,5)
    for(const m of matrices)for(const side of [-.5,.5])for(const end of [-.5,.5]){
      const p=new T.Vector3(side,0,end).applyMatrix4(m)
      assert.ok(Math.abs(p.y-12-p.x*.017-.146)<.00001)
      assert.ok(p.z*sign-6>.19&&p.z*sign-6<1.475)
    }
    b.dispose()
  }
})

test('street planting leaves rail, traffic, crossings, shelters and lamp posts clear',()=>{
  const {matrices}=draw({crossingAt:5,lampAt:14,blocked:(d,r)=>Math.abs(d-24)<r},terrain,open,[[34,0,34,20,5]])
  assert.equal(matrices.length,1)
  assert.ok(matrices[0].elements[12]>40)
  for(const patch of [{water:()=>true},{onTrack:()=>true},{ground:()=>12.5},{ground:()=>8}]){
    assert.equal(draw({},{...terrain,...patch}).b.group.children.length,0)
  }
  assert.equal(draw({},terrain,{floor:()=>20}).matrices.length,0)
  assert.equal(draw({side:1.64,width:8,edge:4}).matrices.length,0)
})

test('campus rows use taller crowns, shared meshes and deterministic spacing',()=>{
  const at=(d,q,y)=>new T.Vector3(8156+d,12+y,2880+q)
  const a=draw({at}),other=draw({at}),city=draw()
  assert.equal(a.matrices.length,6)
  assert.deepEqual(a.matrices,other.matrices)
  assert.equal(a.b.group.children.length,3)
  assert.equal(a.parts('Seoul foliage')[0].count,6)
  assert.equal(a.parts('Seoul bark')[0].count,24)
  assert.equal(a.parts('Street grate')[0].geometry,city.parts('Street grate')[0].geometry)
  for(const {b} of [a,other,city])b.dispose()
})
