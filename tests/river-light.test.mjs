import assert from 'node:assert/strict'
import {test} from 'node:test'
import * as T from 'three'
import {Rivers} from '../src/scene/rivers.ts'
import {spans} from '../src/scene/bridges.ts'
import {bridgeRoads} from '../src/scene/seoul-land.ts'
import {waterLevel} from '../src/scene/riverside.ts'
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {readFileSync} from 'node:fs'

const db=JSON.parse(readFileSync(new URL('../public/data/seoul.json',import.meta.url)))
function section(code,name,dir){
  const {plan,tracks}=departure(db,code,db[code].stops.findIndex(s=>s[1]===name),dir)
  return new Course(plan.line,dir,tracks)
}

test('Dongjak keeps its side decks without rendering the same mapped roads underneath',()=>{
  // OSM segments at the channel centre, plus a crossing and a bank road.
  const transverse=[350,6025,393,6025,14,1]
  const bank=[470,6067,480,6021,14,1]
  const rows=[[373,6046,382,6003,14,1],[354,6021,344,6067,14,1],transverse,bank]
  const roads={'1,24':rows,'7,12':[bank]}
  for(const dir of [1,-1]){
    const filtered=bridgeRoads(section('K4','이촌',dir),roads)
    assert.deepEqual(filtered['1,24'],[transverse,bank])
    assert.equal(filtered['7,12'],roads['7,12'])
    assert.equal(roads['1,24'].length,4)
  }
})

test('the Gapyeong crossing spans the mapped water on both tracks before the tunnel',()=>{
  for(const dir of [1,-1]){
    const c=section('Kf','가평',dir)
    const [[a,b]]=c.track.water
    const station=c.stations.find(s=>s.stop.name==='가평')
    for(const offset of [1260,1870]){
      const d=station.d+dir*offset
      assert.ok(a<d&&d<b)
    }
    const [bridge]=spans(c)
    const west=c.frame(dir===1?bridge.a:bridge.b),east=c.frame(dir===1?bridge.b:bridge.a)
    assert.ok(Math.hypot(west.x-47375,west.z+27809)<10)
    assert.ok(Math.hypot(east.x-48765,east.z+28595)<15)
    assert.ok(!c.tunnel(bridge.a)&&!c.tunnel(bridge.b))
    assert.equal(waterLevel(c,a,b),54)
  }
  const c=section('Kc','운길산',1)
  assert.equal(waterLevel(c,...c.track.water.at(-1)),28)
})

function crossing(dir){
  const scene=new T.Scene(),camera=new T.PerspectiveCamera(55,16/9,.1,2500)
  scene.fog=new T.FogExp2(0x91b2ca,.00073)
  const course={
    line:{code:'K4'},track:{water:[[10,210]]},dir,
    layoutSign:()=>dir,nearest:()=>({d:-200,half:80,side:-1,stop:{code:'431'}}),
    frame:d=>({x:0,y:21,z:-d*dir,yaw:dir===1?0:Math.PI,dx:0,dz:-dir})
  }
  const kit={material:()=>new T.MeshBasicMaterial()}
  const river=new Rivers(course,kit,scene)
  river.update(110,0,'day')
  camera.position.set(0,23,-110*dir)
  camera.lookAt(0,10,-200*dir)
  const water=scene.children.find(o=>o.isMesh)
  const renderer={
    target:null,shadowMap:{autoUpdate:true},calls:0,
    getRenderTarget(){return this.target},
    setRenderTarget(t){this.target=t},
    render(scene,view){
      this.calls++
      this.view=view
      assert.equal(this.shadowMap.autoUpdate,false)
      assert.ok(this.target.isWebGLRenderTarget)
      assert.equal(view.layers.test(water.layers),false)
      const bridge=scene.getObjectByName('River crossing')
      assert.ok(bridge.children.length>0)
      assert.ok(bridge.children.every(o=>view.layers.test(o.layers)&&camera.layers.test(o.layers)))
    }
  }
  return {scene,river,renderer,camera,water}
}

test('Seoul bridge reflections clip the submerged pier without clipping its deck in either direction',()=>{
  for(const dir of [1,-1]){
    const {scene,river,renderer,camera,water}=crossing(dir)
    river.reflect(renderer,camera,110,'day')
    const view=renderer.view
    assert.equal(view.position.y,2*water.position.y-camera.position.y)
    const projected=y=>new T.Vector3(0,y,-200*dir).project(view).z
    assert.ok(projected(water.position.y-1)<-1)
    assert.ok(Math.abs(projected(water.position.y)+1)<1e-6)
    assert.ok(Math.abs(projected(21))<1)
    assert.equal(renderer.target,null)
    assert.equal(renderer.shadowMap.autoUpdate,true)
    river.dispose()
    assert.equal(scene.children.length,0)
  }
})

test('the river mirror follows the lens and weather, and clears when the pass is skipped',()=>{
  const {scene,river,renderer,camera,water}=crossing(1)
  const strength=water.material.uniforms.reflection
  const draw=()=>river.reflect(renderer,camera,110,'day')
  draw()
  river.update(110,1,'day')
  assert.equal(strength.value,0)
  draw()
  assert.equal(strength.value,1)
  assert.equal(renderer.calls,1)
  camera.aspect=1
  draw()
  camera.fov=35
  draw()
  scene.fog.density=.00325
  draw()
  assert.equal(renderer.calls,4)
  camera.position.y=water.position.y
  draw()
  assert.equal(strength.value,0)
  assert.equal(renderer.calls,4)
  river.dispose()
})

test('a camera beside the Han sees the channel without a crossing on the active track',async()=>{
  const {gunzipSync}=await import('node:zlib')
  const {setHanWater}=await import('../src/scene/riverside.ts')
  const {hanInView}=await import('../src/scene/rivers.ts')
  const data=gunzipSync(readFileSync('public/data/seoul-han-water.bin'))
  setHanWater(data.buffer.slice(data.byteOffset,data.byteOffset+data.byteLength))
  const camera=new T.PerspectiveCamera(55,16/9,.1,13000)
  camera.position.set(3564,100,2859)
  camera.lookAt(3641,5.7,3091)
  assert.ok(hanInView(camera))
  camera.lookAt(3564,300,2859)
  assert.ok(!hanInView(camera))
  camera.position.set(0,24,-48500)
  camera.lookAt(0,0,-48200)
  assert.ok(!hanInView(camera))
})
