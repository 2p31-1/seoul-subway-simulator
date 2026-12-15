import test from 'node:test'
import assert from 'node:assert/strict'
import {DoubleSide,MeshBasicMaterial,Raycaster,Vector3} from 'three'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh} from '../src/train/geometry.ts'
import * as gtx from '../src/train/photo/Ko.ts'
import * as seohae from '../src/train/photo/Ki.ts'

const material=new MeshBasicMaterial({side:DoubleSide})
const coatings={body:material,glass:material,atlas:material,screen:material}
for(const [code,model] of [['Ko',gtx],['Ki',seohae]]){
  const f=getTrainSpec(code)
  const g={half:f.width/2,eave:f.height-.251,front:-f.length/2+.48,cabBack:f.doors[0]-f.doorWidth/2-.135}
  for(const rear of [false,true])test(code+' cab glazing, destination and '+(rear?'red markers':'headlights'),()=>{
    const m=new CoachMesh(!rear)
    model.face(m,f,g,rear)
    const group=m.build(coatings,code)
    const glass=group.getObjectByName(code+' / glass')
    const body=group.getObjectByName(code+' / body')
    const atlas=group.getObjectByName(code+' / atlas')
    assert.ok(atlas.geometry.attributes.position.count>=12)
    for(const {geometry} of group.children){
      const {min,max}=geometry.boundingBox
      assert.ok(min.x>=-g.half-.01&&max.x<=g.half+.01)
      assert.ok(min.z>=-f.length/2-.02&&max.z<=g.front+.05)
      assert.ok(max.y<=f.height+.001)
    }
    const eye=new Vector3(-f.width*.129,f.floor+1.39,-f.length/2+1.819)
    for(const pitch of [-.055,0,.09]){
      const ray=new Raycaster(eye,new Vector3(0,pitch,-1).normalize())
      assert.ok(ray.intersectObject(glass).length)
      assert.equal(ray.intersectObjects([body,atlas]).length,0)
    }
    const lamps=new Set()
    const {position,color,railFinish}=body.geometry.attributes
    for(let i=0;i<position.count;i++){
      if(railFinish.getZ(i)<200)continue
      lamps.add(Math.sign(position.getX(i)))
      assert.ok(color.getX(i)>.8)
      assert.equal(color.getY(i)<.1,rear)
    }
    assert.deepEqual(lamps,new Set([-1,1]))
  })

  test(code+' livery clears the passenger, crew and sliding door windows',()=>{
    for(const s of [-1,1]){
      const m=new CoachMesh()
      const x=g.half*s
      model.stripe(m,f,x,g.front,g.cabBack)
      model.stripe(m,f,x,f.doors[0]+f.doorWidth/2,f.doors[1]-f.doorWidth/2)
      model.stripe(m,f,x-.029*s,f.doors[1]+.008,f.doors[1]+f.doorWidth/2-.006)
      const group=m.build(coatings,code)
      const windows=[g.front+.45,g.cabBack-.442,(f.doors[0]+f.doors[1])/2,f.doors[1]+f.doorWidth/4]
      for(const z of windows){
        const ray=new Raycaster(new Vector3(x+s,f.floor+1.25,z),new Vector3(-s,0,0))
        assert.equal(ray.intersectObject(group).length,0)
      }
    }
  })
}
