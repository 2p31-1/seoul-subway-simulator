// 도시 스트리밍: 자세한 칸, 지평선, 원경 건물과 탑의 선택. 건물과 도로는 실제 자료, 땅은 시험용 식이다.
// Rust 쪽은 scene/cityscape.rs의 시험이다.
import * as T from 'three'
import {gunzipSync} from 'node:zlib'
import {Batch} from '../../../../src/scene/geometry.ts'
import {Clearance} from '../../../../src/scene/clearance.ts'
import {FarBridges} from '../../../../src/scene/far-bridges.ts'
import {SeoulLand} from '../../../../src/scene/seoul-land.ts'
import {Skyline} from '../../../../src/scene/cityscape.ts'
import {corrected} from '../../../../src/scene/road-grade.ts'
import {indexStreets} from '../../../../src/scene/street-finish.ts'
import {loadShopMap} from '../../../../src/scene/shop-map.ts'
import {prefs} from '../../../../src/ui.ts'
import {trip,surfaces} from '../../fixture.mjs'
import {clearance,ground,land,merged} from './buildings.mjs'

const [roads,towers]=JSON.parse(gunzipSync(Buffer.from(await (await fetch('./data/seoul-streets.bin')).arrayBuffer())))
const near=(x,z)=>Object.values(towers).flat().filter(r=>Math.hypot(r[0]-x,r[1]-z)<1500)
// 웹은 건물보다 먼저 둘레의 도로 칸 25개를 깐다. 건물과 나무는 그 도로만 피한다.
function lay(x,z){
  const u=Math.floor(x/250),v=Math.floor(z/250),next=new Map()
  for(let i=u-2;i<=u+2;i++)for(let j=v-2;j<=v+2;j++)next.set(i+','+j,this.laid?.get(i+','+j)??corrected(roads[i+','+j]??[]))
  for(const [k,rows] of next)if(!this.laid?.has(k))indexStreets(this.kit,rows)
  for(const [k,rows] of this.laid??[])if(!next.has(k))indexStreets(this.kit,rows,true)
  this.laid=next
}
// 지형 모듈은 따로 대조한다. 여기서는 도시가 묻는 것만 답한다.
Object.assign(SeoulLand.prototype,{ground,water:land.water,onTrack:land.onTrack,plantingClear:land.plantingClear,roadBase:(x,z)=>ground(x,z)-1,load:async()=>{},update:lay,
  skyline(b,x,z,tower){b.block('steel',x,1,z,2,3,4,0x123456,.5);near(x,z).forEach(tower)}})
for(const [k,v] of [['buildingRoads',roads],['backgroundTowers',towers]])Object.defineProperty(SeoulLand.prototype,k,{get:()=>v})
Clearance.prototype.floor=clearance.floor
FarBridges.prototype.update=()=>{}

const look=(route,mode,eyes,low=false)=>async()=>{
  const {course,input}=await trip(route),kit=await surfaces(),scene=new T.Scene()
  await loadShopMap()
  new Batch(course,kit).box('base',0,0,0,1,1,1)
  Object.assign(prefs,{weather:'clear',quality:low?'low':'high',roads:true,cars:true,terrain:true})
  const city=new Skyline(scene,kit,course);await city.load();city.land.traffic=land.traffic
  const output=[]
  for(const [x,z] of eyes){
    city.update(0,mode,0,{x,y:40,z})
    const named=n=>scene.children.find(o=>o.name===n),far=named('Seoul distant buildings'),icons=named('Seoul landmarks')
    const rows=[]
    for(let i=0;i<far.count;i++){
      const m=far.instanceMatrix.array.subarray(i*16,i*16+16),c=far.instanceColor.array.subarray(i*3,i*3+3)
      rows.push([m[0],m[1],m[2],m[4],m[5],m[6],m[8],m[9],m[10],m[12],m[13],m[14],...c])
    }
    output.push({
      tiles:Object.fromEntries([...city.built].filter(([,b])=>b.group.children.length).sort(([a],[b])=>a<b?-1:1).map(([k,b])=>[k,merged(b.group)])),
      horizon:merged(city.horizon.group),roads:merged(city.farRoads.group),parked:merged(city.parked.group),
      distant:Float32Array.from(rows.flat()),icons:icons?.visible?icons.geometry.drawRange.count:0,
      roofs:Array.from({length:400},(_,i)=>city.roof(x+(i%20-10)*37,z+(Math.floor(i/20)-10)*41))
    })
  }
  return {input:{...input,mode,eyes,low},output}
}
export default {
  // 당산역 출구와 승강기 탑, 보행교, 역 앞 건물
  dangsan:look('K2','day',[[-6656,3456]]),
  ichon:look('Kc','dusk',[[-1700,4600],[-1500,4650]]),
  campus:look('K2','day',[[5790,1100]],true),
  river:look('K9','night',[[-3900,4700]])
}
