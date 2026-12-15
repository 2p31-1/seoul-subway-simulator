import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import * as T from 'three'
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {support} from '../src/scene/catenary.ts'
import {gapAt,proportions} from '../src/scene/way.ts'
import {rigidOcs,rigidSection} from '../src/scene/rigid-ocs.ts'

const db=JSON.parse(readFileSync(new URL('../public/data/seoul.json',import.meta.url)))
function course(key,dir){
  const {plan,tracks}=departure(db,key,0,dir)
  return new Course(plan.line,dir,tracks)
}
function render(c,a,z){
  const material=new T.MeshBasicMaterial()
  const b=new Batch(c,{material:()=>material})
  for(const axis of [()=>0,d=>gapAt(c,d)])assert.ok(rigidOcs(b,a,z,axis,proportions(c).roof))
  const matrices=[]
  for(const mesh of b.finish().group.children){
    if(!mesh.isInstancedMesh){
      assert.ok(mesh.geometry.attributes.position.array.every(Number.isFinite))
      continue
    }
    for(let i=0;i<mesh.count;i++){
      const m=new T.Matrix4()
      mesh.getMatrixAt(i,m)
      matrices.push({center:new T.Vector3().setFromMatrixPosition(m),scale:new T.Vector3().setFromMatrixScale(m)})
    }
  }
  b.dispose()
  material.dispose()
  return matrices
}

for(const dir of [1,-1]){
  test('Sari uses side posts between portals and shared tees on the platform, direction '+dir,()=>{
    const c=course('Kd',dir)
    const at=code=>c.stations.find(st=>st.stop.code===code).d
    const d=at('K250')
    for(const offset of [-300,-120,0,120,300])assert.equal(rigidSection(c,d+offset),true)
    for(const code of ['K249','K251','K266','K267'])assert.equal(rigidSection(c,at(code)),false)
    for(const code of ['K269','K272'])assert.equal(rigidSection(c,at(code)),true)
    assert.equal(rigidSection(c,at('K267')-dir*800),true)
    const posts=(a,z)=>render(c,d+a,d+z).filter(m=>m.scale.y>4)
    assert.equal(posts(-125,-75).length,10)
    assert.equal(posts(-65,0).length+posts(0,65).length,13)
    const [center]=posts(-1,1)
    const middle=new Batch(c,{}).coord(d,gapAt(c,d)/2,0)
    assert.ok(Math.hypot(center.center.x-middle.x,center.center.z-middle.z)<.01)
    // The conventional mast builder must not add a second set.
    support({course:c},d,[0,4.3],-3,7)
  })

  test('AREX roof hangers match both terminal beams, direction '+dir,()=>{
    const c=course('Ke',dir)
    for(const st of c.stations){
      if(!['A10','A11'].includes(st.stop.code)){
        assert.equal(rigidSection(c,st.d),false)
        continue
      }
      const parts=render(c,st.d-st.half,st.d+st.half)
      assert.equal(parts.filter(p=>Math.abs(p.scale.x-.64)<.001).length,26)
      assert.ok(!parts.some(p=>p.scale.y>2))
      assert.equal(rigidSection(c,st.d-st.half-1),false)
      assert.equal(rigidSection(c,st.d+st.half+1),false)
    }
  })
}
