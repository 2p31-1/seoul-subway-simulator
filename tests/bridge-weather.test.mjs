import assert from 'node:assert/strict'
import {test} from 'node:test'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {cheongdamRoofEnd,spans} from '../src/scene/bridges.ts'
import {yeongjongSpan} from '../src/scene/yeongjong.ts'
import {WeatherEffects} from '../src/scene/weather.ts'

function sample(t,code,dir){
  const {plan,tracks}=departure(db,code,dir===1?0:db[code].stops.length-1,dir)
  const course=new Course(plan.line,dir,tracks)
  const scene=new T.Scene(),ballast=new T.MeshStandardMaterial()
  const effects=new WeatherEffects(scene,{has:key=>key==='ballast',material:()=>ballast})
  t.after(()=>{effects.dispose();ballast.dispose()})
  function at(eyeDistance,weather='rain'){
    const {x,y,z}=course.frame(eyeDistance),camera=new T.PerspectiveCamera()
    camera.position.set(x,y+2,z)
    effects.update({
      camera,mode:'cab',day:'day',weather,station:0,outside:1,eyeDistance,
      ambient:new T.HemisphereLight(),direct:new T.DirectionalLight(),fog:new T.FogExp2(),
      sim:{course,speed:15,elapsed:2,doors:0},
      train:{cars:[new T.Group()],width:3,length:20,height:4,floor:1.1}
    })
    const particles=scene.getObjectByName('Precipitation')
    assert.equal(particles.visible,true,'rain or snow remains outside the roof')
    const u=particles.material.uniforms
    const shader={uniforms:{},fragmentShader:'#include <normal_fragment_maps>'}
    ballast.onBeforeCompile(shader)
    for(const key of ['deck','carriageway','deckPlane'])assert.equal(shader.uniforms[key],u[key])
    return {deck:u.deck.value,road:u.carriageway.value,height:u.deckPlane.value.x-y,
      glass:scene.getObjectByName('Window rain').visible}
  }
  return {course,at}
}

for(const dir of [1,-1]){
  test('Cheongdam shelters both tracks but leaves the south curve open, direction '+dir,t=>{
    const {course,at}=sample(t,'K7',dir)
    const [span]=spans(course),end=cheongdamRoofEnd(course,span)
    const {deck,road,height}=at(span.mid,'snow')
    assert.ok(height>6.84&&height<7.21)
    assert.equal(deck.z,-1.93)
    assert.equal(deck.w,5.6)
    assert.equal(road.w,11.7)
    assert.ok((road.z-deck.z)*dir>3)
    assert.equal(at(span.mid).glass,false)
    const edge=at(end-dir*4)
    assert.equal(edge.glass,false)
    assert.equal(dir===1?edge.deck.y:edge.deck.x,dir*4)
    const open=at(end+dir*12)
    assert.equal(open.glass,true)
    assert.equal(dir===1?open.deck.y:open.deck.x,-dir*12)
  })

  test('Yeongjong upper deck and island ramp independently shelter the railway, direction '+dir,t=>{
    const {course,at}=sample(t,'Ke',dir)
    const {start}=yeongjongSpan(course)
    const {deck,height,glass}=at(start+dir*640)
    assert.equal(glass,false)
    assert.equal(deck.w,16.4)
    assert.ok(height>7.28&&height<9.28)
    assert.equal(at(start+dir*3840).glass,true)
    const crossing=at(start+dir*4000)
    assert.ok(Math.abs(crossing.deck.z)>crossing.deck.w)
    assert.ok(Math.abs(crossing.road.z)<crossing.road.w)
    assert.equal(crossing.glass,false)
    assert.equal(at(start+dir*4200).glass,true)
    const inland=at(spans(course).find(s=>s.b-s.a<3000).mid)
    assert.equal(inland.deck.w,0)
    assert.equal(inland.road.w,0)
    assert.equal(inland.glass,true)
  })
}
