// 노선 하나의 지형을 실제 도로 경사와 함께 만들어 지면·여유 판정·측선·원경 교량 상판을 비교한다.
import * as T from 'three'
import {SeoulLand,bridgeRoads} from '../../../../src/scene/seoul-land.ts'
import {campusRoads} from '../../../../src/scene/campus.ts'
import {loadHanWater,riverCover} from '../../../../src/scene/riverside.ts'
import {decodeCover} from '../../../../src/seoul/cover.ts'
import {unzip} from '../../../../src/city.ts'
import {Batch,random} from '../../../../src/scene/geometry.ts'
import {Clearance} from '../../../../src/scene/clearance.ts'
import {roadGrade} from '../../../../src/scene/seoul-roads.ts'
import {prefs} from '../../../../src/ui.ts'
import {trip,surfaces} from '../../fixture.mjs'
import {course as service} from './west.mjs'
import {vergeLand} from '../../../../src/scene/verge.ts'
import {drawJoins,joinAxes,joinOpenings,joinsBetween} from '../../../../src/scene/yard-joins.ts'
import {turnoutsBetween} from '../../../../src/seoul/turnouts.ts'
import {junction} from './seongsu-roads.mjs'
const json=async name=>JSON.parse(new TextDecoder().decode(await unzip('./data/seoul-'+name+'.bin')))
let kit
// 지도의 측선이 본선으로 이어지는 연결선. 앞의 열 곳은 모형까지 견준다.
const connect=(c,land)=>{
  vergeLand.set(c,land)
  const joins=[]
  for(let d=0;d<c.length;d+=600)for(const j of joinsBetween(c,d,d+600))if(j.points[0][0]>=d||!d)joins.push(j)
  return {turnouts:Float64Array.from(turnoutsBetween(c,0,c.length).flatMap(t=>[t.toe,t.frog,t.side,t.turn,t.number])),
    joins:joins.map(j=>[...j.points.flat(),...j.rise,j.side,+j.merges]),axes:joins.map(j=>joinAxes(c,j.points[1][0])),
    openings:joins.map(j=>joinOpenings(c,j.points[0][0]-5,j.points[0][0]+55,j.side)),
    laid:joins.slice(0,10).map(j=>{const b=new Batch(c,kit,''),d=j.points[0][0];drawJoins(b,d-5,d+55);return b.finish().group})}
}
const booked=(...a)=>{const {c,input}=service(...a);return {course:c,input}}
const line=(route,from=0,dir=1,type)=>async()=>{
  await loadHanWater()
  const {course:c,input}=type?booked(route,dir,type):await trip(route,from,dir)
  kit??=await surfaces()
  const scene=new T.Scene(),land=new SeoulLand(scene,c,kit,new Clearance(c))
  land.raster=await json('dem');land.yards=await json('yards')
  land.cover=riverCover(c,decodeCover(await unzip('./data/seoul-cover.bin')))
  const [roads,towers]=await json('streets')
  land.roads=bridgeRoads(c,await campusRoads(roads));land.towers=towers
  land.shapeTerrain()
  land.roadSurface=roadGrade(c,land,land.envelope,land.roads)
  const rng=random(11),points=[],seen=new Set(),yards=[],drawn=[],decks=[]
  for(let i=0;i<6000;i++){
    const p=c.frame(rng()*c.length),r=i%3?90:700
    points.push(p.x+(rng()-.5)*r,p.z+(rng()-.5)*r)
  }
  for(let d=0;d<=c.length;d+=200){
    const p=c.frame(d),u=Math.floor(p.x/250),v=Math.floor(p.z/250)
    for(let i=u-2;i<=u+2;i++)for(let j=v-2;j<=v+2;j++){
      const k=i+','+j
      if(seen.has(k)||!land.yards[k])continue
      seen.add(k);yards.push([i,j])
    }
  }
  for(let n=0;n<16&&n<yards.length;n++)drawn.push(yards[Math.floor(n*yards.length/16)])
  for(let n=0;n<8;n++){const p=c.frame((n+.5)/8*c.length);decks.push([Math.floor(p.x/250),Math.floor(p.z/250)])}
  const each=f=>{const out=[];for(let i=0;i<points.length;i+=2)out.push(f(points[i],points[i+1]));return out}
  const quality=prefs.quality
  const spans=decks.map(([u,v],n)=>{
    prefs.quality=n%2?'low':'high'
    land.bridgeSpans(u,v)
    const group=land.spans.group
    scene.remove(group)
    return group
  })
  prefs.quality=quality
  return {input:{...input,roads:await junction(route),points:Float64Array.from(points),yards:Float64Array.from(yards.flat()),
      drawn:Float64Array.from(drawn.flat()),decks:Float64Array.from(decks.flat())},
    output:{ground:Float64Array.from(each((x,z)=>land.ground(x,z))),clear:each((x,z)=>land.plantingClear(x,z,6)),
      pier:each((x,z)=>land.railPierClear(x,z,1.3,true)),onTrack:each((x,z)=>land.onTrack(x,z,12,30,x)),
      tracks:Float64Array.from(yards.flatMap(([i,j])=>[...land.backgroundTracks(i,j)].flatMap(t=>[t.x,t.z,t.u,t.v,t.y,t.h]))),
      drawn:drawn.map(([i,j])=>{
        const b=new Batch(c,kit,'Street')
        for(const row of land.yards[i+','+j])land.sidetrack(b,row)
        return b.finish().group
      }),decks:spans,...connect(c,land)}}
}
export default {
  K1:line('K1'),'K1S express':line('K1S',0,1,'서울 급행'),'K1 reverse':line('K1',-1,-1),K2:line('K2'),K3:line('K3'),K4:line('K4'),K7:line('K7'),K9:line('K9'),
  Kc:line('Kc'),'Kc reverse':line('Kc',-1,-1),Kd:line('Kd'),'Kd reverse':line('Kd',-1,-1),K1D:line('K1D'),Ke:line('Ke'),Kf:line('Kf'),K8:line('K8'),Ki:line('Ki')
}
