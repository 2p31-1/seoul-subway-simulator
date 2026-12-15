import assert from 'node:assert/strict'
import {test} from 'node:test'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {decodeCover} from '../src/seoul/cover.ts'
import {Clearance} from '../src/scene/clearance.ts'
import {bridgeRoads,SeoulLand} from '../src/scene/seoul-land.ts'
import {roadGrade} from '../src/scene/road-grade.ts'
import {setHanWater,hanShore,riverCover,hanLevel} from '../src/scene/riverside.ts'
import {ttukseomBarrier,ttukseomGround,ttukseomPark,ttukseomPaved,ttukseomRoadLevel,ttukseomRampPier,jayangRampRows} from '../src/scene/ttukseom.ts'
import db from '../public/data/seoul.json' with {type:'json'}

const data=name=>gunzipSync(readFileSync(new URL('../public/data/seoul-'+name+'.bin',import.meta.url)))
setHanWater(Uint8Array.from(data('han-water')).buffer)
const raster=JSON.parse(data('dem')),[source]=JSON.parse(data('streets')),cover=decodeCover(Uint8Array.from(data('cover')).buffer)

test('Only the dry terrace in Ttukseom Park is reshaped',()=>{
  assert.equal(ttukseomGround(7880,4010,17,68),10)
  assert.equal(ttukseomGround(7880,4010,19,Infinity),19)
  assert.equal(ttukseomGround(7880,4010,6.5,8),6.5)
  assert.equal(ttukseomGround(7850,4120,4,-20),4)
  assert.equal(ttukseomGround(7910,3670,16,213),16)
  assert.equal(ttukseomGround(5500,4010,14,56),14)
  for(const [x,z] of [[7870,4042],[7928,4026],[7890,4006],[8109,4033],[7827,4093],[7843,4099]]){
    assert.ok(ttukseomPaved(x,z))
    assert.ok(ttukseomPark(x,z))
  }
  assert.ok(ttukseomPark(7698,3936))
  assert.equal(ttukseomPark(7810,4106),false)
  assert.equal(ttukseomPark(7720,3770),false)
  assert.equal(ttukseomPaved(7521,3835),false)
  assert.equal(ttukseomPaved(7942,4181),false)
})

test('The outer wall opens for a merging lane and stays closed on the opposite edge',()=>{
  const road=source['30,14'].find(row=>row[9]===5607&&row[10]===7205)
  const wall=side=>{
    const parts=[]
    ttukseomBarrier(road,side,0,41,(a,b)=>parts.push([a,b]))
    return parts.map(pair=>pair.map(v=>Math.round(v*10)))
  }
  assert.deepEqual(wall(1),[[0,46],[239,410]])
  assert.deepEqual(wall(-1),[[0,410]])
})

for(const dir of [1,-1]){
  test('Ttukseom pools, pedestrian paths and Cheongdam ramps fit the live terrain '+dir,()=>{
    const {plan,tracks}=departure(db,'K7',0,dir)
    const c=new Course(plan.line,dir,tracks),clearance=new Clearance(c)
    const roads=bridgeRoads(c,source),land=new SeoulLand({},c,{},clearance)
    Object.assign(land,{roads,raster,cover:riverCover(c,cover)})
    land.shapeTerrain()
    const grade=roadGrade(c,land,clearance,roads)
    land.roadSurface=grade
    // OSM adult and children's pools, lazy river footbridges, entrance
    // to Jabeolle, music fountain and both sides of the north promenade.
    for(const [x,z] of [[7870,4042],[7928,4026],[7847,4008],[7867,3999],[7872,3984],[7698,3936],[8109,4033]]){
      assert.ok(hanShore(x,z)>32)
      assert.ok(Math.abs(land.ground(x,z)-10)<.05)
    }
    for(const [x,z] of [[7362,3841],[7651,4011],[7870,4105],[8181,4205]]){
      assert.ok(land.ground(x,z)>hanLevel+1)
    }
    for(const [x,z] of [[7827,4093],[7843,4099]]){
      const h=land.ground(x,z)
      assert.ok(h>6.76&&h<7.39,'floating or buried ferry landing')
    }
    assert.ok(land.ground(7800,4190)<hanLevel)
    const rows=Object.values(roads).flat().filter(r=>ttukseomRoadLevel(c,r,r[0],r[1])!==undefined)
    const groups=Map.groupBy(rows,r=>r[9])
    assert.equal(groups.size,5)
    const sections=[...groups.entries()].sort(([a],[b])=>a-b).map(([,group])=>group.sort((a,b)=>a[10]-b[10]))
    const [loop,western,merge,eastern,station]=sections
    assert.deepEqual(station,jayangRampRows())
    const joined=(p,q)=>{
      assert.deepEqual(p.slice(2,4),q.slice(0,2))
      assert.equal(grade.profile(p).b,grade.profile(q).a)
    }
    joined(station.at(-1),loop[0]);joined(loop.at(-1),merge[0]);joined(western.at(-1),merge[0])
    const links=Object.values(roads).flat()
    const access=links.filter(r=>r[9]===202271435||r[9]===202271436)
      .sort((a,b)=>a[9]-b[9]||a[10]-b[10])
    const drive=links.find(r=>r[9]===324&&r[10]===0)
    assert.ok(drive[16]>=160)
    assert.notEqual(source['31,15'].find(r=>r[9]===324&&r[10]===0),drive)
    joined(access.findLast(r=>r[9]===202271435),drive)
    joined(links.find(r=>r[9]===5607&&r[10]===8446),access[0])
    joined(access.at(-1),links.find(r=>r[9]===5607&&r[10]===13720))
    for(const [i,row] of access.entries()){
      if(i)joined(access[i-1],row)
      const [x,z,u,v,w,bridge]=row,{a,b}=grade.profile(row)
      const l=Math.hypot(u-x,v-z)
      assert.equal(bridge,0)
      assert.ok(Math.abs(b-a)/l<.0551)
      for(const t of [0,.25,.5,.75,1])for(const side of [-1,0,1]){
        const k=side*w*.5/l
        const ground=land.ground(x+t*(u-x)-k*(v-z),z+t*(v-z)+k*(u-x))
        const rise=a+t*(b-a)-ground
        assert.ok(rise>0&&rise<2.8,'park access cut or fill at '+[x,z])
      }
    }
    assert.deepEqual(eastern[0].slice(0,2),[7760,4067])
    assert.deepEqual(eastern.at(-1).slice(2,4),[8317,3995])
    let columns=0
    const probe={course:c,add(){},block(key,x,y,z,w,h){
      if(key!=='column')return
      columns++
      assert.ok(h>0&&y-h/2<land.ground(x,z))
      assert.ok(Math.hypot(x-7691,z-3974)>10,'pier in the gallery')
      assert.ok(Math.hypot(x-7721,z-4003)>10,'pier in the gallery')
    }}
    for(const points of sections){
      for(let i=0;i<points.length;i++){
        const row=points[i],[x,z,u,v,w]=row,{a,b}=grade.profile(row)
        const l=Math.hypot(u-x,v-z)
        if(i)joined(points[i-1],row)
        assert.ok(l>1&&l<(points===station?2.51:12))
        assert.ok(Math.abs(b-a)/l<.08,'steep ramp at '+[x,z])
        assert.ok(Math.abs(a-ttukseomRoadLevel(c,row,x,z))<.01)
        assert.ok(!source[Math.floor((x+u)/500)+','+Math.floor((z+v)/500)]?.includes(row))
        for(let step=0;step<=8;step++)for(const side of [-1,0,1]){
          const t=step/8,k=side*w*.5/l
          const ground=land.ground(x+t*(u-x)-k*(v-z),z+t*(v-z)+k*(u-x))
          assert.ok(ground<a+t*(b-a),'buried deck at '+[x,z])
        }
        ttukseomRampPier(probe,row,land)
      }
    }
    assert.ok(columns>=30)
    // The projecting north end of Jabeolle is much narrower here than
    // the curled park end. The two arterial roads straddle the gallery.
    const supports=[]
    const bent={course:c,block(key,x,y,z,w,h){
      if(key!=='column')return
      assert.ok(h>0&&y-h/2<land.ground(x,z))
      const t=Math.min(1,Math.max(0,((7799-x)*35+(z-3846)*96)/(35*35+96*96)))
      assert.ok(Math.hypot(x-7799+35*t,z-3846-96*t)>7,'arterial pier crosses gallery')
      supports.push([x,z])
    }}
    for(const road of source['31,15'].concat(source['30,15'])){
      const [way,chain]=road.slice(9)
      if(!(way===2363&&chain>=60462&&chain<=62316||way===8170&&chain>=632&&chain<=2595))continue
      const {a,b}=grade.profile(road)
      assert.equal(ttukseomRampPier(bent,road,land,(a+b)/2),true)
      assert.equal(ttukseomRampPier({course:{line:{code:'K2'}}},road,land,(a+b)/2),false)
    }
    assert.equal(supports.length,8)
    const closest=segment=>segment.reduce((a,b)=>Math.hypot(a[0]-7771,a[1]-3954)<Math.hypot(b[0]-7771,b[1]-3954)?a:b)
    const upper=grade.profile(closest(loop)),lower=grade.profile(closest(merge))
    assert.ok(upper.a-lower.a>6.8)
  })
}
