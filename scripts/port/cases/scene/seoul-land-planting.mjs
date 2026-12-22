// seoul-land.ts의 나무와 두렁: 250 m 칸을 실제 stream으로 만들고 'Fields' 묶음을 기록한다.
// 땅과 측선·지붕 판정은 식으로 바꾼다. port/scene/seoul_land_planting.rs의 시험에 같은 식이 있다.
import {MeshStandardMaterial,Scene} from 'three'
import {Clearance} from '../../../../src/scene/clearance.ts'
import {jeongokLots} from '../../../../src/scene/farmland.ts'
import {random} from '../../../../src/scene/geometry.ts'
import {Batch} from '../../../../src/scene/geometry.ts'
import {loadHanWater,riverCover} from '../../../../src/scene/riverside.ts'
import {SeoulLand} from '../../../../src/scene/seoul-land.ts'
import {indexStreets} from '../../../../src/scene/street-finish.ts'
import {surfaces,trip} from '../../fixture.mjs'
import {cover,points,roads} from './flora.mjs'

await loadHanWater()
const kit=await surfaces()
kit.set('Seoul foliage',new MeshStandardMaterial())
// 앱에서는 선로를 먼저 놓으므로 도우미 물체의 회전 순서가 이미 YXZ다.
new Batch((await trip('K7')).course,kit).box('paint',10,0,0,1,1,1)
const made=async route=>{
  const {course,input}=await trip(route),envelope=new Clearance(course)
  const land=new SeoulLand(new Scene(),course,kit,envelope)
  Object.assign(land,{cover:riverCover(course,cover),woodland:points,hamlet:jeongokLots(cover,roads),
    ground:(x,z)=>24+18*Math.sin(x*.0071+z*.0043),
    plantingClear:(x,z,w)=>(Math.floor(x/37)+Math.floor(z/53))%4!==0||w<2.5,
    onTrack:(x,z,w)=>(Math.floor((x+w)/61)+Math.floor(z/47))%5===0,
    roofAt:(x,z)=>Math.floor(x/29+z/31)%6===0?40:-Infinity})
  return {course,input,land}
}
/** 먼 숲과 전곡 마을의 마당. 지도 건물은 건물 시험이 다루므로 뺀다. */
const skyline=(route,x,z)=>async()=>{
  const {course,input,land}=await made(route),b=new Batch(course,kit,'Skyline'),towers=[]
  land.towers={}
  land.skyline(b,x,z,row=>towers.push(row.slice(0,7)))
  return {input:{...input,skyline:[x,z]},output:{towers:Float64Array.from(towers.flat()),draws:b.finish().group}}
}
const cells=(route,list,whole=true)=>async()=>{
  const {course,input,land}=await made(route)
  const output=[],streets=[]
  for(const [i,j] of list){
    const rows=roads[i+','+j]??[]
    indexStreets(kit,rows);streets.push(rows.map(r=>r.slice(0,5)))
    let banks
    if(whole){
      // 이웃 칸은 이미 만든 것으로 두고 가운데 칸만 만든다.
      const done={dispose(){},group:{visible:true}}
      for(let a=i-2;a<=i+2;a++)for(let b=j-2;b<=j+2;b++)if(a!==i||b!==j)land.streets.set(a+','+b,done)
      land.stream((i+.5)*250,(j+.5)*250,true,i,j)
      banks=land.bunds.get(i+','+j).group
      land.streets.clear();land.bunds.clear()
    }else{
      // 옥수 공원이 같은 묶음에 더해지는 노선은 나무만 비교한다.
      const b=new Batch(course,kit,'Fields')
      land.grove(b,i,j,random(i*7821+j*1309))
      banks=b.finish().group
    }
    indexStreets(kit,rows,true)
    output.push(banks)
  }
  return {input:{...input,cells:list,streets,whole},output}
}
// 전곡의 주택 터·농지·숲, 영종도 물가의 숲, 한양대 언덕, 뚝섬과 옥수의 산책로, 서울창포원.
export default {
  village:skyline('K1',7900,-51800),
  hills:skyline('Kc',34000,-7400),
  jeongok:cells('K1',[[29,-210],[30,-209],[31,-209],[31,-208],[32,-208],[31,-222],[33,-232]]),
  yeongjong:cells('Ke',[[-142,7],[-141,8],[-139,8],[-142,11],[-170,28]]),
  campus:cells('K2',[[23,3],[23,4],[24,4]]),
  ttukseom:cells('K7',[[30,15],[31,16],[32,16]]),
  garden:cells('K7',[[24,-56],[24,-55],[25,-56],[25,-55]]),
  oksu:cells('K3',[[9,17],[10,16],[12,12],[20,6]],false),
  jungang:cells('Kc',[[10,17],[140,40],[134,-30]],false)
}
