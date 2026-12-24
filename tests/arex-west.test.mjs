import assert from 'node:assert/strict'
import {test} from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {arexWest,susaekRails} from '../src/scene/arex-west.ts'
import {spacing} from '../src/seoul/track-spacing.ts'
import {overhead,supports} from '../src/scene/catenary.ts'

for(const dir of [1,-1]){
  const {tracks,plan}=departure(db,'Ke',3,dir)
  const c=new Course(plan.line,dir,tracks)
  const dmc=c.stations[c.travelIndex(3)].d,magok=c.stations[c.travelIndex(4)].d
  const at=t=>dmc+(magok-dmc)*t/8546

  test('AREX retains the short underpass and both Susaek connector mouths, direction '+dir,()=>{
    for(const t of [1620,2690,7600])assert.ok(c.tunnel(at(t)))
    for(const t of [1820,2620,2750,3320,7410])assert.ok(!c.tunnel(at(t)))
    assert.deepEqual(susaekRails(c,at(2820)),[])
    assert.equal(susaekRails(c,at(2870)).length,1)
    const d=at(3035),gap=spacing(c,d)
    const [south,north]=susaekRails(c,d)
    assert.ok(Math.abs(south-(dir<0?gap:0)+dir*12.1)<.1)
    assert.ok(Math.abs(north-(dir>0?gap:0)-dir*10.6)<.1)
    const last=susaekRails(c,at(3370)).sort((x,y)=>x-y)
    assert.ok(Math.abs(last[0])<.1&&Math.abs(last[1]-gap)<.1)
    assert.deepEqual(susaekRails(c,at(3375)),[])
  })

  test('AREX supports clear all four tracks and retain the contact wires, direction '+dir,()=>{
    const boxes=[],wires=[]
    const b={course:c,frame:d=>c.frame(d),coord:(d,x,y)=>[d,x,y],place(){},sweep(){},pole(){},
      box:(m,d,x,y,w,h)=>boxes.push({m,d,x,y,w,h}),
      rod:(_,a,z,r)=>{if(r===.013)wires.push([a,z])}}
    const [a,z]=[at(2770),at(3430)].sort((x,y)=>x-y)
    const split=at(3110)
    assert.ok(arexWest(b,a,split)&&arexWest(b,split,z))
    assert.equal(arexWest(b,at(2689),at(2689)+1),false)
    assert.equal(arexWest(b,at(6100),at(6100)+1),false)
    const ends=wires.filter(([,end])=>end[0]===split)
    assert.equal(ends.length,2)
    for(const [,end] of ends)assert.ok(wires.some(([start])=>end.every((v,i)=>v===start[i])))
    supports(a,z,d=>{
      const axes=[0,spacing(c,d),...susaekRails(c,d)]
      const bases=boxes.filter(q=>q.d===d&&q.m==='cement'&&q.w<1&&q.y<.5)
      assert.ok(bases.length>=2)
      for(const x of axes){
        assert.ok(bases.every(q=>Math.abs(q.x-x)-q.w/2>2))
        const p=overhead(c,d,x)
        assert.ok(boxes.some(q=>q.d===d&&q.w<.12&&Math.abs(q.x-p.x)<q.w/2&&Math.abs(q.y-p.y-.013)<q.h/2))
      }
    })
  })
}
