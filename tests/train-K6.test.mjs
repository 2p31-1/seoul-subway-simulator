import {test} from 'node:test'
import assert from 'node:assert/strict'
import {DoubleSide,MeshBasicMaterial,Raycaster,Vector3} from 'three'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh,led} from '../src/train/geometry.ts'
import {face,stripe} from '../src/train/photo/K6.ts'

const spec=getTrainSpec('K6')
const {floor,width,height,length}=spec
const cab={half:width/2,eave:height-.251,front:-length/2+.48}
const mat=new MeshBasicMaterial({side:DoubleSide})
const build=m=>m.build({body:mat,atlas:mat,glass:mat},'6000')

test('Line 6 windscreen stays transparent across the driving sight line on both levels of detail',()=>{
  for(const detailed of [false,true]){
    const m=new CoachMesh(detailed)
    face(m,spec,cab,false)
    const car=build(m),eye=new Vector3(-width*.129,floor+1.39,-length/2+1.819)
    for(const dx of [-.09,0,.23])for(const dy of [-.14,0,.19]){
      const ray=new Raycaster(eye,new Vector3(dx,dy,-1).normalize())
      const hits=ray.intersectObject(car)
      assert.ok(hits.length&&hits.every(hit=>hit.object.name.endsWith('/ glass')))
    }
  }
})

test('Line 6 lights the inner pair on approach and the red outer pair at the rear',()=>{
  for(const rear of [false,true]){
    const m=new CoachMesh(true)
    face(m,spec,cab,rear)
    const {position,railFinish,color}=build(m).children[0].geometry.attributes
    const sides=new Set()
    for(let i=0;i<position.count;i++){
      if(railFinish.getZ(i)!==led[2]*32)continue
      const x=position.getX(i)
      sides.add(Math.sign(x))
      assert.equal(Math.abs(x)>.94,rear)
      assert.equal(color.getY(i)<.2,rear)
    }
    assert.equal(sides.size,2)
  }
})

test('Line 6 waist stripe follows each sliding leaf and stays below the glass',()=>{
  for(const side of [-1,1]){
    const m=new CoachMesh()
    m.slide=[side*.6,side*.08]
    stripe(m,spec,side*(width/2-.012),0,spec.doorWidth/2)
    const {position,railSlide}=build(m).children[0].geometry.attributes
    assert.ok(position.count>0)
    for(let i=0;i<position.count;i++){
      assert.ok(position.getY(i)<floor+.77)
      assert.ok(Math.abs(railSlide.getX(i)-m.slide[0])<.001)
      assert.ok(Math.abs(railSlide.getY(i)-m.slide[1])<.001)
    }
  }
})
