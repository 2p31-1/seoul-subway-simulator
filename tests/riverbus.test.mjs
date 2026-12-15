import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {beam,hullLength,jamsilBuoys,piers,riverSailings} from '../src/scene/riverbus-route.ts'
import {hanWater,setHanWater} from '../src/scene/riverside.ts'
import {riverBusFootprint} from '../src/scene/riverbus.ts'

// Published departures (terminal arrivals in the final column) in KST.
// The timetable runs for eight consecutive hours in each direction.
const departures=[
  [[0,1122],[1,1146],[2,1204]],[[2,1300],[1,1323],[0,1342]],
  [[2,1222],[3,1256],[4,1311],[5,1330],[6,1350],[7,1404]],
  [[7,1100],[6,1119],[5,1139],[4,1158],[3,1213],[2,1242]]
]
const seconds=hhmm=>(Math.floor(hhmm/100)*60+hhmm%100)*60
const bytes=gunzipSync(readFileSync(new URL('../public/data/seoul-han-water.bin',import.meta.url)))
setHanWater(bytes)

test('winter service has 32 sailings, a five-minute stop and both transfer directions at Yeouido',()=>{
  for(const [line,stops] of departures.entries())for(let trip=0;trip<8;trip++){
    const vessel=t=>riverSailings(t+trip*3600).find(b=>b.line===line&&b.trip===trip)
    for(const [index,[stop,time]] of stops.entries()){
      const t=seconds(time)
      assert.equal(vessel(t).at,stop)
      assert.equal(vessel(t).speed,0)
      assert.equal(vessel(t).boarding,0)
      const dock=piers[stop],boat=vessel(t)
      const spacing=Math.hypot(boat.x-dock.x,boat.z-dock.z)-beam/2-dock.depth/2
      assert.ok(spacing>0&&spacing<2)
      assert.ok(Math.abs(Math.sin(boat.heading-dock.angle))<1e-6)
      if(index!==stops.length-1)assert.ok(vessel(t+1).speed>0)
      if(index&&index!==stops.length-1){
        assert.equal(vessel(t-300).at,stop)
        assert.equal(vessel(t-299).speed,0)
        assert.ok(vessel(t-299).boarding>0&&vessel(t-299).boarding<1)
        assert.equal(vessel(t-150).boarding,1)
        assert.equal(vessel(t+1).boarding,0)
        assert.ok(vessel(t-301).speed>0)
      }
    }
  }
  assert.deepEqual(riverSailings(seconds(1058)),[])
  assert.deepEqual(riverSailings(seconds(2106)),[])
  assert.deepEqual(riverSailings(seconds(1300)+86400),riverSailings(seconds(1300)))
})

test('each floating terminal has an onshore gangway and replaces its old city footprint only',()=>{
  const footprints=[[-11850,-1002],[-7366,1268],[-3846,4116],[3400,4364],[3533,3019],[5563,3123],[7821,4126],[9439,5242]]
  for(const [i,p] of piers.entries()){
    assert.ok(hanWater(p.x,p.z),p.name)
    for(const [x,,z] of p.lands)assert.ok(!hanWater(x,z),p.name+' reaches the bank')
    const [x,z]=footprints[i]
    assert.ok(riverBusFootprint(x,z))
    assert.ok(!riverBusFootprint(x+1,z))
  }
})

test('all four hull corners stay in the Han channel on fourteen directional legs',()=>{
  for(const [x,z] of jamsilBuoys)assert.ok(hanWater(x,z))
  const seen=new Set()
  for(let t=seconds(1100);t<=seconds(1404);t+=4){
    const rows=riverSailings(t)
    for(const a of rows){
      if(a.trip)continue
      if(a.section===6)for(const [x,z] of jamsilBuoys)
        assert.ok(Math.hypot(x-a.x,z-a.z)>Math.hypot(hullLength,beam)/2+1.1)
      const c=Math.cos(a.heading),s=Math.sin(a.heading)
      seen.add(a.line+'-'+a.section)
      for(const u of [-hullLength/2,hullLength/2])for(const v of [-beam/2,beam/2]){
        const x=a.x+u*c-v*s,z=a.z+u*s+v*c
        assert.ok(hanWater(x,z),a.section+' at '+t)
        for(const p of piers){
          const dx=x-p.x,dz=z-p.z
          if(Math.abs(dx)>40||Math.abs(dz)>40)continue
          const along=dx*Math.cos(p.angle)+dz*Math.sin(p.angle)
          const across=dz*Math.cos(p.angle)-dx*Math.sin(p.angle)
          assert.ok(Math.abs(along)>p.width/2||Math.abs(across)>p.depth/2,p.name+' at '+t)
        }
      }
    }
  }
  assert.equal(seen.size,14)
})

// Compare the two projected rectangles on both pairs of hull axes.
// Bow/stern contact is possible even with centres a full beam apart.
function separate(a,b){
  if(Math.hypot(a.x-b.x,a.z-b.z)>Math.hypot(hullLength,beam))return true
  const c=Math.abs(Math.cos(a.heading-b.heading)),s=Math.abs(Math.sin(a.heading-b.heading))
  return [a,b].some(({heading})=>{
    const dx=a.x-b.x,dz=a.z-b.z
    const along=dx*Math.cos(heading)+dz*Math.sin(heading)
    const across=dz*Math.cos(heading)-dx*Math.sin(heading)
    return 2*Math.abs(along)>hullLength*(1+c)+beam*s||2*Math.abs(across)>beam*(1+c)+hullLength*s
  })
}

test('opposing ferries clear each other and keep smooth speed across spline knots',()=>{
  const previous=new Map()
  // All services recur hourly. Include the first full hour with
  // simultaneous eastbound and westbound sailings on both routes.
  for(let t=seconds(1100);t<=seconds(1404);t++){
    const rows=riverSailings(t)
    for(const [i,a] of rows.entries()){
      for(let j=0;j<i;j++)assert.ok(separate(a,rows[j]),'overlap at '+t)
      if(a.trip)continue
      const last=previous.get(a.line)
      const speed=last?Math.hypot(a.x-last.x,a.z-last.z):0
      if(last)assert.ok(Math.abs(speed-last.speed)<.15,'speed jump at '+t)
      previous.set(a.line,{x:a.x,z:a.z,speed})
    }
  }
})
