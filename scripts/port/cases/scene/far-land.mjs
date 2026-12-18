import * as T from 'three'
import {FarLand} from '../../../../src/scene/far-land.ts'
import {loadHanWater,riverCover} from '../../../../src/scene/riverside.ts'
import {decodeCover} from '../../../../src/seoul/cover.ts'
import {unzip} from '../../../../src/city.ts'
import {trip} from '../../fixture.mjs'
// 가까운 지형 대신 식으로 된 지면을 쓴다. Rust 시험에도 같은 식이 있다.
const land={ground:(x,z)=>x*.013-z*.007+((x*7+z*3)%97)*.21}
const tiles=(route,x,z)=>async()=>{
  await loadHanWater()
  const {course,input}=await trip(route),scene=new T.Scene()
  const raster=JSON.parse(new TextDecoder().decode(await unzip('./data/seoul-dem.bin')))
  const cover=riverCover(course,decodeCover(await unzip('./data/seoul-cover.bin')))
  const near={has:k=>{const [i,j]=k.split(',').map(Number);return (i+j)%5===0}}
  const far=new FarLand(scene,course,land,raster,cover,near)
  await far.load();far.update(x,z,'day',true)
  return {input:{...input,x,z},output:scene.children.map(m=>({tile:m.name.split('land ')[1],geometry:m.geometry}))}
}
export default {
  centre:tiles('K1',0,0),ttukseom:tiles('K7',5000,4000),yeongjong:tiles('Ke',-33000,2000),'yeongjong K1':tiles('K1',-33000,2000),
  incheon:tiles('K1',-12000,9000),north:tiles('K1',7000,-30000),east:tiles('Kc',30000,2000)
}
