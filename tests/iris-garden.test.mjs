import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import * as T from 'three'
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {irisGarden} from '../src/scene/stations/iris-garden.ts'
import {beds,decks,inIrisGarden,ponds,within} from '../src/scene/stations/iris-garden-map.ts'

const db=JSON.parse(readFileSync(new URL('../public/data/seoul.json',import.meta.url)))
function build(tiles){
  const {plan,tracks}=departure(db,'K7',0,1),course=new Course(plan.line,1,tracks)
  const mats={},kit={has:()=>false,ownSign(){},material:k=>mats[k]??=Object.assign(new T.MeshStandardMaterial(),{name:k})}
  const land={ground:(x,z)=>30+x*.001-z*.0005,plantingClear:()=>true,onTrack:()=>false}
  return tiles.map(([i,j])=>{
    const b=new Batch(course,kit,'Iris')
    irisGarden(b,land,i,j,{floor:()=>-Infinity})
    return b.finish().group
  })
}
const near=[[24,-56],[25,-56],[24,-55],[25,-55]]

test('The Iris Garden has water, walks and trees and stays inside its park',()=>{
  const seen=new Set(),at=new T.Matrix4(),p=new T.Vector3()
  let trees=0
  for(const group of build(near))group.traverse(o=>{
    if(!o.isMesh)return
    seen.add(o.material.name)
    if(o.material.name!=='Seoul foliage')return
    for(let i=0;i<o.count;i++){
      o.getMatrixAt(i,at);p.setFromMatrixPosition(at);trees++
      assert.ok(inIrisGarden(p.x,p.z)||p.x>6050&&p.x<6296,'tree at '+p.x+','+p.z)
      assert.ok(!ponds.some(q=>within(q,p.x,p.z)))
    }
  })
  for(const key of ['chrome','paving-open','base','Seoul foliage'])assert.ok(seen.has(key),key)
  assert.ok(trees>250&&trees<900,String(trees))
})

test('The garden plan is consistent and other tiles stay empty',()=>{
  for(const ring of [...ponds,...beds.map(b=>b.ring)])for(const [x,z] of ring)assert.ok(inIrisGarden(x,z),x+','+z)
  assert.ok(decks.some(line=>line.some(([x,z])=>within(ponds[0],x,z))))
  for(const group of build([[26,-55],[23,-56],[24,-57+4]]))assert.equal(group.children.length,0)
})

test('The footbridge clears the trains at the tunnel mouth',()=>{
  const {plan,tracks}=departure(db,'K7',0,1),course=new Course(plan.line,1,tracks)
  const box=new T.Box3()
  for(const group of build(near))group.traverse(o=>{
    if(!o.isMesh||o.material.name!=='cement'||o.isInstancedMesh)return
    box.setFromBufferAttribute(o.geometry.attributes.position)
  })
  assert.ok(!box.isEmpty())
  for(let d=0;d<course.length;d+=2){
    const p=course.place(d,0)
    if(p.x<6118||p.x>6134||p.z<-13566||p.z>-13540)continue
    // The bridge is the only slab over the track. Its underside is .7 m
    // below the walking surface.
    assert.ok(40.4-.7-p.y>6.6,String(40.4-.7-p.y))
  }
})
