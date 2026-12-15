import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {trackSection} from '../src/scene/way.ts'

const kit={has:()=>true,material:name=>Object.assign(new T.MeshStandardMaterial(),{name})}
for(const dir of [1,-1])test('The Wangsimni tunnel wraps around a Hanyang departure '+dir,()=>{
  const {plan,tracks}=departure(db,'K2',8,dir)
  const c=new Course(plan.line,dir,tracks)
  assert.ok(c.closedCircuit)
  const start=dir===1?-200:c.length+200
  const actual=start+dir*c.length
  assert.ok(c.tunnel(actual))
  const geometry=d=>{
    const b=trackSection(c,kit,d,d+14)
    const summary=b.group.children.map(m=>[m.material.name,m.count,m.geometry.attributes.position.count])
    b.dispose()
    return summary
  }
  const behind=geometry(start)
  assert.ok(behind.some(([name])=>name==='lamp'))
  assert.deepEqual(behind,geometry(actual))
})
