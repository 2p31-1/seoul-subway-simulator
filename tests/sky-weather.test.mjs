import assert from 'node:assert/strict'
import {test} from 'node:test'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import * as T from 'three'
import {WeatherEffects,weatherOpening} from '../src/scene/weather.ts'
import {powerSag} from '../src/scene/powerlines.ts'

test('weather field stops at the next portal, in either travel direction',()=>{
  const tunnel={tunnel:d=>d<10||d>42}
  assert.deepEqual(weatherOpening(tunnel,20),[-11,23])
  assert.deepEqual(weatherOpening(tunnel,8),[0,0])
  assert.deepEqual(weatherOpening({tunnel:()=>false},150),[-40,40])
})

test('weather updates mask roofs and cars, then disappear inside tunnels and when cleared',()=>{
  const scene=new T.Scene(),weather=new WeatherEffects(scene)
  const cars=[new T.Group(),new T.Group()]
  cars[1].position.set(0,0,20)
  const course={
    tunnel:d=>d<10,
    frame:d=>({x:0,y:14,z:-d,dx:0,dz:-1}),
    nearest:()=>({d:140,half:104,width:5.6})
  }
  const frame={
    camera:new T.PerspectiveCamera(),train:{cars,width:3.12,length:20,height:4,floor:1.1},
    sim:{course,elapsed:42,speed:18,doors:0},eyeDistance:253,station:0,
    ambient:new T.HemisphereLight(),direct:new T.DirectionalLight(),fog:new T.FogExp2(),
    weather:'rain',day:'day',outside:1,mode:'cab'
  }
  weather.update(frame)
  const field=scene.getObjectByName('Precipitation')
  const glass=scene.getObjectByName('Window rain')
  assert.ok(glass.visible&&field.visible)
  assert.equal(field.material.uniforms.carCount.value,2)
  assert.ok(field.material.uniforms.halfCoach.value.y>1.56)
  assert.deepEqual(field.material.uniforms.platform.value.toArray(),[-217,-9,8.6])
  weather.update({...frame,station:1,eyeDistance:140})
  assert.equal(glass.visible,false)
  weather.update({...frame,weather:'snow'})
  assert.equal(field.material.uniforms.snow.value,1)
  assert.equal(glass.visible,false)
  weather.update({...frame,weather:'fog'})
  assert.equal(field.visible,false)
  assert.ok(scene.getObjectByName('Weather sky').visible)
  for(const change of [{weather:'clear'},{eyeDistance:3},{outside:0}]){
    weather.update({...frame,...change})
    assert.ok(scene.children.every(o=>!o.visible))
  }
  weather.dispose()
  assert.equal(scene.children.length,0)
})

test('all streamed wire spans have distinct valid endpoints',()=>{
  const data=readFileSync(new URL('../public/data/seoul-power.bin',import.meta.url))
  const [nodes,spans]=JSON.parse(gunzipSync(data))
  assert.ok(nodes.some(n=>n[3]===0))
  assert.ok(nodes.some(n=>n[3]>=2))
  for(const [i,j] of spans){
    assert.ok(i!==j&&nodes[i]&&nodes[j])
    const [x,z,,a,h]=nodes[i],[u,v,,b,k]=nodes[j]
    const sag=powerSag(Math.hypot(u-x,v-z),a>=2&&b>=2)
    assert.ok(sag>0&&sag<Math.min(h,k)*.1)
  }
})
