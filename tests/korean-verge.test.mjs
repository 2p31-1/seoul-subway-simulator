import {test} from 'node:test'
import assert from 'node:assert/strict'
import {Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Clearance} from '../src/scene/clearance.ts'
import {SeoulLand} from '../src/scene/seoul-land.ts'
import {streetTreeBase} from '../src/scene/seoul-roads.ts'
import {barriers,verge,vergeLand} from '../src/scene/verge.ts'

test('Gaehwa cutting excludes roadside crowns and shrubs crossing the wall in either direction',()=>{
  const land={ground:()=>3,water:()=>false,onTrack:()=>false}
  // Street -69,-5. The first trunk clears both tracks, its canopy does not.
  const first=new Vector3(-17072.70,3,-1091.48)
  const next=new Vector3(-17093.76,3,-1081.66)
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K9',dir>0?0:db.K9.stops.length-1,dir)
    const clearance=new Clearance(new Course(plan.line,dir,tracks))
    assert.equal(clearance.floor(first.x,first.z,.1,.1,0),-Infinity)
    assert.equal(streetTreeBase(land,clearance,first,7.07),undefined)
    assert.equal(streetTreeBase(land,clearance,next,6.80),undefined)
    assert.equal(streetTreeBase(land,clearance,next,3.6),undefined)
    assert.equal(streetTreeBase(land,clearance,new Vector3(first.x,3,first.z+25),7.07),3)
  }
})

test('street planting uses terrain height over tunnels and checks the full crown against sidings',()=>{
  const p=new Vector3(0,11,0),clearance={floor:()=>8.4}
  const land={ground:()=>10,water:()=>false,onTrack:()=>false}
  assert.equal(streetTreeBase(land,clearance,p,7),10)
  assert.equal(streetTreeBase({...land,onTrack:(x,z,w,l)=>w===l&&w>=8},clearance,p,7),undefined)
  assert.equal(streetTreeBase({...land,water:()=>true},clearance,p,3.6),undefined)
  assert.equal(streetTreeBase({...land,ground:()=>14},clearance,p,3.6),undefined)
})

function plots(){
  const land=new SeoulLand({}, {}, {}, {floor:()=>-Infinity})
  land.cover={'0,0':new Uint8Array(65536).fill(2)}
  land.ground=(x,z)=>40+.021*x-.11*z
  return land
}

test('planting checks the full crown against water and adjacent road and siding tiles before streaming',()=>{
  const land=plots()
  land.roads={'1,0':[[242,13,280,13,6]]}
  land.yards={'1,0':[[244,36,262,36]]}
  assert.equal(land.plantingClear(245,20,8),false)
  assert.equal(land.plantingClear(245,20,2),true)
  assert.equal(land.plantingClear(245,32,5),false)
  assert.equal(land.plantingClear(245,32,2),true)
  land.cover['0,0'][256+14]=1
  assert.equal(land.water(241,22),false)
  assert.equal(land.plantingClear(241,22,4),false)
  assert.equal(land.plantingClear(244,22,4),true)
})

test('near forest retains distant trees at identical roots and adds smaller trees anchored to the slope',()=>{
  const land=plots()
  const sample=near=>{
    const trunks=new Map()
    land.forest({kit:{has:()=>true},add(shape,key,matrix,color){
      if(key!=='Seoul foliage')return
      const {4:a,5:h,12:x,13:y,14:z}=matrix.elements
      assert.equal(a,0)
      const ground=land.ground(x,z)
      assert.ok(Math.abs(ground-y-h*(h<6?.27:.078))<1e-6)
      trunks.set(x+','+z,[matrix.toArray(),shape.id,color.getHex()])
    }},0,0,near)
    return trunks
  }
  const far=sample(false),near=sample(true)
  assert.ok(far.size>80&&near.size>far.size*2)
  for(const [key,row] of far)assert.deepEqual(near.get(key),row)
})

function section(dir){
  const stations=(dir>0?['연천','전곡']:['전곡','연천']).map((name,index)=>({
    stop:{name},index,d:index*8600,half:75
  }))
  return {dir,stations,before:()=>stations[0],layoutSign:()=>1}
}
function draw(c,points,side){
  const posts=[],plants=[]
  const batch={
    course:c,kit:{has:()=>true},sweep(){},place(){},
    box(key,d,x,y,w,h,length){
      if(key==='base'&&length===.103)posts.push(d)
    },
    coord(d,x,y){return {x:c.dir*x,y,z:c.dir>0?d:8600-d}},
    add(shape,key,matrix){
      const {5:h,12:x,13:y,14:z}=matrix.elements
      plants.push([x,y,h,Math.round(z*1000)])
    }
  }
  for(let i=1;i<points.length;i++)verge(batch,points[i-1],points[i],side,()=>0)
  return {posts,plants:plants.sort((a,b)=>a[3]-b[3])}
}

test('Yeoncheon glass wall has terminal posts and no duplicated joint at a streaming seam',()=>{
  const c=section(1)
  const {a,z,side}=barriers(c,0,8600).find(run=>run.style==='glass')
  const full=draw(c,[a,z],side)
  assert.equal(full.posts[0],a)
  assert.equal(full.posts.at(-1),z)
  assert.ok(full.posts.length>100)
  assert.deepEqual(draw(c,[a,full.posts[7],z-1,z],side),full)
  assert.equal(full.plants.length,0)
})

test('bank shrubs match in both directions and each proposed footprint can be vetoed',()=>{
  const c=section(1)
  const {plants}=draw(c,[2110,2325,2550,3000],1)
  assert.ok(plants.length>80)
  assert.deepEqual(draw(section(-1),[5600,6490],-1).plants,plants)
  vergeLand.set(c,{plantingClear:(x,z)=>z>=2500})
  assert.deepEqual(draw(c,[2110,3000],1).plants,plants.filter(row=>row[3]>=2500000))
})

test('changing the visible area evicts distant crowns and disposal releases the verge mask',()=>{
  const land=plots(),batch={kit:{has:()=>true},add(){}}
  vergeLand.set(land.c,land)
  land.skyline(batch,batch,-1000,0,()=>{})
  const first=land.crowns.get('0,0')
  assert.ok(first.length)
  land.skyline(batch,batch,-750,0,()=>{})
  assert.equal(land.crowns.get('0,0'),first)
  assert.ok(land.crowns.size<=19*19)
  land.skyline(batch,batch,-3100,0,()=>{})
  assert.equal(land.crowns.has('0,0'),false)
  land.dispose()
  assert.equal(land.crowns.size,0)
  assert.equal(vergeLand.has(land.c),false)
})
