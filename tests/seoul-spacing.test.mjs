import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {gapAt} from '../src/scene/way.ts'
import {railCentre,headWidth,switchGeometry} from '../src/scene/turnout.ts'
import {sharedRoute} from '../src/seoul/track-spacing.ts'
import {barriers} from '../src/scene/verge.ts'

test('Rail gauge is measured inside the head, independent of the running line spacing',()=>{
  const {plan,tracks}=departure(db,'K1',0,1)
  const c=new Course(plan.line,1,tracks)
  assert.equal(Math.round((2*railCentre(c.line.train.gauge)-headWidth)*1000),1435)
  assert.ok(c.track.sections.some(s=>s.metres>4.3))
  assert.ok(c.track.sections.every(s=>s.metres>=4&&s.metres<=5.4))
})
test('Northern single track, crossing and field heights agree in either direction',()=>{
  for(const key of ['K1','K1S'])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,key,0,dir)
    const c=new Course(plan.line,dir,tracks)
    const single=c.track.sections.filter(s=>s.single)
    assert.equal(single.length,4)
    for(const {single:[a,b]} of single){
      assert.ok(b>a)
      assert.ok(sharedRoute(c,(a+b)/2))
      assert.equal(gapAt(c,(a+b)/2),0)
      for(const [p,sign] of [[a,-1],[b,1]]){
        const axis=d=>gapAt(c,d)
        const {toe,crossing}=switchGeometry(p,p+sign*122,axis,c.line.train.gauge)
        assert.ok(Math.abs(axis(toe)-.069)<.001)
        assert.ok(Math.abs(axis(crossing)-1.502)<.001)
        assert.ok((crossing-toe)*sign>15)
      }
    }
    const [a,b]=['연천','전곡'].map(name=>c.stations.find(s=>s.stop.name===name).d)
    const field=a+(b-a)*.5
    assert.ok(c.frame(field).y>77)
    assert.ok(Math.abs(c.grade(field))<.03)
    const section=u=>{const d=a+(b-a)*u;return barriers(c,d-2,d+2)}
    assert.equal(section(.15)[0]?.style,'concrete')
    assert.equal(section(.05)[0]?.side,-dir)
  }
})

test('Exterior lens clears central tunnel columns and stays steerable on single track',async()=>{
  const {exterior}=await import('../src/scene/exterior.ts')
  for(const [key,d] of [['Kn',300],['K1',4300]]){
    const {plan,tracks}=departure(db,key,0,1)
    const c=new Course(plan.line,1,tracks)
    for(const side of [-1,1]){
      const lens=exterior(c,d,0,side,0,0)
      assert.ok(lens.x*side>1)
      if(key==='Kn')assert.ok(Math.abs(lens.x)<gapAt(c,d)/2-.45)
    }
  }
})
