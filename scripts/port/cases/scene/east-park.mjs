// 옥수·뚝섬 한강공원, 청담대교와 그 주변 도로. Rust 쪽은 scene/oksu_park.rs의 시험이다.
import * as T from 'three'
import {Batch} from '../../../../src/scene/geometry.ts'
import {spans} from '../../../../src/scene/bridges.ts'
import {cheongdamBridge,cheongdamRoad} from '../../../../src/scene/cheongdam.ts'
import {hanyangRoads} from '../../../../src/scene/hanyang-seoul.ts'
import {oksuPark,oksuPier,oksuRamps} from '../../../../src/scene/oksu-park.ts'
import {oksuRoadLevel,oksuStreetGrade} from '../../../../src/scene/oksu-bank.ts'
import {ttukseomBarrier,ttukseomRampPier,ttukseomRoadLevel,ttukseomRoads} from '../../../../src/scene/ttukseom.ts'
import {vergeLand} from '../../../../src/scene/verge.ts'
import {trip,surfaces} from '../../fixture.mjs'
import {ground,streets} from './roads.mjs'

const towers={}
for(let i=8;i<15;i++)for(let j=10;j<19;j++)towers[i+','+j]=Array.from({length:14},(_,k)=>
  [i*250+(k*71)%250,j*250+(k*113)%250,9+k,7+k%5,k*211,12])
const land={ground,water:()=>false,plantingClear:(x,z,w)=>Math.floor((x-w)/45)%4!==1,
  railPierClear:(x,z,r,paths)=>Math.floor((x+(paths?9:0))/60)%6!==2,backgroundTowers:towers}
/** 가로등 재질은 켜진 채로 둔다. */
async function kitWith(lamps){
  const kit=await surfaces()
  kit.set('Seoul foliage',kit.material('base').clone())
  if(lamps)for(const key of ['Street LEDs','Street lighting'])kit.set(key,new T.MeshBasicMaterial({color:new T.Color(.83,.83,.83)}))
  return kit
}
/** place를 한 번 부르면 Batch의 공용 물체가 그 회전 순서로 남는다. 게임에서는 선로가 먼저 부른다. */
async function settle(c,kit){new Batch(c,kit).box('base',0,0,0,1,1,1);return kit}
const own=['Cheongdam wire mesh','Ttukseom gallery','Cheongdam V lighting','Cheongdam pier lighting','Ttukseom pools','Ttukseom paths','Ttukseom pool entry','Jabeolle cycleway','Oksu paving','Oksu pier guide',
  'Oksu station transfer','Oksu trails -1','Oksu trails 1']
/** 이 모듈이 만든 재질. 그릴 때 밝기를 정하는 것은 한 번 그린 뒤의 값을 본다. */
const made=kit=>own.filter(k=>kit.has(k)).map(k=>{
  const m=kit.material(k)
  if(Object.hasOwn(m,'onBeforeRender'))m.onBeforeRender()
  if(k!=='Oksu paving')return [m,null]
  // 웹은 이 셰이더에 이름을 주지 않는다. 이식 쪽 이름으로 비교한다.
  const copy=kit.material(k,true);copy.customProgramCacheKey=()=>k
  return [m,copy]
})
/** 짧은 행에 뒤쪽 열만 적으면 배열에 빈 자리가 생긴다. */
const row=r=>Array.from({length:17},(_,i)=>Number(r[i]??0))
const cells=[];for(let i=8;i<=21;i++)for(let j=5;j<=18;j++)cells.push([i,j])
const cases={}
for(const route of ['K3','Kc'])for(const lamps of [true,false])cases['park '+route+(lamps?' lit':'')]=async()=>{
  const {course:c,input}=await trip(route),kit=await settle(c,await kitWith(lamps)),draws=[]
  for(const [i,j] of cells){
    const b=new Batch(c,kit)
    oksuPark(b,land,i,j);oksuRamps(b,land,i,j)
    draws.push(b.finish().group)
  }
  return {input:{...input,lamps},output:{draws,made:made(kit)}}
}
for(const route of ['K3','Kc','K7'])cases['pier '+route]=async()=>{
  const {course:c,input}=await trip(route),kit=await settle(c,await kitWith(true)),roads=await streets(),b=new Batch(c,kit),on=[]
  for(const [i,j] of cells)for(const r of roads[i+','+j]??[]){
    const a=oksuRoadLevel(c,r,r[0],r[1]),z=oksuRoadLevel(c,r,r[2],r[3]),g=oksuStreetGrade(c,r,r[0],r[1])
    on.push([a??null,z??null,g??null,oksuPier(b,r,a??ground(r[0],r[1])+9,z??ground(r[2],r[3])+9,land)])
  }
  return {input,output:{on,draws:b.finish().group}}
}
for(const dir of [1,-1])for(const lamps of [true,false])cases['bridge '+(dir>0?'out':'back')+(lamps?' lit':'')]=async()=>{
  const {course:c,input}=await trip('K7',dir>0?0:-1,dir),kit=await kitWith(lamps)
  vergeLand.set(c,{ground,plantingClear:()=>true})
  const draws=spans(c).map(s=>cheongdamBridge(new Batch(c,kit),s.a,s.b))
  return {input:{...input,lamps,spans:spans(c).map(s=>[s.a,s.b])},output:{draws:draws.map(g=>g.group??g),made:made(kit)}}
}
for(const dir of [1,-1])cases['roads '+(dir>0?'out':'back')]=async()=>{
  const {course:c,input}=await trip('K7',dir>0?0:-1,dir),kit=await settle(c,await kitWith(true)),roads=ttukseomRoads(await streets())
  const b=new Batch(c,kit),out=[]
  for(let i=27;i<=34;i++)for(let j=14;j<=21;j++)for(const r of roads[i+','+j]??[]){
    const gaps=[],n=Math.hypot(r[2]-r[0],r[3]-r[1])
    for(const s of [-1,1])ttukseomBarrier(r,s,.3,n-.2,(a,z)=>gaps.push(a,z))
    const top=ground(r[0],r[1])+11
    out.push([row(r),ttukseomRoadLevel(c,r,r[0],r[1])??null,ttukseomRoadLevel(c,r,r[2],r[3])??null,
      cheongdamRoad(c,r,r[0],r[1],top)??null,gaps,ttukseomRampPier(b,r,land,(r[9]+r[10])%3?top:undefined)])
  }
  return {input,output:{rows:out,draws:b.finish().group}}
}
cases.hanyang=async()=>{
  const source=await streets(),roads=hanyangRoads(source),out=[]
  for(let i=16;i<=23;i++)for(let j=0;j<=6;j++)out.push((roads[i+','+j]??[]).map(r=>row(r)))
  return {input:null,output:out}
}
export default cases
