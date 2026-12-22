import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {footbridgeAt,redFootbridge} from '../src/scene/red-footbridge.ts'

test('the footbridge before Wondang stands at one place and clears the overhead line',()=>{
  const at=[1,-1].map(dir=>{
    const {plan,tracks}=departure(db,'K3',dir===1?0:db.K3.stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    const d=footbridgeAt(c),low=[]
    const b={course:c,coord:(q,x,y)=>({x,y,z:q}),box:(k,q,x,y,w,h)=>{if(Math.abs(x-2)<6)low.push(y-h/2)},rod:(k,p)=>{if(Math.abs(p.x-2)<6)low.push(p.y)},quad(){}}
    redFootbridge(b,d-10,d+10,2)
    assert.ok(low.length&&Math.min(...low)>=8.49)
    const before=low.length
    redFootbridge(b,d+10,d+30,2)
    assert.equal(low.length,before)
    return c.frame(d)
  })
  assert.ok(Math.hypot(at[0].x-at[1].x,at[0].z-at[1].z)<12)
})
