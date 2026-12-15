import assert from 'node:assert/strict'
import {test} from 'node:test'
import {DoubleSide,MeshBasicMaterial,Raycaster,Vector3} from 'three'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh} from '../src/train/geometry.ts'
import {face,stripe} from '../src/train/photo/K4.ts'

const f=getTrainSpec('K4')
const g={half:f.width/2,cabBack:-f.length/2+1.91,eave:f.height-.251,front:-f.length/2+.48}

test('Line 4 curved windscreen leaves the forward sight lines clear of opaque panels',()=>{
  const mat=new MeshBasicMaterial({side:DoubleSide})
  for(const rear of [false,true]){
    const m=new CoachMesh(true,false,rear)
    face(m,f,g,rear)
    const model=m.build({body:mat,glass:mat,atlas:mat},'K4')
    const [body,glass,atlas]=model.children
    const eye=new Vector3(-f.width*.129,f.floor+1.39,-f.length/2+1.819)
    for(const dx of [-.31,0,.31])for(const dy of [-.17,0,.17]){
      const ray=new Raycaster(eye,new Vector3(dx,dy,-1).normalize())
      assert.ok(ray.intersectObject(glass).length>0)
      assert.equal(ray.intersectObjects([body,atlas]).length,0)
    }
    const {color,position,railFinish}=body.geometry.attributes
    let emitters=0
    for(let i=0;i<position.count;i++){
      if(railFinish.getZ(i)<200)continue
      emitters++
      assert.equal(color.getY(i)<.1,rear)
    }
    assert.ok(emitters>0)
    for(const part of model.children){
      const {geometry}=part
      assert.ok(geometry.attributes.position.array.every(Number.isFinite))
      assert.ok(geometry.boundingBox.min.x>=-g.half-.02&&geometry.boundingBox.max.x<=g.half+.02)
      geometry.dispose()
    }
  }
  mat.dispose()
})

test('Line 4 stripes stop at stainless leaves and keep the quarter window clear',()=>{
  for(const s of [-1,1]){
    const mesh=new CoachMesh()
    stripe(mesh,f,s*(g.half-.029),-7.67,-7.12)
    assert.equal(mesh.data.body.pos.length,0)
    stripe(mesh,f,s*g.half,-6.43,-3.01)
    assert.ok(mesh.data.body.pos.length>0)
    const ys=mesh.data.body.pos.filter((_,i)=>i%3===1)
    assert.ok(Math.min(...ys)>f.floor&&Math.max(...ys)<f.floor+.777)
    const cab=new CoachMesh()
    stripe(cab,f,s*g.half,g.front,-f.length/2+1.91)
    const positions=cab.data.body.pos
    for(let i=0;i<positions.length;i+=3){
      const y=positions[i+1]-f.floor,z=positions[i+2]
      if(z>g.front+.04&&z<-8.93)assert.ok(y<.85||y>1.75)
    }
  }
})
