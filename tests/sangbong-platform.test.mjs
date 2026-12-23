import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {gapAt} from '../src/scene/way.ts'
import {sangbongAprons} from '../src/scene/stations/sangbong.ts'
import {besideNeighbours,neighbourRoads} from '../src/scene/stations/neighbour.ts'

const course=(route,dir)=>{
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}

test('platform 2 at Sangbong is an island and platform 1 has a fence at its back',()=>{
  for(const dir of [1,-1]){
    const c=course('Kc',dir),st=c.stations.find(s=>s.stop.code==='K120'),gap=gapAt(c,st.d)
    const [near,far]=sangbongAprons(c,st,gap)
    const [island,single]=dir>0?[near,far]:[far,near]
    assert.equal(island.fence,0)
    assert.equal(single.fence,dir)
    assert.ok(island.right-island.left>8&&single.right-single.left<6)
    assert.ok(Math.abs(near.right+st.edge)<.001&&Math.abs(far.left-gap-st.edge)<.001)
    // The refuge track runs clear of the outer edge.
    const road=neighbourRoads(c,st.d-20,st.d+20)[0].axis(st.d)
    const edge=dir>0?island.left-road:road-island.right
    assert.ok(edge>1.4&&edge<2.2,String(edge))
  }
})

test('the lineside fence stops where a neighbouring track takes its place',()=>{
  const c=course('Kc',1),st=c.stations.find(s=>s.stop.code==='K118')
  assert.deepEqual(besideNeighbours(c,st.d-300,st.d-240,()=>-4),[])
  assert.deepEqual(besideNeighbours(c,st.d-300,st.d-240,()=>8).map(([a,z])=>Math.round(z-a)),[60])
  const open=course('Kc',1).stations.find(s=>s.stop.code==='K122').d
  assert.deepEqual(besideNeighbours(c,open,open+60,()=>-4),[[open,open+60]])
})
