import * as T from 'three'
import {SeoulLand} from '../../../../src/scene/seoul-land.ts'
import {loadHanWater,riverCover} from '../../../../src/scene/riverside.ts'
import {decodeCover} from '../../../../src/seoul/cover.ts'
import {unzip} from '../../../../src/city.ts'
import {random} from '../../../../src/scene/geometry.ts'
import {mountainSection} from '../../../../src/scene/mountain-tunnel.ts'
import {yongsanTracks} from '../../../../src/scene/yongsan-tracks.ts'
import {gyeongwonCutting} from '../../../../src/scene/gyeongwon-yard.ts'
import {seobinggoRoadCut} from '../../../../src/scene/gyeongwon-road.ts'
import {trip} from '../../fixture.mjs'
const json=async name=>JSON.parse(new TextDecoder().decode(await unzip('./data/seoul-'+name+'.bin')))
const order=(a,b)=>a[0]-b[0]||a[1]-b[1]
// 열쇠 i*65536+j를 두 수로 되돌린다.
const rows=nodes=>[...nodes].map(([k,n])=>{const i=Math.round(k/65536);return [i,k-i*65536,n.range,n.x,n.y,n.inside]}).sort(order)
const terrain=(route,from=0,dir=1)=>async()=>{
  await loadHanWater()
  const {course:c,input}=await trip(route,from,dir)
  const land=new SeoulLand(new T.Scene(),c,{keep:t=>t},{floor:()=>-Infinity})
  land.raster=await json('dem');land.yards=await json('yards')
  land.cover=riverCover(c,decodeCover(await unzip('./data/seoul-cover.bin')))
  const nodes=new Map()
  gyeongwonCutting(c,nodes)
  if(c.line.code==='Kc'&&c.stations.some(s=>s.stop.code==='K113'))seobinggoRoadCut(nodes)
  const mountain=[]
  for(let d=-128;d<c.length+128;d+=24)if(mountainSection(c,d))mountain.push(d)
  land.shapeTerrain()
  // 도로 경사 대신 식으로 깎는다. Rust 시험에도 같은 식이 있다.
  land.roadSurface={cut:(x,z,base)=>Math.min(base,30+(x*3+z*5)%41)}
  const rng=random(5),points=[],tiles=[]
  for(let i=0;i<12000;i++){
    const p=c.frame(rng()*c.length),r=i%3?60:900
    const x=p.x+(rng()-.5)*r,z=p.z+(rng()-.5)*r
    points.push(i%2?x:Math.round(x/32)*32,i%2?z:Math.round(z/32)*32)
  }
  // 왕십리 언덕은 2 m 격자라 따로 본다.
  if(c.closedCircuit)for(let i=0;i<3000;i++)points.push(5700+rng()*260,880+rng()*420)
  const seen=new Set(c.closedCircuit?['1,0']:[])
  for(let i=0;seen.size<5&&i<60;i++){const p=c.frame(i/60*c.length);seen.add(Math.floor(p.x/4096)+','+Math.floor(p.z/4096))}
  for(const k of seen)if(land.raster[k])tiles.push(k.split(',').map(Number))
  const each=f=>{const out=[];for(let i=0;i<points.length;i+=2)out.push(f(points[i],points[i+1]));return out}
  const cut=[...land.cut].map(([k,h])=>[...k.split(',').map(Number),h]).sort(order)
  return {input:{...input,mountain:Float64Array.from(mountain),yongsan:!!yongsanTracks(c),nodes:Float64Array.from(rows(nodes).flat()),
    points:Float64Array.from(points),tiles:Float64Array.from(tiles.flat())},
    output:{cut:Float64Array.from(cut.flat()),nodes:Float64Array.from(rows(land.tunnelNodes).flat()),
      base:Float64Array.from(each((x,z)=>land.roadBase(x,z))),ground:Float64Array.from(each((x,z)=>land.ground(x,z))),
      water:each((x,z)=>land.water(x,z)),onTrack:each((x,z)=>onTrack(land,x,z)),clear:each((x,z)=>land.plantingClear(x,z,6)),
      tiles:tiles.map(([i,j])=>land.mesh(i,j).geometry)}}
}
// 경원선 건물 예외는 다른 모듈의 판정이라 뺀다.
const onTrack=(land,x,z)=>SeoulLand.prototype.onTrack.call({c:{line:{code:''}},yards:land.yards},x,z,12,30,x)
export default {
  K1:terrain('K1'),'K1 reverse':terrain('K1',-1,-1),K2:terrain('K2'),K3:terrain('K3'),K4:terrain('K4'),K7:terrain('K7'),K9:terrain('K9'),
  Kc:terrain('Kc'),'Kc reverse':terrain('Kc',-1,-1),Ke:terrain('Ke'),Kf:terrain('Kf')
}
