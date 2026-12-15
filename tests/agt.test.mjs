import {test} from 'node:test'
import assert from 'node:assert/strict'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh} from '../src/train/geometry.ts'
import {rubberEquipment} from '../src/train/agt.ts'
import {tyreGuide} from '../src/scene/guideway.ts'

test('driverless consists retain door pockets inside the body envelope',()=>{
  for(const [key,total,width,count,doors] of [['Kj',26.14,2.076,2,3],['KjD',26.14,2.076,2,3],
    ['Kn',28.92,2.4,3,2],['Kk',16.13,3.2,1,2]]){
    const spec=getTrainSpec(key)
    assert.ok(Math.abs(spec.length*spec.count-total)<1e-6)
    assert.equal(spec.count,count)
    assert.equal(spec.width,width)
    assert.equal(spec.wire,0)
    assert.equal(spec.doors.length,doors)
    for(const z of spec.doors)assert.ok(Math.abs(z)+spec.doorWidth<spec.length/2-.48)
  }
})

for(const code of ['Kj','Kn'])test(code+' tyre and guide roller meshes meet both running paths and vertical faces',()=>{
  const train=getTrainSpec(code)
  const profiles=[]
  tyreGuide({course:{line:{train},layoutSign:()=>1},frame:()=>({roll:0}),box(){},
    sweep(mat,a,b,p){profiles.push([mat,p])}},0,5,()=>0)
  for(const [detail,distant] of [[true,false],[false,false],[false,true]]){
    const mesh=new CoachMesh(detail,distant)
    rubberEquipment(mesh,train)
    const group=mesh.build({},code)
    const positions=group.children[0].geometry.attributes.position
    const vertices=Array.from({length:positions.count},(_,i)=>
      [positions.getX(i),positions.getY(i),positions.getZ(i)])
    assert.ok(vertices.every(p=>p.every(Number.isFinite)))
    assert.ok(vertices.every(([x,y])=>Math.abs(x)<1.221&&y>-.001))
    for(const side of [-1,1]){
      const path=profiles.flatMap(([,p])=>p).filter(([x,y])=>side*x>0&&y===0)
      assert.equal(path.length,2)
      const limits=path.map(([x])=>x).sort((a,b)=>a-b)
      const contact=vertices.filter(([x,y])=>side*x>0&&Math.abs(y)<.001)
      assert.ok(contact.every(([x])=>x>=limits[0]&&x<=limits[1]))
      assert.equal(new Set(contact.map(p=>p[2])).size,2,'one axle per bogie')
      const face=profiles.find(([mat,p])=>mat==='steel'&&p[0][0]*side>0&&p[0][1]>0)[1]
      const rollers=vertices.filter(([x])=>Math.abs(x-face[0][0])<.0001)
      assert.equal(new Set(rollers.map(p=>p[2])).size,4,'two rollers per bogie and side')
      assert.ok(rollers.every(([,y])=>y>face[0][1]&&y<face[1][1]))
    }
    group.children[0].geometry.dispose()
  }
})
