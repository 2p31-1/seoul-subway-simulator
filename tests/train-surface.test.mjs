import {test} from 'node:test'
import assert from 'node:assert/strict'
import {ShaderLib,Texture} from 'three'
import {stock} from '../src/seoul/stock.ts'
import {getTrainSpec} from '../src/train/fleet.ts'
import {makeCoatings} from '../src/train/coatings.ts'

test('Seoul body and glass finishes cover all fleets without per-line shader variants',()=>{
  const programs=new Map()
  const seoul=[...Object.keys(stock),'KeX','K2S','K9X']
  // G and T have different cab profiles, with T sharing profile 0 with Kc.
  for(const line of [...seoul,'G','T']){
    const train=makeCoatings(getTrainSpec(line),new Texture(),new Texture())
    try{
      for(const key of ['body','glass']){
        const material=train.coatings[key]
        const shader={...ShaderLib.standard,uniforms:{}}
        material.onBeforeCompile(shader)
        assert.equal(shader.uniforms.railSeoul.value,seoul.includes(line),line+' '+key)
        const program=[material.customProgramCacheKey(),shader.vertexShader,shader.fragmentShader]
        if(!programs.has(key))programs.set(key,program)
        assert.deepEqual(program,programs.get(key),line+' '+key)
      }
    }finally{train.dispose()}
  }
})
