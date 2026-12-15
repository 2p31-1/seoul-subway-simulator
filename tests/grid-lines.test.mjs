import test from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {PowerLines} from '../src/scene/powerlines.ts'

// Inspect the actual batched geometry from a single streamed scenery cell.
function render(nodes,{supports=[],spans=[],ground=()=>0,onTrack=()=>false,floor=()=>-Infinity}={}){
  const scene=new T.Scene(),material=new T.MeshBasicMaterial()
  const grid=new PowerLines(scene,{}, {material:()=>material},{ground,onTrack,water:()=>false},{floor})
  const grids=[new Map(),new Map()]
  grids[Number(nodes[0][3]>=2)].set(0,{supports,spans})
  grid.data={nodes,grids}
  grid.update(0,0,true)
  const parts=[]
  scene.traverse(mesh=>{
    if(!mesh.isInstancedMesh)return
    for(let i=0;i<mesh.count;i++){
      const matrix=new T.Matrix4()
      mesh.getMatrixAt(i,matrix)
      const point=y=>new T.Vector3(0,y,0).applyMatrix4(matrix)
      parts.push({shape:mesh.geometry.type,a:point(-.5),b:point(.5)})
    }
  })
  grid.dispose()
  material.dispose()
  assert.equal(scene.children.length,0)
  return parts
}

const poles=[[0,0,0,0,117,0],[36,0,3142,0,117,0]]
const span={spans:[[0,1]]}

test('reversing a pole heading keeps all three wires on their insulators',()=>{
  const ends=render(poles,span).map(p=>p.b).filter(p=>p.x>35&&p.y>11)
  assert.deepEqual(ends.map(p=>Math.round(p.z*100)),[-100,25,100])
})

test('street wires stop at the running line and adjacent yard tracks',()=>{
  const crosses=x=>x>12&&x<24
  assert.equal(render(poles,{...span,onTrack:crosses}).length,0)
  assert.equal(render(poles,{...span,floor:x=>crosses(x)?6:-Infinity}).length,0)
})

test('all four tower foundations extend into sloping ground',()=>{
  const ground=(x,z)=>.54*x+.17*z
  const feet=render([[0,0,0,3,550,4]],{supports:[0],ground})
    .filter(p=>p.shape==='CylinderGeometry'&&p.a.y<10)
  assert.equal(feet.length,4)
  for(const {a,b} of feet){
    assert.ok(a.y<ground(a.x,a.z))
    assert.ok(b.y>ground(b.x,b.z))
  }
})

test('bundled conductors clear an elevated crossing and skip an impossible span',()=>{
  const towers=[[0,0,0,3,550,4],[210,0,0,3,550,4]]
  const crossing=height=>render(towers,{...span,floor:x=>Math.abs(x-105)<20?height:-Infinity})
  const middle=parts=>parts.map(p=>p.b).filter(p=>Math.abs(p.x-105)<.01)
  const wires=middle(crossing(19))
  assert.equal(wires.length,26) // twelve conductor pairs and two shield wires
  assert.ok(middle(crossing(0)).some(p=>p.y<22.5))
  assert.ok(wires.every(p=>p.y>=22.5-1e-5))
  assert.equal(crossing(28).length,0)
})
