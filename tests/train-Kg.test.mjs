import test from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh} from '../src/train/geometry.ts'
import {face,stripe} from '../src/train/photo/Kg.ts'

const f=getTrainSpec('Kg')
const g={half:f.width/2,eave:f.height-.251,front:-f.length/2+.48}
const material=new T.MeshBasicMaterial({side:T.DoubleSide})
const coats={body:material,atlas:material,glass:material,screen:material}
function nose(rear,distant=false){
  const m=new CoachMesh(!distant,distant,rear)
  face(m,f,g,rear)
  return m.build(coats,'D000')
}

test('D000 driver sight lines pass through the three windscreen panes at both detail levels',()=>{
  for(const distant of [true,false]){
    const model=nose(false,distant)
    const glass=model.getObjectByName('D000 / glass')
    const body=model.getObjectByName('D000 / body')
    for(const x of [-f.width*.129,0,-.822,.822]){
      for(const y of [2.22,2.54,2.88]){
        const ray=new T.Raycaster(new T.Vector3(x,y,-8.181),new T.Vector3(0,0,-1))
        assert.ok(ray.intersectObject(glass).length)
        assert.equal(ray.intersectObject(body).length,0)
      }
    }
    const bounds=new T.Box3().setFromObject(model)
    assert.ok(bounds.min.z< -f.length/2&&bounds.min.y>.12)
    assert.ok(bounds.max.z<=g.front+1)
  }
})

test('D000 white headlamps and inboard red tail lamps alternate at the two ends',()=>{
  for(const rear of [false,true]){
    const {railFinish,position,color}=nose(rear).getObjectByName('D000 / body').geometry.attributes
    const lit=new Set()
    for(let i=0;i<position.count;i++){
      if(railFinish.getZ(i)<64)continue
      lit.add(Math.sign(position.getX(i)))
      assert.equal(color.getY(i)<.1,rear)
      assert.equal(Math.abs(position.getX(i))<1,rear)
    }
    assert.deepEqual([...lit].sort(),[-1,1])
  }
})

test('D000 door bands stay below the glazing and travel with the sliding leaf',()=>{
  const m=new CoachMesh()
  m.slide=[.64,0]
  stripe(m,f,-g.half+.029,-7.71,-7.085)
  const model=m.build(coats,'D000')
  const bounds=new T.Box3().setFromObject(model)
  assert.ok(bounds.max.y<f.floor+.77)
  assert.ok(bounds.min.y>f.floor)
  const body=model.getObjectByName('D000 / body')
  assert.equal(body.geometry.index.count,12)
  const slide=body.geometry.getAttribute('railSlide')
  for(let i=0;i<slide.count;i++)assert.ok(Math.abs(slide.getX(i)-.64)<.0001)
})
