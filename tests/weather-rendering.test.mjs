import assert from 'node:assert/strict'
import {test} from 'node:test'
import * as T from 'three'
import {WeatherEffects} from '../src/scene/weather.ts'

function lighting(weather,changes={}){
  const scene=new T.Scene(),effects=new WeatherEffects(scene)
  const course={
    tunnel:d=>d<0,
    frame:d=>({x:0,y:0,z:-d,dx:0,dz:-1}),
    nearest:()=>({d:0,half:90})
  }
  const frame={
    camera:new T.PerspectiveCamera(),mode:'cab',day:'day',weather,station:0,outside:1,
    ambient:new T.HemisphereLight(),direct:new T.DirectionalLight(),
    fog:new T.FogExp2(0x91b2ca,.00073),eyeDistance:300,
    sim:{course,speed:15,elapsed:2,doors:0},
    train:{cars:[new T.Group()],width:3,length:20,height:4,floor:1.1},
    ...changes
  }
  effects.update(frame)
  const result={
    sky:scene.backgroundIntensity,ambient:frame.ambient.intensity,sun:frame.direct.intensity,
    fog:frame.fog.density,horizon:frame.fog.color,
    visible:scene.children.filter(o=>o.visible).map(o=>o.name)
  }
  effects.dispose()
  return result
}

test('clear daylight builds up outside the portal without lifting night or tunnel illumination',()=>{
  const tunnel=lighting('clear',{eyeDistance:-12,outside:.2})
  const open=lighting('clear'),portal=lighting('clear',{outside:.75})
  for(const day of ['night','dusk'])assert.deepEqual(lighting('clear',{day}),tunnel)
  for(const key of ['sky','ambient','sun']){
    assert.equal(tunnel[key],1)
    assert.ok(tunnel[key]<portal[key]&&portal[key]<open[key])
  }
  assert.ok(open.horizon.r>tunnel.horizon.r)
  assert.ok(open.horizon.b>open.horizon.r)
  assert.deepEqual(open.visible,[])
})

test('overcast skies reduce direct sunlight and keep the track clearer in rain than snow',()=>{
  const clear=lighting('clear'),cloud=lighting('cloudy'),rain=lighting('rain'),snow=lighting('snow')
  assert.ok(clear.sun>cloud.sun&&cloud.sun>snow.sun&&snow.sun>rain.sun)
  assert.ok(clear.fog<cloud.fog&&cloud.fog<rain.fog&&rain.fog<snow.fog&&snow.fog<lighting('fog').fog)
  assert.ok(snow.horizon.r>rain.horizon.r)
  for(const weather of ['rain','snow']){
    assert.deepEqual(lighting(weather,{eyeDistance:-1}),lighting('clear',{eyeDistance:-1}))
  }
})
