import {crc32} from 'node:zlib'
import {ShaderLib,Texture} from 'three'
import {getTrainSpec} from '../../../../src/train/fleet.ts'
import {makeCoatings} from '../../../../src/train/coatings.ts'
import {sets} from './fleet-list.mjs'
const list=v=>v.isTexture?crc32(v.image.data):v.toArray?v.toArray():[Number(v)]
const cases={}
for(const [code,vehicle] of sets)cases[code+(vehicle??'')]=()=>{
  const {coatings}=makeCoatings(getTrainSpec(code,vehicle),new Texture(),new Texture())
  return {input:{code,vehicle:vehicle??null},output:Object.values(coatings).map(m=>{
    const shader={uniforms:{},vertexShader:ShaderLib.standard.vertexShader,fragmentShader:ShaderLib.standard.fragmentShader}
    m.onBeforeCompile(shader)
    const params=Object.keys(shader.uniforms).sort().map(k=>[k,list(shader.uniforms[k].value)])
    return {program:m.customProgramCacheKey(),transparent:m.transparent,depthWrite:m.depthWrite,params:Object.fromEntries(params)}
  })}
}
export default cases
