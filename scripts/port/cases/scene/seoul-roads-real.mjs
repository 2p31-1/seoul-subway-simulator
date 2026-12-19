// 노선마다 자기 도로망, 실제 지형, 실제 열차 여유로 도로 칸을 짓는다.
// 지형과 여유는 다른 모듈이므로 웹이 물은 자리의 답을 함께 넘긴다.
import * as T from 'three'
import {RoadTile} from '../../../../src/scene/seoul-roads.ts'
import {roadGrade} from '../../../../src/scene/road-grade.ts'
import {loadRoadFeatures} from '../../../../src/scene/road-features.ts'
import {SeoulLand,bridgeRoads} from '../../../../src/scene/seoul-land.ts'
import {Clearance} from '../../../../src/scene/clearance.ts'
import {campusRoads} from '../../../../src/scene/campus.ts'
import {loadSeoulTrees} from '../../../../src/scene/seoul-facades.ts'
import {loadHanWater,riverCover} from '../../../../src/scene/riverside.ts'
import {decodeCover} from '../../../../src/seoul/cover.ts'
import {unzip} from '../../../../src/city.ts'
import {Batch} from '../../../../src/scene/geometry.ts'
import {trip,surfaces} from '../../fixture.mjs'
import {updateStreetWalkers} from '../../../../src/scene/street-walkers.ts'
import {streets} from './roads.mjs'
const json=async name=>JSON.parse(new TextDecoder().decode(await unzip('./data/seoul-'+name+'.bin')))
const bits=new Float64Array(8),words=new Uint32Array(bits.buffer)
function record(o,name,width){
  const real=o[name].bind(o),seen=new Map(),rows=[]
  o[name]=(...a)=>{
    while(a.length<width)a.push(0)
    for(let i=0;i<width;i++)bits[i]=Number(a[i])+0
    const k=String.fromCharCode(...new Uint16Array(words.buffer,0,width*4))
    if(!seen.has(k)){const v=real(...a);seen.set(k,v);for(let i=0;i<width;i++)rows.push(Number(a[i]));rows.push(Number(v))}
    return seen.get(k)
  }
  return ()=>({width:width+1,values:Float64Array.from(rows)})
}
const run=(route,at,off=0,dir=1)=>async()=>{
  await loadHanWater();await loadRoadFeatures()
  const {course:c,input}=await trip(route,0,dir),kit=await surfaces(),scene=new T.Scene()
  await loadSeoulTrees(kit)
  const clearance=new Clearance(c),land=new SeoulLand(scene,c,kit,clearance)
  land.raster=await json('dem');land.yards=await json('yards')
  land.cover=riverCover(c,decodeCover(await unzip('./data/seoul-cover.bin')))
  const roads=land.roads=bridgeRoads(c,await campusRoads(await streets()))
  land.shapeTerrain()
  const take=[['ground',2],['roadBase',2],['water',2],['onTrack',5],['plantingClear',3],['railPierClear',4]].map(([n,w])=>[n,record(land,n,w)])
  take.push(['floor',record(clearance,'floor',5)])
  land.roadSurface=roadGrade(c,land,clearance,roads)
  new Batch(c,kit,'준비').box('base',0,0,0,1,1,1)
  const stop=c.stations.find(s=>s.stop.name===at)
  if(!stop)throw Error('역 없음 '+at)
  const p=c.frame(stop.d+off),u=Math.floor(p.x/250),v=Math.floor(p.z/250),tiles=[]
  for(let i=u-2;i<=u+2;i++)for(let j=v-2;j<=v+2;j++){
    const grove=new Batch(c,kit,'시험'),tile=new RoadTile(grove,roads[i+','+j]??[],land,clearance,scene,roads,[i,j])
    tiles.push({pavement:tile.pavement.group,street:tile.street.group,grove:grove.finish().group,
      traffic:Float64Array.from(tile.traffic.flatMap(l=>[l.x,l.z,l.a,l.b,l.length,l.dx,l.dz,l.q,l.sign,l.speed,l.spacing,l.phase,+l.bus,l.lane,l.offset,l.stop??NaN,
        l.crossing?.x??NaN,l.crossing?.axis??NaN,l.entry,l.exit]))})
  }
  // 낮과 출근 시각에 역 근처를 걷는 사람.
  const people=[[3,12.5*3600],[47.3,8.2*3600]].map(([time,clock])=>{
    updateStreetWalkers(kit,scene,new T.Vector3(p.x,p.y+3,p.z),time,clock,true,false)
    const m=scene.getObjectByName('Seoul sidewalk walkers'),count=m?.visible?m.count:0
    return Float32Array.from({length:count*15},(_,i)=>{
      const j=i%15,n=Math.floor(i/15)
      return j<12?m.instanceMatrix.array[n*16+Math.floor(j/3)*4+j%3]:m.instanceColor.array[n*3+j-12]
    })
  })
  return {input:{...input,u,v,eye:[p.x,p.y+3,p.z],...Object.fromEntries(take.map(([n,f])=>[n,f()]))},output:{tiles,people}}
}
export default {
  oksu:run('K3','옥수'),jamsil:run('K2','잠실나루'),hanyang:run('K2','한양대'),ttukseom:run('K7','자양'),
  hannam:run('Kc','한남'),'oksu kc':run('Kc','옥수'),yeongdeungpo:run('K1','영등포',500),ichon:run('K4','이촌',0,-1),
  cheongna:run('Ke','영종',-2500),gaehwa:run('K9','개화'),maseok:run('Kf','마석',1500)}
