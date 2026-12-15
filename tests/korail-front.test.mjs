import {test} from 'node:test'
import assert from 'node:assert/strict'
import {getTrainSpec,lineOneCars,lineOneTail} from '../src/train/fleet.ts'
import {ShaderLib,Texture} from 'three'
import {makeCoatings} from '../src/train/coatings.ts'

test('Line 1 keeps distinct cab numbers with the same set ID on both ends',()=>{
  const pairs={312025:'312925',312014:'312914',311047:'311947',5111:'5011'}
  for(const id of lineOneCars){
    for(const route of ['K1','K1X']){
      const train=getTrainSpec(route,id)
      assert.equal(train.number,id)
      assert.equal(lineOneTail(train.number),pairs[id])
      assert.equal(train.series,id==='5111'?'5000':id.slice(0,3)+'000')
    }
  }
})

test('Line 1 and Woojin exterior finishes reuse the car texture across passes',()=>{
  for(const [line,car,profile] of [
    ['K1','312025',7],['K1','312014',8],['K1','311047',9],['K1','5111',10],
    ['K5',undefined,11],['K5M',undefined,11],['K2',undefined,6],['K6',undefined,0],
  ]){
    const stock=makeCoatings(getTrainSpec(line,car),new Texture(),new Texture())
    const maps=new Set()
    for(const material of Object.values(stock.coatings)){
      const shader={...ShaderLib.standard,uniforms:{}}
      material.onBeforeCompile(shader)
      assert.equal(shader.uniforms.railProfile.value,profile)
      maps.add(shader.uniforms.railNoise.value)
    }
    assert.equal(maps.size,1)
    const [noise]=maps
    assert.equal(noise.generateMipmaps,true)
    let disposed=false
    noise.addEventListener('dispose',()=>{disposed=true})
    stock.dispose()
    assert.ok(disposed)
  }
})
