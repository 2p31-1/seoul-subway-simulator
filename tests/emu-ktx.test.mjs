import test from 'node:test'
import assert from 'node:assert/strict'
import {makeIntercity} from '../src/train/intercity.ts'
import {emuCars} from '../src/train/emu-ktx.ts'
import {getTrainSpec} from '../src/train/fleet.ts'

for(const [kind,count,length] of [['eum',6,150.5],['cheongryong',8,199.1]]){
  test(kind+' preserves KORAIL length, opposite end cabs and three shared car meshes',()=>{
    const model=makeIntercity(kind)
    try{
      const cars=model.cars.map(car=>car.children[0])
      assert.equal(cars.length,count)
      assert.equal(model.lengths[0],26.25)
      assert.ok(Math.abs(model.lengths.reduce((a,b)=>a+b)-length)<1e-6)
      assert.equal(cars[0].rotation.y,0)
      assert.equal(cars.at(-1).rotation.y,Math.PI)
      assert.equal(cars[0].geometry,cars.at(-1).geometry)
      assert.notEqual(cars[0].material,cars.at(-1).material)
      assert.equal(new Set(cars.map(car=>car.geometry)).size,3)
      for(const [i,car] of cars.entries()){
        const {min,max}=car.geometry.boundingBox
        assert.ok(Math.abs(max.x-min.x-3.15)<1e-5)
        assert.ok(Math.abs(max.z-min.z-model.lengths[i])<1e-5)
        assert.ok(min.y>=0&&min.y<.04)
        const wire=getTrainSpec('Kc').wire
        assert.ok(max.y<=wire+.001)
        assert.equal(Math.abs(max.y-wire)<.001,i===1||i===count-2)
      }
      for(const car of cars.slice(0,3)){
        const {position,normal}=car.geometry.attributes
        for(let i=0;i<position.count;i++){
          assert.ok(Number.isFinite(position.getX(i)+position.getY(i)+position.getZ(i)))
          assert.ok(Math.hypot(normal.getX(i),normal.getY(i),normal.getZ(i))>.99)
        }
      }
    }finally{model.dispose()}
  })
}

test('Eum carries upper gold piping and Cheongryong lower gold bands, with different nose profiles',()=>{
  const heights=[]
  for(const kind of Object.keys(emuCars)){
    const model=makeIntercity(kind)
    try{
      const head=model.cars[0].children[0].geometry.attributes
      let nose=0,lamps=0
      for(let i=0;i<head.position.count;i++){
        if(head.position.getZ(i)<-13.12)nose=Math.max(nose,head.position.getY(i))
        if(head.railFinish.getZ(i)>100)lamps++
      }
      assert.ok(lamps>0)
      heights.push(nose)
      const {position,color}=model.cars[2].children[0].geometry.attributes
      const band=[]
      for(let i=0;i<color.count;i++){
        if(color.getX(i)>.72&&color.getY(i)>.4&&color.getZ(i)<.27)band.push(position.getY(i))
      }
      assert.ok(band.length>0)
      assert.ok(kind==='eum'?Math.min(...band)>3.3:Math.max(...band)<1.9)
    }finally{model.dispose()}
  }
  assert.ok(heights[0]>heights[1]+.05)
})
