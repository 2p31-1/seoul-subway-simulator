import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {Batch} from '../src/scene/geometry.ts'
import {castFinish,weatherAbsorber} from '../src/scene/concrete-weathering.ts'
import {verge} from '../src/scene/verge.ts'

function surfaces(){
  const items=new Map(),textures=[]
  return {
    textures,keep(t){textures.push(t);return t},
    has:k=>items.has(k),
    set(k,m){m.name=k;items.set(k,m);return k},
    material(k,vertex=false){
      if(!items.has(k))this.set(k,new T.MeshStandardMaterial())
      const m=items.get(k)
      if(!vertex)return m
      if(!items.has(k+'-vertex'))items.set(k+'-vertex',m.clone())
      return items.get(k+'-vertex')
    }
  }
}

test('only wide Seoul bridge supports get a separate batch, including rotated shafts',()=>{
  for(const code of ['K7','Ke','G','T']){
    const c={line:{code},layoutSign:()=>1,frame:()=>({x:0,y:0,z:0,dx:0,dz:1,yaw:1.3})}
    const batch=new Batch(c,surfaces())
    batch.block('column',0,0,0,.36,6,1.1)
    batch.box('column',10,0,0,1.17,6.91,1.57)
    batch.pole('column',20,0,0,1.14,10)
    batch.block('base',1,0,0,4,8,2)
    const counts={}
    for(const mesh of batch.finish().group.children){
      const key=mesh.material.name
      counts[key]=(counts[key]??0)+mesh.count
    }
    assert.deepEqual(counts,code.startsWith('K')?{column:1,'seoul-pier':2,base:1}:{column:3,base:1})
    batch.dispose()
  }
})

test('cast and acoustic finishes reuse one lazy, repeatable mipmapped noise map per kit',()=>{
  function run(){
    const kit=surfaces()
    castFinish(kit,'seoul-pier')
    castFinish(kit,'cast-panel')
    weatherAbsorber(kit)
    assert.equal(kit.textures.length,0)
    const programs=new Set()
    for(const key of ['seoul-pier','cast-panel','absorber']){
      const material=kit.material(key,key!=='seoul-pier')
      programs.add(material.customProgramCacheKey())
      const shader={...T.ShaderLib.standard,uniforms:{}}
      material.onBeforeCompile(shader)
      assert.match(shader.fragmentShader,/texture2D\(castNoise,/)
      assert.equal(shader.uniforms.castNoise.value,kit.textures[0])
    }
    assert.equal(programs.size,3)
    assert.equal(kit.textures.length,1)
    return kit.textures[0]
  }
  const a=run(),b=run()
  assert.notEqual(a,b)
  assert.equal(a.wrapS,T.RepeatWrapping)
  assert.equal(a.wrapT,T.RepeatWrapping)
  assert.equal(a.generateMipmaps,true)
  assert.deepEqual(a.image.data,b.image.data)
  a.dispose();b.dispose()
})

// Use a long route distance to expose loss of UV precision at section joins.
for(const [key,names,length,d] of [
  ['cast-panel',['연천','전곡'],8600,1440],
  ['absorber',['도봉','방학'],1300,660]
])test(key+' weathering follows the same wall through streaming seams and direction changes',()=>{
  const start=100000
  function span(dir,side,a,z){
    const stations=(dir===1?names:names.toReversed()).map((name,index)=>({
      stop:{name},index,d:start+index*length,half:75
    }))
    const c={dir,stations,line:{code:'K1'},before:()=>stations[0],layoutSign:()=>1,
      frame:d=>({x:0,y:0,z:d-start,dx:0,dz:1,yaw:0})}
    const batch=new Batch(c,surfaces())
    verge(batch,start+a,start+z,side,()=>0,true)
    const mesh=batch.finish().group.children.find(m=>m.material.name===key)
    const uv=mesh.geometry.attributes.uv
    const result=[Math.abs(uv.getY(0)),Math.abs(uv.getY(uv.count-1))]
    batch.dispose()
    return result
  }
  const first=span(1,1,d-60,d),second=span(1,1,d,d+60)
  assert.equal(first[1],second[0])
  assert.ok(first[1]<1000)
  assert.notEqual(first[1],span(1,-1,d-60,d)[1])
  assert.deepEqual(span(-1,-1,length-d,length-d+60),first.toReversed())
})
