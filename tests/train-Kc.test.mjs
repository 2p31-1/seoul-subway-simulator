import {test} from 'node:test'
import assert from 'node:assert/strict'
import {DoubleSide,MeshBasicMaterial,Raycaster,Vector3} from 'three'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh} from '../src/train/geometry.ts'
import {face,stripe} from '../src/train/photo/Kc.ts'

const f=getTrainSpec('Kc'),g={front:-f.length/2+.48,eave:f.height-.251,half:f.width/2}
const mat=new MeshBasicMaterial({side:DoubleSide})
const parts=m=>m.build({body:mat,glass:mat,atlas:mat},'321')
const ray=(x,y)=>new Raycaster(new Vector3(x,y,-8.55),new Vector3(0,0,-1))

for(const rear of [false,true])test((rear?'321917':'321017')+' curved shield, emergency-door mullion and lamp pair',()=>{
  const m=new CoachMesh(true,false,rear)
  face(m,f,g,rear)
  const car=parts(m)
  const body=car.getObjectByName('321 / body'),glass=car.getObjectByName('321 / glass')
  for(const part of car.children){
    const p=part.geometry.attributes.position.array
    assert.ok(p.every(Number.isFinite))
    const {min,max}=part.geometry.boundingBox
    assert.ok(min.y>.17&&max.y<=f.height+.07)
    // Only the paired aerials stand proud of the car roof.
    for(let i=0;i<p.length;i+=3)if(p[i+1]>f.height+.001){
      assert.ok(Math.abs(Math.abs(p[i])-1.26)<.06)
      assert.ok(Math.abs(p[i+2]-g.front-.152)<.06)
    }
    assert.ok(min.z>-f.length/2-.21)
    if(part!==car.getObjectByName('321 / atlas'))assert.ok(max.z<g.front+.4)
  }
  const depths=[]
  for(const x of [-.85,-.55,-.28,.85]){
    const beam=ray(x,2.51)
    assert.equal(beam.intersectObject(body).length,0)
    const hit=beam.intersectObject(glass)[0]
    assert.ok(hit)
    depths.push(hit.point.z)
  }
  assert.ok(depths[0]>depths[1]&&depths[1]>depths[2])
  assert.ok(ray(.59,2.51).intersectObject(body).length>0)
  const {position,railFinish,color}=body.geometry.attributes
  const lit=new Set()
  for(let i=0;i<position.count;i++){
    if(railFinish.getZ(i)<220)continue
    const x=position.getX(i),y=position.getY(i)
    assert.ok(Math.abs(y-(rear?1.873:1.676))<.1)
    assert.ok(Math.abs(Math.abs(x)-(rear?1.04:.922))<.1)
    assert.equal(color.getY(i)<.2,rear)
    lit.add(Math.sign(x))
  }
  assert.equal(lit.size,2)
})

test('321000 door panels move with the leaves, clear the glass and end at each doorway',()=>{
  for(const s of [-1,1]){
    const m=new CoachMesh(),z=f.doors[1],q=f.doorWidth/2
    stripe(m,f,s*g.half,f.doors[0]+q,z-q)
    for(const d of [-1,1]){
      const a=z+d*.008,b=z+d*(q-.006)
      m.slide=s===1?[0,d*.642]:[d*.642,0]
      stripe(m,f,s*(g.half-.029),Math.min(a,b),Math.max(a,b))
    }
    const body=parts(m).getObjectByName('321 / body')
    const {railSlide}=body.geometry.attributes
    const hits=(z,y)=>new Raycaster(new Vector3(s*2,f.floor+y,z),new Vector3(-s,0,0)).intersectObject(body)
    for(const d of [-1,1]){
      const mid=z+d*q/2
      for(const y of [.8,1.3,1.7])assert.equal(hits(mid,y).length,0)
      for(const y of [.36,.74,1.8,2.04]){
        const hit=hits(mid,y)[0]
        assert.ok(hit)
        const i=hit.face.a
        assert.ok(Math.abs(railSlide.getX(i)+railSlide.getY(i)-(y>1.87?0:d*.642))<.001)
      }
    }
    for(const y of [.4,.61,.93,1.6])assert.equal(hits(z-2.36,y).length,0)
  }
})
