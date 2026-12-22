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

test('a plate keeps its distance from the board on a tight curve',()=>{
  // Radius 90 m to the left, both layout sides and both directions of the face.
  for(const sign of [1,-1]){
    const course={frame:d=>{const yaw=d/90;return {x:90*Math.cos(yaw),y:0,z:-90*Math.sin(yaw),dx:-Math.sin(yaw),dz:-Math.cos(yaw),yaw,roll:0}},layoutSign:()=>sign}
    const made=[],batch=new Batch(course,{material:()=>({})})
    batch.add=(shape,key,matrix)=>made.push(matrix.clone())
    for(const x of [-8,3,8])for(const yaw of [0,Math.PI]){
      made.length=0
      batch.box('rubber',40,x,3,2.54,.578,.14)
      batch.plate('sign',40,x,3,2.443,.494,yaw,.076)
      const board=made[0].clone().invert(),ends=[-.5,.5].map(u=>new Vector3(u,0,0).applyMatrix4(made[1]).applyMatrix4(board))
      for(const p of ends)assert.ok(Math.abs(Math.abs(p.z*.14)-.076)<1e-9)
      const n=new Vector3(0,0,1).transformDirection(made[1]),f=course.frame(40)
      assert.equal(Math.sign(n.x*f.dx+n.z*f.dz),yaw?1:-1)
    }
  }
})
