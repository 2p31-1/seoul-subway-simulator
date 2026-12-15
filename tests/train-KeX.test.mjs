import assert from 'node:assert/strict'
import {test} from 'node:test'
import {DoubleSide,MeshBasicMaterial,Raycaster,Vector3} from 'three'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh} from '../src/train/geometry.ts'
import {placard} from '../src/train/printing.ts'
import {face,stripe} from '../src/train/photo/KeX.ts'

const f=getTrainSpec('KeX')
const g={half:f.width/2,front:-f.length/2+.48,eave:f.height-.251}
const finish=new MeshBasicMaterial({side:DoubleSide})
const coatings={body:finish,glass:finish,atlas:finish}

for(const far of [false,true])for(const rear of [false,true]){
  test('AREX 1000 unobstructed cab glass, open skirt and end lighting, far='+far+' rear='+rear,()=>{
    const m=new CoachMesh(!far,far,rear)
    face(m,f,g,rear)
    const group=m.build(coatings,'KeX')
    const [body,glass,atlas]=group.children
    for(const {geometry} of group.children){
      const {position:p,normal:n}=geometry.attributes
      assert.ok(p.array.every(Number.isFinite))
      for(let i=0;i<p.count;i++)assert.ok(Math.abs(Math.hypot(n.getX(i),n.getY(i),n.getZ(i))-1)<.001)
      assert.ok(geometry.boundingBox.min.y>0&&geometry.boundingBox.max.y<=f.height+.001)
      assert.ok(geometry.boundingBox.min.x>=-g.half-.001&&geometry.boundingBox.max.x<=g.half+.001)
    }
    const eye=new Vector3(-f.width*.129,f.floor+1.39,-f.length/2+1.819)
    for(const dx of [-.12,0,.143])for(const dy of [-.115,0,.084]){
      const ray=new Raycaster(eye,new Vector3(dx,dy,-1).normalize())
      assert.ok(ray.intersectObject(glass).length)
      assert.equal(ray.intersectObject(body).length,0)
    }
    const cast=x=>new Raycaster(new Vector3(x,.814,-14),new Vector3(0,0,1)).intersectObject(body)[0].point.z
    assert.ok(cast(0)<cast(.86)-.06)
    assert.ok(cast(.328)>cast(.86)+.4)
    const {position:p,color,railFinish}=body.geometry.attributes
    const lit=new Set()
    for(let i=0;i<p.count;i++)if(railFinish.getZ(i)>=64){
      assert.ok(color.getX(i)>.9)
      assert.equal(color.getY(i)<.1,rear)
      assert.ok(rear?p.getY(i)<1.62:p.getY(i)>1.66)
      lit.add(Math.sign(p.getX(i)))
    }
    assert.equal(lit.size,2)
    const uv=atlas.geometry.attributes.uv
    for(const [u,v] of [placard.destination,placard.operator,rear?placard.tailNumber:placard.number]){
      assert.ok(Array.from({length:uv.count},(_,i)=>i).some(i=>
        Math.abs(uv.getX(i)-u)<1e-5&&Math.abs(uv.getY(i)-(1-v))<1e-5))
    }
    for(const {geometry} of group.children)geometry.dispose()
  })
}

test('AREX express pinstripes follow the sliding leaves without covering the windows',()=>{
  for(const sign of [-1,1])for(const d of [-1,1]){
    const m=new CoachMesh(),z=f.doors[0],end=z+d*(f.doorWidth/2-.006)
    const displacement=d*(f.doorWidth/2-.008)
    m.slide=[0,displacement]
    stripe(m,f,sign*(g.half-.029),Math.min(z,end),Math.max(z,end),true)
    const {geometry}=m.build(coatings,'door').children[0]
    const {position:p,railSlide}=geometry.attributes
    const y=new Set()
    for(let i=0;i<p.count;i++){
      assert.ok(Math.abs(railSlide.getY(i)-displacement)<1e-4)
      assert.ok(p.getY(i)<f.floor+.82||p.getY(i)>f.floor+1.57)
      y.add(p.getY(i).toFixed(3))
    }
    for(const h of ['1.302','1.432','1.562'])assert.ok(y.has(h))
    geometry.dispose()
  }
})

test('AREX coaches have a side service mark and an unobstructed window band',()=>{
  for(const cab of [false,true]){
    const m=new CoachMesh(),limit=f.doors[1]-f.doorWidth/2
    stripe(m,f,g.half,-limit,limit,cab)
    const [body,atlas]=m.build(coatings,'side').children
    const p=body.geometry.attributes.position
    for(let i=0;i<p.count;i++)assert.ok(p.getY(i)<f.floor+.819||p.getY(i)>f.floor+1.735)
    assert.ok(Math.abs(atlas.geometry.attributes.uv.getX(0)-placard.service[0])<1e-6)
    body.geometry.dispose();atlas.geometry.dispose()
  }
})
