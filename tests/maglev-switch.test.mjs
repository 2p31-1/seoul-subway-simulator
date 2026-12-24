import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {gapAt} from '../src/scene/way.ts'
import {clearOfSwitch,maglevSwitch,maglevSwitches} from '../src/scene/stations/maglev-switch.ts'

for(const dir of [-1,1])test('maglev crossovers leave both guideways free, direction '+dir,()=>{
  const {plan,tracks}=departure(db,'Kp',dir>0?0:5,dir),c=new Course(plan.line,dir,tracks)
  const at=code=>c.stations.find(s=>s.stop.code===code).d
  const [parking,paradise]=maglevSwitches(c)
  // Both lie on the same ground whichever way the train runs.
  assert.ok(Math.min(at('101'),at('102'))<parking[0]&&parking[1]<Math.max(at('101'),at('102')))
  assert.ok(Math.min(at('104'),at('105'))<paradise[0]&&paradise[1]<Math.max(at('104'),at('105')))
  for(const [p,q] of [parking,paradise]){
    const pieces=clearOfSwitch(c,p-10,q+10)
    assert.deepEqual(pieces,[[p-10,p],[q,q+10]])
    const boxes=[],b={course:c,box:(k,d,x,y,w,h,l)=>boxes.push([d,x,y+h/2,w,l]),pole:()=>{},sweep:(k,u,v)=>assert.ok(u>=p&&v<=q)}
    // Drawn in two pieces, every part appears once.
    maglevSwitch(b,p-10,(p+q)/2-3);const half=boxes.length
    maglevSwitch(b,(p+q)/2-3,q+10)
    assert.ok(half>20&&boxes.length>half+20)
    // Nothing rises above the running surface within the reach of a train.
    for(const [d,x,top,w] of boxes)for(const track of [0,gapAt(c,d)])
      if(Math.abs(x-track)-w/2<1.2)assert.ok(top<=.01,`${d} ${x} ${top}`)
  }
})
