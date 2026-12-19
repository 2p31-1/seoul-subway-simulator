// 노선 하나의 실제 지형·도로·측선 위에 심은 나무와 두렁. 가까운 칸은 stream, 먼 숲과 전곡 마을은 skyline으로 만든다.
import {MeshStandardMaterial,Scene} from 'three'
import {SeoulLand,bridgeRoads} from '../../../../src/scene/seoul-land.ts'
import {campusRoads} from '../../../../src/scene/campus.ts'
import {loadHanWater,riverCover} from '../../../../src/scene/riverside.ts'
import {decodeCover} from '../../../../src/seoul/cover.ts'
import {unzip} from '../../../../src/city.ts'
import {Batch} from '../../../../src/scene/geometry.ts'
import {Clearance} from '../../../../src/scene/clearance.ts'
import {jeongokLots} from '../../../../src/scene/farmland.ts'
import {indexStreets} from '../../../../src/scene/street-finish.ts'
import {roadGrade} from '../../../../src/scene/seoul-roads.ts'
import {trip,surfaces} from '../../fixture.mjs'
import {junction} from './seongsu-roads.mjs'
const json=async name=>JSON.parse(new TextDecoder().decode(await unzip('./data/seoul-'+name+'.bin')))
let kit
const line=(route,from=0,dir=1,extra=[])=>async()=>{
  await loadHanWater()
  const {course:c,input}=await trip(route,from,dir)
  kit??=await surfaces()
  if(!kit.has('Seoul foliage'))kit.set('Seoul foliage',new MeshStandardMaterial())
  // 게임에서는 선로가 먼저라 Batch의 공용 물체가 이미 place의 회전 순서(YXZ)다. 0의 부호가 달라진다.
  new Batch(c,kit).box('base',0,0,0,1,1,1)
  const land=new SeoulLand(new Scene(),c,kit,new Clearance(c))
  land.raster=await json('dem');land.yards=await json('yards');land.woodland=await json('woodland')
  land.cover=riverCover(c,decodeCover(await unzip('./data/seoul-cover.bin')))
  const [roads,towers]=await json('streets')
  land.roads=bridgeRoads(c,await campusRoads(roads));land.towers=towers
  land.shapeTerrain()
  land.roadSurface=roadGrade(c,land,land.envelope,land.roads)
  land.hamlet=jeongokLots(land.cover,land.roads)
  // 지형 메시·도로·측선·지도 건물은 다른 시험의 몫이라 만들 것을 비운다. 판정은 실제 자료로 한다.
  const view=Object.create(land)
  for(const name of ['ground','roadBase','water','type','onTrack','plantingClear','railPierClear','backgroundTracks'])view[name]=land[name].bind(land)
  view.raster={};view.roads={};view.yards={};view.towers={}
  const all=[],seen=new Set()
  for(let d=0;d<=c.length;d+=200){
    const p=c.frame(d),u=Math.floor(p.x/250),v=Math.floor(p.z/250)
    for(let i=u-2;i<=u+2;i++)for(let j=v-2;j<=v+2;j++)if(!seen.has(i+','+j)){seen.add(i+','+j);all.push([i,j])}
  }
  const near=[],streets=[],cells=[...extra]
  for(let n=0;n<40;n++)cells.push(all[Math.floor((n+.5)*all.length/40)])
  const done={dispose(){},group:{visible:true}}
  for(const [i,j] of cells){
    const rows=land.roads[i+','+j]??[]
    indexStreets(kit,rows);streets.push(Float64Array.from(rows.flatMap(r=>r.slice(0,5))))
    for(let a=i-2;a<=i+2;a++)for(let b=j-2;b<=j+2;b++)if(a!==i||b!==j)view.streets.set(a+','+b,done)
    view.stream((i+.5)*250,(j+.5)*250,true,i,j)
    near.push(view.bunds.get(i+','+j).group)
    view.streets.clear();view.bunds.clear();view.decks.clear();view.lanes.clear()
    indexStreets(kit,rows,true)
  }
  const spots=route==='K1'?[[7900,-51800]]:[.31,.72].map(f=>{const p=c.frame(f*c.length);return [Math.round(p.x),Math.round(p.z)]})
  const far=spots.map(([x,z])=>{
    const b=new Batch(c,kit,'Skyline')
    view.skyline(b,x,z,()=>{})
    return b.finish().group
  })
  return {input:{...input,roads:await junction(route),cells:Float64Array.from(cells.flat()),streets,spots:Float64Array.from(spots.flat())},output:{near,far}}
}
// PORT_LINES=K5,K6,... 는 평소의 여덟 계통 대신 적은 계통을 양 끝에서 대조한다.
const named=process.env.PORT_LINES?.split(',').flatMap(route=>[[route,line(route)],[route+' back',line(route,-1,-1)]])
export default named?Object.fromEntries(named):{
  K1:line('K1',0,1,[[30,-209],[31,-209],[31,-222]]),K2:line('K2',0,1,[[23,3],[23,4]]),K3:line('K3',0,1,[[9,17],[12,12]]),K4:line('K4'),
  K7:line('K7',0,1,[[30,15],[31,16]]),K9:line('K9'),Kc:line('Kc',0,1,[[10,16]]),Ke:line('Ke',0,1,[[-142,7],[-170,28]])
}
