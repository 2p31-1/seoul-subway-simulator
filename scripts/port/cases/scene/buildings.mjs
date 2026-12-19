// 건물 외벽, 랜드마크, 원경 탑, 도로 간섭 정리. Rust 쪽은 scene/seoul_facades.rs의 시험이다.
import * as T from 'three'
import {gunzipSync} from 'node:zlib'
import {Batch,random} from '../../../../src/scene/geometry.ts'
import {fitBuilding,insideBuilding} from '../../../../src/scene/building-clearance.ts'
import {SeoulBlocks,loadSeoulTrees,seoulBuildingHeight,seoulFacade} from '../../../../src/scene/seoul-facades.ts'
import {SeoulIcons,seoulIcon} from '../../../../src/scene/seoul-icons.ts'
import {dragonCity,ichonEstate,noryangjinMarket,onHorizon,towerType,yeoncheonForm} from '../../../../src/scene/seoul-landmarks.ts'
import {loadShopMap} from '../../../../src/scene/shop-map.ts'
import {indexStreets} from '../../../../src/scene/street-finish.ts'
import {trip,surfaces} from '../../fixture.mjs'
import {draws} from '../../encode.mjs'

const read=async name=>JSON.parse(gunzipSync(Buffer.from(await (await fetch('./data/'+name+'.bin')).arrayBuffer())))
const all=[...await read('seoul-buildings'),...await read('seoul-infill')]
const known=b=>dragonCity(b[0],b[1])||towerType(b[0],b[1])||ichonEstate(b[0],b[1])!==undefined||yeoncheonForm(b)
const special=all.filter(known)
const sample=all.filter((b,i)=>i%151===0||b[9]&&i%67===0||b[6]===1&&b[8]&&i%71===0)
export const ground=(x,z)=>20+8*Math.sin(x*.011)+6*Math.cos(z*.017)
const odd=(x,z)=>(Math.floor(x)^Math.floor(z))&15
export const land={ground,onTrack:(x,z)=>odd(x,z)===3,water:(x,z)=>odd(x,z)===7,
  traffic:{park(b,x,y,z,yaw,c,suv){b.block('paint',x,y,z,suv?2:1,1,4,c,yaw)}}}
export const clearance={floor:(x,z)=>(odd(x,z)&7)===5?60:-Infinity}

/** 같은 도형과 재질은 이식에서 한 번에 그린다. 묶음을 합치고 인스턴스를 정렬해 순서에 기대지 않는다. */
export function merged(group){
  const list=new Map()
  for(const d of draws(group)){
    const g=d.geometry
    // 투명도가 있는 정점색은 이식의 기본 정점에 들어가지 않아 따로 둔다.
    if(g.color?.length*3===g.position.length*4){g.extra={...g.extra,color:g.color};g.color=null}
    const key=[d.material,g.position.length,g.index.length].join(' ')
    const entry=list.get(key)??{geometry:g,material:d.material,cast:d.cast,receive:d.receive,layers:d.layers,rows:[]}
    list.set(key,entry)
    if(d.instances)for(let i=0;i<d.instances.length;i+=15)entry.rows.push([...d.instances.subarray(i,i+15)])
  }
  return [...list].sort(([a],[b])=>a<b?-1:a>b?1:0).map(([,e])=>{
    e.rows.sort((a,b)=>{for(let i=0;i<15;i++)if(a[i]!==b[i])return a[i]-b[i];return 0})
    return {...e,rows:Float32Array.from(e.rows.flat())}
  })
}
async function prepare(route,mode,rows){
  const {course,input}=await trip(route),kit=await surfaces()
  await loadSeoulTrees(kit);await loadShopMap()
  // 공용 도우미의 회전 순서는 첫 place 호출에서 정해진다. 실제 장면은 선로를 먼저 만든다.
  new Batch(course,kit).box('base',0,0,0,1,1,1)
  const streets=rows.filter((_,i)=>i%2===0).map(b=>[b[0]-60,b[1]+b[3]/2+6.5,b[0]+60,b[1]+b[3]/2+6.5,5])
  indexStreets(kit,streets)
  return {course,kit,input:{...input,mode,rows,streets},blocks:()=>new SeoulBlocks(course,kit,'시험')}
}
const tile=(route,mode,from)=>async()=>{
  const rows=sample.slice(from,from+420),{input,blocks}=await prepare(route,mode,rows),b=blocks()
  for(const [i,r] of rows.entries()){
    const y=ground(r[0],r[1])
    if(i%4===3)b.building(r,y,mode)
    else{b.building(r,y,mode,land,i%7===0?y-3:-Infinity);b.courtyard(r,land,clearance)}
  }
  return {input,output:merged(b.finish().group)}
}
const marks=mode=>async()=>{
  const rows=[...special,[-1868,4557,30,30,0,20]],{input,blocks}=await prepare('K1',mode,rows)
  const b=blocks(),roads=blocks(),parked=blocks()
  for(const r of rows)b.building(r,12,mode,land)
  b.tower63(11.5,mode);noryangjinMarket(b,9.5,mode);b.ichon(land,clearance,roads,parked)
  return {input,output:[b,roads,parked].map(x=>merged(x.finish().group))}
}
export default {
  day:tile('K3','day',0),dusk:tile('K7','dusk',420),night:tile('Kh','night',840),central:tile('Kc','night',1260),
  marksDay:marks('day'),marksNight:marks('night'),
  heights:()=>({input:sample,output:Float64Array.from(sample,r=>seoulBuildingHeight(r))}),
  rules:()=>({input:sample,output:sample.map(([x,z,,,,h])=>[seoulIcon(x,z),seoulIcon(x,z,true),onHorizon(x,z,h)])}),
  fitted:async()=>{
    const [roads]=await read('seoul-streets')
    const rows=all.filter((r,i)=>i%9===0||r[0]>=5700&&r[0]<=5950&&r[1]>=850&&r[1]<=1300)
    return {input:rows,output:rows.map(r=>{const f=fitBuilding(r,roads);return [f===r?null:f[9],insideBuilding(f,r[0]+r[2]*.4,r[1]-r[3]*.3)]})}
  },
  icons:()=>{
    const scene=new T.Scene(),icons=new SeoulIcons(scene,ground)
    icons.update(2000,8000,'day',true)
    return {input:null,output:draws(scene)[0].geometry}
  },
  facades:async()=>{const kit=await surfaces();return {input:null,output:['day','dusk','night'].map(m=>kit.material(seoulFacade(kit,m)))}}
}
