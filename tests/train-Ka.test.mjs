import assert from 'node:assert/strict'
import {test} from 'node:test'
import {DoubleSide,MeshBasicMaterial,Raycaster,Vector3} from 'three'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh,kinds,led,light} from '../src/train/geometry.ts'
import * as Ka from '../src/train/photo/Ka.ts'
import * as Kb from '../src/train/photo/Kb.ts'

const material=new MeshBasicMaterial({side:DoubleSide})
const coatings=Object.fromEntries(kinds.map(key=>[key,material]))

for(const [code,model] of Object.entries({Ka,Kb})){
  const f=getTrainSpec(code)
  const g={front:-f.length/2+.48,eave:f.height-.251,half:f.width/2}
  test(code+' driver sight line passes through glazing and clears the wipers and door posts',()=>{
    const m=new CoachMesh()
    model.face(m,f,g,false)
    const nose=m.build(coatings,code)
    const eye=new Vector3(-f.width*.129,f.floor+1.39,-f.length/2+1.819)
    for(const distance of [15,35,100]){
      const target=new Vector3(0,0,-f.length/2-distance)
      const ray=new Raycaster(eye,target.sub(eye).normalize())
      const hits=ray.intersectObject(nose)
      assert.deepEqual([...new Set(hits.map(h=>h.object.name))],[code+' / glass'],distance+' m')
    }
  })
  test(code+' front projectors and red rear markers illuminate on opposite ends',()=>{
    for(const rear of [true,false]){
      const m=new CoachMesh(!rear,false,rear)
      model.face(m,f,g,rear)
      const {position,color,railFinish}=m.build(coatings,code).getObjectByName(code+' / body').geometry.attributes
      const sides=new Set()
      for(let i=0;i<position.count;i++){
        if(railFinish.getZ(i)<Math.round(light[2]*32))continue
        assert.equal(railFinish.getZ(i),Math.round(32*(rear?led:light)[2]))
        assert.equal(color.getY(i)<.1,rear)
        sides.add(Math.sign(position.getX(i)))
      }
      assert.deepEqual(sides,new Set([-1,1]))
    }
  })
  test(code+' painted belts stay below the saloon and sliding door windows',()=>{
    for(const side of [-1,1])for(const door of [true,false]){
      const m=new CoachMesh(),x=side*(g.half-(door?.029:0))
      const z=door?f.doors[0]:g.front
      model.stripe(m,f,x,z,z+(door?.6:1.6))
      const box=m.build(coatings,code).getObjectByName(code+' / body').geometry.boundingBox
      assert.ok(box.max.y<=f.floor+(door?.777:.819)+1e-5)
      assert.ok(box.min.y>=f.floor-.22501)
    }
  })
}
