import assert from 'node:assert/strict'
import {test} from 'node:test'
import {Raycaster,Scene,Vector3} from 'three'
import {SeoulIcons,seoulIcon} from '../src/scene/seoul-icons.ts'

// Exercise the actual submitted index range, including distance switches.
function vertices(mesh,x,z,radius){
  if(!mesh.visible)return []
  const {attributes:{position},index,drawRange}=mesh.geometry
  const points=[]
  for(let i=0;i<drawRange.count;i++){
    const j=index.getX(i)
    const px=position.getX(j)-x,pz=position.getZ(j)-z
    if(px*px+pz*pz<radius*radius)points.push([px,position.getY(j),pz])
  }
  return points
}

test('the dedicated model replaces one footprint without erasing the mall or adjacent towers',()=>{
  for(const [x,z] of [[11020,5933],[904,1643],[-829,4129],[7339,6179],[5781,2427],[5887,2967],[7215,5279]]){
    assert.ok(seoulIcon(x,z))
    assert.ok(seoulIcon(x,z,true))
    assert.equal(seoulIcon(x-1,z+65536,true),false)
  }
  for(const [x,z] of [[-3337,5122],[-4487,4366],[-4611,4546],[-1463,3769]]){
    assert.equal(seoulIcon(x,z),false)
    assert.equal(seoulIcon(x,z,true),true)
  }
  for(const [x,z] of [[10973,5903],[7345,6281],[-3105,5744]])assert.equal(seoulIcon(x,z,true),false)
})

test('a 10 km sightline still includes the split Jamsil crown and the 480 m Namsan antenna',()=>{
  const scene=new Scene(),icons=new SeoulIcons(scene,(x,z)=>x===904&&z===1643?260:20)
  icons.update(1020,5933,'day',true)
  const mesh=scene.children[0]
  const lotte=vertices(mesh,11020,5933,65)
  assert.equal(Math.max(...lotte.map(p=>p[1])),575)
  assert.ok(Math.min(...lotte.map(p=>p[1]))<20)
  const width=y=>Math.max(...lotte.filter(p=>p[1]===y).map(([x,,z])=>Math.hypot(x,z)))
  assert.ok(width(92)>width(369)&&width(369)>width(575))
  const lips=lotte.filter(p=>p[1]===575).map(([x,,z])=>z*Math.cos(.395)-x*Math.sin(.395))
  assert.ok(lips.some(n=>n>10)&&lips.some(n=>n< -10))
  assert.ok(lips.every(n=>Math.abs(n)>3))
  const namsan=vertices(mesh,904,1643,45)
  assert.ok(Math.min(...namsan.map(p=>p[1]))<260)
  assert.equal(Math.max(...namsan.map(p=>p[1])),480)
  // The straight shaft after the 2025 removal of the two steel platforms.
  for(const h of [298,303,308]){
    const ray=new Raycaster(new Vector3(920,h,1643),new Vector3(-1,0,0),0,16)
    const first=ray.intersectObject(mesh)[0]
    assert.ok(first&&first.point.x>908&&first.point.x<910)
  }
  icons.dispose()
})

test('the riverside model switch shares the 3200 m cutoff with the detailed 63 Building',()=>{
  const scene=new Scene(),icons=new SeoulIcons(scene)
  for(const d of [3199,3200,3201,3200,3199]){
    icons.update(-3337+d,5122,'day',true)
    const gold=vertices(scene.children[0],-3337,5122,65)
    assert.equal(gold.length>0,d>=3200)
  }
  icons.update(-18000,5122,'day',true)
  assert.equal(scene.children[0].visible,false)
  icons.update(200,5000,'night',true)
  assert.ok(scene.children[0].visible)
  icons.dispose()
})

test('the skyline stays in one bounded indexed batch and releases it when leaving the route',()=>{
  const scene=new Scene(),icons=new SeoulIcons(scene)
  icons.update(2600,3000,'day',false)
  assert.equal(scene.children.length,0)
  icons.update(2600,3000,'day',true)
  assert.equal(scene.children.length,1)
  const mesh=scene.children[0]
  const {geometry,material}=mesh
  const {position,pane,color,afterDark}=geometry.attributes
  assert.ok(position.count<65536)
  for(const attr of [position,pane,color,afterDark]){
    assert.equal(attr.count,position.count)
    assert.ok(attr.array.every(Number.isFinite))
  }
  assert.equal(geometry.drawRange.count,geometry.index.count)
  assert.ok(geometry.drawRange.count<24000)
  assert.ok(geometry.index.array.every(i=>i<position.count))
  const a=new Vector3(),b=new Vector3(),c=new Vector3()
  for(let i=0;i<geometry.index.count;i+=3){
    a.fromBufferAttribute(position,geometry.index.getX(i))
    b.fromBufferAttribute(position,geometry.index.getX(i+1))
    c.fromBufferAttribute(position,geometry.index.getX(i+2))
    assert.ok(b.sub(a).cross(c.sub(a)).lengthSq()>1e-8,'collapsed triangle '+i/3)
  }
  const shader={uniforms:{},vertexShader:'#include <color_vertex>',fragmentShader:'#include <color_fragment>\n#include <fog_fragment>'}
  material.onBeforeCompile(shader)
  assert.equal(shader.uniforms.iconNight.value,0)
  const version=geometry.index.version
  icons.update(2601,3001,'night',true)
  assert.equal(shader.uniforms.iconNight.value,1)
  assert.equal(geometry.index.version,version)
  assert.ok(scene.children[0]===mesh)
  let disposed=0
  geometry.addEventListener('dispose',()=>disposed++)
  material.addEventListener('dispose',()=>disposed++)
  icons.dispose()
  assert.equal(disposed,2)
  assert.equal(scene.children.length,0)
})
