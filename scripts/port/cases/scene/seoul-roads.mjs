// 실제 도로 칸을 가짜 지형 위에 차례로 지어 포장, 시설, 차로를 비교한다.
import * as T from 'three'
import {RoadTile,roadStops} from '../../../../src/scene/seoul-roads.ts'
import {loadRoadFeatures} from '../../../../src/scene/road-features.ts'
import {Batch} from '../../../../src/scene/geometry.ts'
import {trip,surfaces} from '../../fixture.mjs'
import {streets,land,clearance} from './roads.mjs'
const run=(route,from,dir,u,v)=>async()=>{
  const {course,input}=await trip(route,from,dir),kit=await surfaces(),roads=await streets(),scene=new T.Scene(),tiles=[]
  await loadRoadFeatures()
  // block의 공용 회전 순서는 place가 한 번 돈 뒤의 YXZ다.
  new Batch(course,kit,'준비').box('base',0,0,0,1,1,1)
  for(let i=u-2;i<=u+2;i++)for(let j=v-2;j<=v+2;j++){
    const grove=new Batch(course,kit,'시험'),tile=new RoadTile(grove,roads[i+','+j]??[],land,clearance,scene,roads,[i,j])
    tiles.push({pavement:tile.pavement.group,street:tile.street.group,grove:grove.finish().group,
      traffic:Float64Array.from(tile.traffic.flatMap(l=>[l.x,l.z,l.a,l.b,l.length,l.dx,l.dz,l.q,l.sign,l.speed,l.spacing,l.phase,+l.bus,l.lane,l.offset,l.stop??NaN,
        l.crossing?.x??NaN,l.crossing?.axis??NaN,l.entry,l.exit]))})
  }
  return {input:{...input,u,v},output:tiles}
}
export default {
  center:run('K5',0,1,6,-3),busy:run('K1',0,1,14,-25),yongsan:run('K4',0,1,-3,14),noryangjin:run('K1',-1,-1,-13,23),
  seongsu:run('K2',0,1,25,9),country:run('Kf',0,1,60,-50),gyeyang:run('Ke',0,1,-85,-3),
  stops:async()=>{
    const roads=await streets(),cells=[[6,-3],[14,-25],[-13,23],[25,9],[17,30],[0,0]]
    return {input:cells,output:cells.map(([i,j])=>[...roadStops(roads[i+','+j]??[],roads).entries()].flatMap(([r,l])=>l.map(b=>[r[0],r[1],b.stop.id,b.sign,b.t,b.span])))}
  }}
