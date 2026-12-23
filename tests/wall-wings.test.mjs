import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {stationPlaque} from '../src/scene/station-plaques.ts'

test('Lines 5 and 6 carry the strip and its name board above eye level',()=>{
  for(const route of ['K5','K5M','K6']){
    const {plan,tracks}=departure(db,route,0,1),course=new Course(plan.line,1,tracks)
    const boards=course.stations.map(st=>[st.stop,stationPlaque(course.line,st)]).filter(([,p])=>p?.enamel&&p.width===4.32)
    assert.ok(boards.length>10,route)
    for(const [stop,p] of boards){
      const strip=p.bands.find(([,width])=>width===.338)[0]
      // The rail level is 1.13 m under the platform.
      assert.ok(strip-1.13>1.85&&strip-1.13<2.05,stop.name)
      assert.ok(Math.abs(strip-p.at-.11)<1e-6,stop.name)
    }
  }
})
test('Lines 7 and 8 carry the enamel wall strip except at the stops with other boards',()=>{
  const boards=route=>{
    const {plan,tracks}=departure(db,route,0,1),course=new Course(plan.line,1,tracks)
    return course.stations.map(st=>[st.stop,stationPlaque(course.line,st)]).filter(([,plaque])=>plaque?.enamel)
  }
  const find=route=>boards(route).map(([stop])=>+stop.code)
  const range=(a,z,...skip)=>Array.from({length:z-a+1},(_,i)=>a+i).filter(n=>!skip.includes(n))
  assert.deepEqual(find('K7'),[709,...range(711,750,728,746)])
  assert.deepEqual(find('K8'),range(810,827,820,821,822))
  for(const route of ['K7','K8'])for(const [stop,plaque] of boards(route)){
    // The strip printed on the board meets the one swept along the wall.
    assert.ok(plaque.bands.some(([height,width])=>Math.abs(height-3.06)<1e-9&&width===.338),stop.name)
  }
})
