import {arakawa,hanWater,loadHanWater,riverBed,riverCover,riverSurface,seoulWater,shoreCover,tidalGrove,waterLevel} from '../../../../src/scene/riverside.ts'
import {decodeCover} from '../../../../src/seoul/cover.ts'
import {unzip} from '../../../../src/city.ts'
import * as T from 'three'
import {random} from '../../../../src/scene/geometry.ts'
import {trip} from '../../fixture.mjs'
// 한강 전체, 뚝섬 둔치, 장암의 중랑천, 영종대교의 갯골.
const areas=[[-16000,18000,-7000,7500],[6900,8500,3500,4500],[5700,7000,-16500,-11600],[-35800,-33300,1300,3200]]
const bed=route=>async()=>{
  await loadHanWater()
  const {course,input}=await trip(route),rng=random(7),points=[],bed=[],surface=[],wet=[],grove=[]
  // 물가의 값은 32 m 지형 격자와 그 사이에서 모두 읽는다.
  const add=(x,z)=>{
    const h=rng()*40-5
    points.push(x,z,h);bed.push(riverBed(course,x,z,h));surface.push(riverSurface(x,z));wet.push(hanWater(x,z));grove.push(tidalGrove(x,z,3))
  }
  for(const [x0,x1,z0,z1] of areas)for(let i=0;i<6000;i++){
    add(x0+rng()*(x1-x0),z0+rng()*(z1-z0))
    add(Math.round((x0+rng()*(x1-x0))/32)*32,Math.round((z0+rng()*(z1-z0))/32)*32)
  }
  return {input:{...input,points:Float64Array.from(points)},output:{bed:Float64Array.from(bed),surface:Float64Array.from(surface),wet,grove}}
}
const level=route=>async()=>{
  const {course,input}=await trip(route),water=course.track.water??[]
  return {input,output:water.map(([a,b])=>waterLevel(course,a,b))}
}
const water=stream=>async()=>{
  await loadHanWater()
  const mesh=seoulWater(stream,new T.ShaderMaterial())
  mesh.geometry.translate(0,mesh.position.y,0)
  return {input:{stream},output:mesh.geometry}
}
export default {
  'bed K1':bed('K1'),'bed Ke':bed('Ke'),
  ...Object.fromEntries(['K2','K7','Kc','Ke','Kf'].map(k=>['level '+k,level(k)])),
  'water han':water(false),'water jangam':water(true),
  cover:async()=>{
    await loadHanWater()
    const raw=decodeCover(await unzip('./data/seoul-cover.bin')),cover=riverCover({line:{code:''}},raw),shore=shoreCover(cover)
    const changed=tiles=>Object.fromEntries(Object.keys(raw).filter(k=>tiles[k]!==raw[k]).sort().map(k=>[k,tiles[k]]))
    return {input:{},output:{cover:changed(cover),shore:changed(shore)}}
  }
}
