import fs from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {Batch} from '../../../../src/scene/geometry.ts'
import {spans} from '../../../../src/scene/bridges.ts'
import {metroBridgeRoads,metroDeckLevel,seoulBridge} from '../../../../src/scene/seoul-bridges.ts'
import {trip,surfaces} from '../../fixture.mjs'
// 7호선과 경의중앙선 교량은 cheongdam과 jungang의 사례가 맡는다.
const routes=[['K1',0,1],['K1S',-1,-1],['K2',0,1],['K2',-1,-1],['K3',0,1],['K3',-1,-1],['K4',0,1],['K4',-1,-1],['Kf',0,1]]
const row=r=>[...r.slice(0,5),+!!r[5]]
let streets
export default Object.fromEntries(routes.map(([route,from,dir])=>[route+(dir>0?'+':'-'),async()=>{
  const {course:c,input}=await trip(route,from,dir),kit=await surfaces()
  const bridges=spans(c).map(s=>{const b=new Batch(c,kit);seoulBridge(b,s.a,s.b);return b.group})
  // 교량 앞뒤 칸의 실제 도로. 바뀌지 않는 칸도 확인한다.
  streets??=JSON.parse(gunzipSync(fs.readFileSync(new URL('../../../../public/data/seoul-streets.bin',import.meta.url))))[0]
  const view=metroBridgeRoads(c,streets),keys=new Set()
  for(const s of spans(c))for(let d=s.a-300;d<s.b+300;d+=100){const p=c.frame(d)
    for(const i of [-1,0,1])for(const j of [-1,0,1])keys.add((Math.floor(p.x/250)+i)+','+(Math.floor(p.z/250)+j))}
  const cells=[...keys].filter(k=>view[k]).sort()
  const level=(r,x,z)=>metroDeckLevel(c,r,x,z)??null
  return {input:{...input,cells:cells.map(k=>[k.split(',').map(Number),(streets[k]??[]).map(row)])},output:{bridges,
    roads:cells.map(k=>view[k].map(r=>[row(r),level(r,r[0],r[1]),level(r,r[2],r[3])]))}}
}]))
