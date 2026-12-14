import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {trackBed} from '../src/scene/ballast.ts'
import {Batch} from '../src/scene/geometry.ts'

test('scattered ballast follows the bank, hides at distance and frees its instance buffer',()=>{
  const stone=new T.MeshStandardMaterial()
  const kit={material:()=>stone,has:()=>true}
  const course={layoutSign:()=>1,frame:d=>({x:14,z:-d,y:20,dx:0,dz:-1,yaw:0,roll:.06})}
  const batch=new Batch(course,kit)
  trackBed(batch,200,260,()=>0,true,1)
  batch.finish()
  const lod=batch.group.children.find(o=>o.isLOD)
  const chips=lod.levels[0].object
  assert.ok(chips.count>100&&chips.count<=1000)
  const camera=new T.PerspectiveCamera()
  batch.group.updateMatrixWorld()
  let disposed=false
  chips.addEventListener('dispose',()=>{disposed=true})
  const matrix=new T.Matrix4()
  for(let i=0;i<chips.count;i++){
    chips.getMatrixAt(i,matrix)
    const p=new T.Vector3().setFromMatrixPosition(matrix).add(lod.position)
    const x=p.x-14
    assert.ok(Math.abs(x)<1.7)
    assert.ok(Math.abs(p.y-20-x*Math.sin(.06)+.21)<.13)
  }
  for(const [distance,visible] of [[0,true],[200,false]]){
    camera.position.copy(lod.position)
    camera.position.z+=distance
    camera.updateMatrixWorld()
    lod.update(camera)
    assert.equal(chips.visible,visible)
  }
  batch.dispose()
  assert.ok(disposed)
  stone.dispose()
})
