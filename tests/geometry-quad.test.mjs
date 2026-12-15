import {test} from 'node:test'
import assert from 'node:assert/strict'
import {MeshStandardMaterial,Vector3} from 'three'
import {Batch} from '../src/scene/geometry.ts'

test('world quads share a swept mesh, with independent indices, winding and metre UVs',()=>{
  const course={frame:d=>({x:0,y:0,z:d,dx:0,dz:1,roll:0}),layoutSign:()=>1}
  const material=new MeshStandardMaterial({vertexColors:true})
  const batch=new Batch(course,{material:()=>material})
  batch.sweep('stone',0,1,[[0,0],[1,0]])
  batch.quad('stone',new Vector3(1,2,3),new Vector3(5,2,3),
    new Vector3(5,2,1),new Vector3(1,2,1),0xff0000,2)
  const meshes=batch.finish().group.children
  assert.equal(meshes.length,1)
  const {index,attributes:{position,uv,normal,color}}=meshes[0].geometry
  assert.equal(position.count,8)
  assert.deepEqual([...index.array.slice(6)],[4,5,6,4,6,7])
  assert.deepEqual([...uv.array.slice(8)],[0,0,2,0,2,1,0,1])
  for(let i=4;i<8;i++){
    assert.equal(normal.getY(i),1)
    assert.deepEqual([color.getX(i),color.getY(i),color.getZ(i)],[1,0,0])
  }
  batch.dispose()
  material.dispose()
})
