import test from 'node:test'
import assert from 'node:assert/strict'
import {DoubleSide,MeshBasicMaterial,Raycaster,Vector3} from 'three'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh,led} from '../src/train/geometry.ts'
import {placard} from '../src/train/printing.ts'
import {face,stripe} from '../src/train/photo/K3.ts'

const f=getTrainSpec('K3')
const g={half:f.width/2,front:-f.length/2+.48,eave:f.height-.251}
const basic=new MeshBasicMaterial({side:DoubleSide})
const coatings={body:basic,glass:basic,atlas:basic,screen:basic}

test('K3 curved windscreen clears the driver’s sight lines',()=>{
  const m=new CoachMesh()
  face(m,f,g,false)
  const train=m.build(coatings,'316')
  const hits=[]
  const eye=new Vector3(-f.width*.129,f.floor+1.39,-f.length/2+1.819)
  for(const x of [-.23,0,.23])for(const y of [-.045,0,.13]){
    const ray=new Raycaster(eye,new Vector3(x,y,-1).normalize())
    const nearest=ray.intersectObject(train)
    assert.ok(nearest.length>0)
    assert.ok(nearest.every(h=>h.object.name==='316 / glass'))
    if(!y)hits.push(nearest[0].point.z)
  }
  assert.ok(hits[0]-hits[1] > hits[1]-hits[2]+.005)
})

test('K3 front and rear number decals preserve the same digit proportions',()=>{
  const ratios=[]
  for(const rear of [false,true]){
    const m=new CoachMesh()
    face(m,f,g,rear)
    const {position,uv}=m.build(coatings,'316').getObjectByName('316 / atlas').geometry.attributes
    const [u,v,w,h]=rear?placard.tailNumber:placard.number
    const xs=[],ys=[]
    for(let i=0;i<position.count;i++){
      if(position.getY(i)>1.35)continue
      const x=uv.getX(i),y=1-uv.getY(i)
      assert.ok(x>=u-.00001 && x<=u+w+.00001 && y>=v-.00001 && y<=v+h+.00001)
      xs.push(x)
      ys.push(y)
    }
    assert.ok(xs.length>0)
    ratios.push((Math.max(...xs)-Math.min(...xs))/(Math.max(...ys)-Math.min(...ys)))
  }
  assert.ok(Math.abs(ratios[0]-ratios[1])<.001)
})

test('K3 uses upper white headlamps and lower red markers on both sides at each detail level',()=>{
  for(const rear of [false,true])for(const distant of [false,true]){
    const m=new CoachMesh(!distant,distant,rear)
    face(m,f,g,rear)
    const group=m.build(coatings,'316')
    const body=group.getObjectByName('316 / body').geometry
    const {railFinish,color,position}=body.attributes
    const sides=new Set()
    for(let i=0;i<position.count;i++){
      if(railFinish.getZ(i)!==led[2]*32)continue
      assert.ok(rear?position.getY(i)<1.5:position.getY(i)>1.6)
      assert.ok(color.getX(i)>.8)
      assert.ok(rear?color.getZ(i)<.1:color.getZ(i)>.7)
      sides.add(Math.sign(position.getX(i)))
    }
    assert.deepEqual(sides,new Set([-1,1]))
    body.computeBoundingBox()
    assert.ok(body.boundingBox.min.z < -f.length/2-.1)
    assert.ok(body.boundingBox.max.y>=f.height-.005)
    for(const {geometry} of group.children)assert.ok(geometry.attributes.position.array.every(Number.isFinite))
  }
})

test('K3 orange livery moves with each sliding leaf and clears its window',()=>{
  for(const side of [-1,1])for(const direction of [-1,1]){
    const m=new CoachMesh(),travel=direction*(f.doorWidth/2-.008)
    m.slide=side<0?[travel,0]:[0,travel]
    const z=f.doors[0]
    stripe(m,f,side*(g.half-.029),z+Math.min(0,travel),z+Math.max(0,travel))
    const {position,railSlide}=m.build(coatings,'leaf').children[0].geometry.attributes
    for(let i=0;i<position.count;i++){
      assert.ok(Math.abs(railSlide.getComponent(i,side<0?0:1)-travel)<.0001)
      assert.ok(position.getY(i)>f.floor && position.getY(i)<f.floor+.777)
    }
  }
})
