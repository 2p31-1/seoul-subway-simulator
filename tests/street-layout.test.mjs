import assert from 'node:assert/strict'
import {test} from 'node:test'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {stationFootprint} from '../src/scene/seoul-facades.ts'
import {indexStreets,onStreet} from '../src/scene/street-finish.ts'
import {VehicleGrid} from '../src/scene/road-traffic.ts'

test('roadside clearance spans cells and respects released street tiles',()=>{
  const kit={}
  const rows=[[-71,10,-31,10,12],[-31,10,-12,24,7]]
  indexStreets(kit,rows)
  assert.ok(onStreet(kit,-62,16,.5))
  assert.ok(onStreet(kit,-38,10,0))
  assert.ok(onStreet(kit,-22,18,0))
  assert.ok(!onStreet(kit,-55,1,1))
  assert.ok(!onStreet(kit,-90,10,1))
  indexStreets(kit,rows,true)
  assert.ok(!onStreet(kit,-38,10,0))
})

test('conflicting crossing movements are culled, adjacent lanes and flyovers are kept',()=>{
  const grid=new VehicleGrid()
  const p=new T.Vector3(13,0,0),along=new T.Matrix4(),across=new T.Matrix4().makeRotationY(Math.PI/2)
  assert.ok(grid.claim(p,along,true))
  assert.ok(!grid.claim(p.set(14.4,0,3.1),across,false))
  assert.ok(grid.claim(p.set(16.2,0,0),along,true))
  assert.ok(grid.claim(p.set(14.4,5,3.1),across,false))
  grid.clear()
  assert.ok(grid.claim(p.set(14.4,0,3.1),across,false))
})

for(const code of ['K1','K1D','K1S','Kc'])for(const dir of [-1,1]){
  test(code+' '+dir+' protects both Yongsan approaches from generated buildings',()=>{
    const index=db[code].stops.findIndex(stop=>stop[1]==='용산')
    const {tracks,plan}=departure(db,code,index,dir)
    const course=new Course(plan.line,dir,tracks)
    const s=course.stations.find(st=>st.stop.name==='용산')
    const blocked=stationFootprint(course)
    for(let d=-215;d<=215;d+=10){
      const p=course.frame(s.d+d)
      assert.ok(blocked(p.x,p.z,10,10,p.yaw),'occupied at '+d)
    }
    const p=course.frame(s.d)
    assert.ok(!blocked(p.x+p.dz*185,p.z-p.dx*185,13,11,.4))
  })
}
