import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {railedLoop} from '../src/scene/stations/loop-rail.ts'

test('only the loops of Gonjiam and the Pangyo platform of Bubal have a railing',()=>{
  const railed=dir=>{
    const {plan,tracks}=departure(db,'Kh',dir>0?0:11,dir),course=new Course(plan.line,dir,tracks)
    return course.stations.flatMap(st=>[true,false].filter(near=>railedLoop('Kh',st,dir,near)).map(near=>{
      assert.equal(st.siding,'inner')
      return st.stop.name+(near?' near':' far')
    })).sort()
  }
  assert.deepEqual(railed(1),['곤지암 far','곤지암 near','부발 far'])
  assert.deepEqual(railed(-1),['곤지암 far','곤지암 near','부발 near'])
})
