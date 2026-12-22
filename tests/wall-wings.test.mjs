import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {stationPlaque} from '../src/scene/station-plaques.ts'

test('Lines 7 and 8 carry the enamel wall strip only where it was photographed',()=>{
  const boards=route=>{
    const {plan,tracks}=departure(db,route,0,1),course=new Course(plan.line,1,tracks)
    return course.stations.map(st=>[st.stop,stationPlaque(course.line,st)]).filter(([,plaque])=>plaque?.enamel)
  }
  const find=route=>boards(route).map(([stop])=>+stop.code)
  const range=(a,z,...skip)=>Array.from({length:z-a+1},(_,i)=>a+i).filter(n=>!skip.includes(n))
  assert.deepEqual(find('K7'),[709,...range(712,750,728,746)])
  assert.deepEqual(find('K8'),range(810,827,820,821,822))
  for(const route of ['K7','K8'])for(const [stop,plaque] of boards(route)){
    // The strip printed on the board meets the one swept along the wall.
    assert.ok(plaque.bands.some(([height,width])=>height===2.60&&width===.338),stop.name)
    assert.ok(plaque.panels||stop.code==='810',stop.name)
  }
})
