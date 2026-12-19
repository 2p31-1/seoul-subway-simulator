// 옥수·자양의 표지와 포장, 자벌레 벽과 뚝섬한강공원 그림.
import * as T from 'three'
import {Batch} from '../../../src/scene/geometry.ts'
import {Surfaces} from '../../../src/scene/materials.ts'
import {spans} from '../../../src/scene/bridges.ts'
import {cheongdamBridge} from '../../../src/scene/cheongdam.ts'
import {jayangStation} from '../../../src/scene/jayang.ts'
import {oksuPark} from '../../../src/scene/oksu-park.ts'
import {vergeLand} from '../../../src/scene/verge.ts'
import {trip} from '../fixture.mjs'
export default async({capture})=>{
  const kit=new Surfaces(),land={ground:()=>7,railPierClear:()=>false,plantingClear:()=>false,backgroundTowers:{}}
  for(const key of ['Street LEDs','Street lighting','Seoul foliage','cement','column','stone','bed','granite','tile','seoul-pier','sleeper','rail-web','cast-panel'])kit.set(key,new T.MeshBasicMaterial())
  const {course:oksu}=await trip('K3'),{course:c}=await trip('K7')
  vergeLand.set(c,{ground:()=>7,plantingClear:()=>true})
  for(const [i,j] of [[14,11],[13,11]])capture('park '+i,()=>oksuPark(new Batch(oksu,kit),land,i,j))
  capture('bridge',()=>{for(const s of spans(c))cheongdamBridge(new Batch(c,kit),s.a,s.b)})
  const st=c.stations.find(s=>s.stop.code==='728')
  capture('jayang',()=>jayangStation(new Batch(c,kit),st,new Proxy({},{get:()=>'base'}),1.13,11))
}
