import {test} from 'node:test'
import assert from 'node:assert/strict'
import {MeshBasicMaterial} from 'three'
import {airportCar,airportCars,airportLead,getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh} from '../src/train/geometry.ts'
import {airportNose,airportStripe} from '../src/train/arex.ts'

const stock=getTrainSpec('Ke')
const g={front:-9.52,half:stock.width/2,eave:stock.height-.251}

test('AREX 223 has its own six car numbers and leaves the airport express and line 2 unchanged',()=>{
  assert.equal(stock.series,'2000')
  assert.equal(stock.number,airportCars[0])
  assert.equal(stock.count,6)
  assert.deepEqual(airportCars,['2823','2723','2423','2323','2223','2123'])
  assert.equal(stock.width,3.12)
  assert.equal(stock.length,20)
  assert.equal(stock.gauge,1.435)
  assert.equal(stock.doors.length,4)
  const express=getTrainSpec('KeX')
  assert.equal(express.number,'1017')
  assert.equal(express.series,'1000')
  assert.deepEqual(express.doors,[-6.72,6.72])
  assert.equal(getTrainSpec('K2').number,'2017')
})

test('AREX Seoul and airport ends reverse for partial services to Geomam',()=>{
  const stops=['서울역','검암','영종','인천공항2터미널'].map(name=>({name}))
  for(const [from,to,lead] of [[0,1,'2823'],[0,3,'2823'],[3,1,'2123'],[1,0,'2123']]){
    assert.equal(airportLead(stops,[stops[from],stops[to]],stops[to].name),lead)
    assert.deepEqual(airportCars.map((_,i)=>airportCar(lead,i)),from<to?airportCars:airportCars.toReversed())
  }
})

test('AREX cab retains a clear sloped windscreen, correct end plate and directional lights at either detail level',()=>{
  for(const rear of [true,false])for(const far of [true,false]){
    const mesh=new CoachMesh(!far,far,rear)
    const decals={number:[.1,.1,.05,.05],service:[.2,.1,.05,.05],destination:[.4,.1,.05,.05],operator:[.6,.1,.05,.05]}
    airportNose(mesh,stock,g,rear,decals)
    const material=new MeshBasicMaterial()
    const model=mesh.build({body:material,glass:material,atlas:material},'223')
    assert.equal(model.children.length,3)
    const [body,glass,atlas]=model.children.map(m=>m.geometry)
    for(const {geometry} of model.children){
      assert.ok(geometry.attributes.position.array.every(Number.isFinite))
      assert.ok(geometry.boundingBox.min.x>=-g.half-.01)
      assert.ok(geometry.boundingBox.max.x<=g.half+.01)
      assert.ok(geometry.boundingBox.min.y>0)
      assert.ok(geometry.boundingBox.max.y<=stock.height+.01)
    }
    const {position:p,color,railFinish}=body.attributes
    const sides=new Set()
    for(let i=0;i<p.count;i++){
      if(railFinish.getZ(i)<64)continue
      sides.add(Math.sign(p.getX(i)))
      assert.ok(color.getX(i)>.9)
      assert.equal(color.getY(i)<.1,rear)
    }
    assert.equal(sides.size,2)
    const window=glass.attributes.position
    const center=[]
    for(let i=0;i<window.count;i++)if(Math.abs(window.getX(i))<.001)center.push(window.getZ(i))
    assert.ok(Math.max(...center)-Math.min(...center)>.4)
    const u=atlas.attributes.uv
    const hasPlate=x=>Array.from({length:u.count},(_,i)=>u.getX(i)).some(v=>Math.abs(v-x)<1e-5)
    assert.equal(hasPlate(.2),rear)
    assert.equal(hasPlate(.1),!rear)
    material.dispose()
    for(const {geometry} of model.children)geometry.dispose()
  }
})

test('door livery stays on the moving leaves and clear of the glazing',()=>{
  const m=new CoachMesh()
  const d=stock.doorWidth/2
  m.slide=[d-.008,0]
  airportStripe(m,stock,g.half-.029,stock.doors[0],stock.doors[0]+d,true,true)
  const material=new MeshBasicMaterial()
  const {geometry}=m.build({body:material},'223 door').children[0]
  const {railSlide,position}=geometry.attributes
  for(let i=0;i<position.count;i++){
    assert.ok(Math.abs(railSlide.getX(i)-(d-.008))<1e-4)
    assert.equal(railSlide.getY(i),0)
    if(position.getY(i)>1.92&&position.getY(i)<2.86){
      const offset=position.getZ(i)-stock.doors[0]
      assert.ok(offset<.076||offset>d-.076)
    }
  }
  geometry.dispose()
  material.dispose()
})
