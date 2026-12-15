import test from 'node:test'
import assert from 'node:assert/strict'
import {DoubleSide,MeshBasicMaterial,Raycaster,Vector3} from 'three'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh} from '../src/train/geometry.ts'
import {face,stripe} from '../src/train/photo/Kd.ts'

const f=getTrainSpec('Kd')
const g={front:-f.length/2+.48,eave:f.height-.251,half:f.width/2}
const mat=new MeshBasicMaterial({side:DoubleSide})
const mesh=m=>m.build({body:mat,glass:mat,atlas:mat,screen:mat},'351')
for(const rear of [false,true]){
  test('351017 and 351917 have a clear cab view and correctly paired lamps, rear='+rear,()=>{
    const m=new CoachMesh(true,false,rear)
    face(m,f,g,rear)
    const car=mesh(m)
    for(const part of car.children){
      const pos=part.geometry.getAttribute('position')
      assert.ok(pos.array.every(Number.isFinite))
      const bounds=part.geometry.boundingBox
      assert.ok(bounds.min.y>0&&bounds.max.y<f.wire)
      assert.ok(bounds.min.z>-f.length/2-.24)
      for(let j=0;j<pos.count;j++){
        const x=pos.getX(j),y=pos.getY(j)
        if(y>=f.floor&&y<g.eave&&Math.abs(x)<g.half)assert.ok(pos.getZ(j)<=g.front+.001)
      }
    }
    const body=car.getObjectByName('351 / body')
    const glass=car.getObjectByName('351 / glass')
    const pos=body.geometry.getAttribute('position'),finish=body.geometry.getAttribute('railFinish')
    const lit=new Set()
    for(let i=0;i<pos.count;i++){
      if(finish.getZ(i)<210)continue
      // Outer red markers on the tail and inner white headlights on the lead.
      assert.equal(Math.abs(pos.getX(i))>1.046,rear)
      lit.add(Math.sign(pos.getX(i)))
    }
    assert.deepEqual([...lit].sort(),[-1,1])
    const depths=[]
    for(const x of [-.81,-.67,-.53]){
      const ray=new Raycaster(new Vector3(x,f.floor+1.357,-f.length/2+1.631),new Vector3(0,0,-1))
      assert.equal(ray.intersectObject(body).length,0)
      depths.push(ray.intersectObject(glass)[0].point.z)
    }
    assert.ok(depths[0]>depths[1]&&depths[1]>depths[2])
  })
}
test('351017 door colours move with the leaves and leave the glass clear on either side',()=>{
  for(const side of [-1,1]){
    const x=side*(g.half-.029)
    const m=new CoachMesh()
    for(const z of f.doors)for(const d of [-1,1]){
      const a=z+d*.008,b=z+d*(f.doorWidth/2-.006)
      m.slide=side>0?[0,d*.64]:[d*.64,0]
      stripe(m,f,x,Math.min(a,b),Math.max(a,b))
    }
    const body=mesh(m).getObjectByName('351 / body')
    const slide=body.geometry.getAttribute('railSlide')
    for(let j=0;j<slide.count;j++)assert.ok(Math.abs(slide.getX(j)+slide.getY(j))>.63)
    for(const z of f.doors)for(const d of [-1,1]){
      const centre=z+d*f.doorWidth/4
      const hits=u=>new Raycaster(new Vector3(2*side,f.floor+u,centre),new Vector3(-side,0,0)).intersectObject(body)
      for(const u of [.8,1.25,1.7])assert.equal(hits(u).length,0)
      for(const u of [.3,.72,1.82])assert.ok(hits(u).length>0)
    }
  }
})
