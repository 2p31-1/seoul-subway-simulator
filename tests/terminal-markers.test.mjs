import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {terminalMarkers} from '../src/scene/terminal-markers.ts'
import {waysidePlan} from '../src/scene/waysidePlan.ts'
import {trackSection} from '../src/scene/way.ts'
import {railCentre} from '../src/scene/turnout.ts'

const kit={has:()=>true,material:name=>({name}),ownSign(){},dropSign(){}}
function course(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const near=(a,b)=>Math.abs(a-b)<.0001

test('Incheon approaches use ATS cases and a car-count plate at the nose, Jangam retains its ATO coils and adds a loop',t=>{
  const parts=[]
  t.mock.method(Batch.prototype,'place',function(shape,key,d,x,y,w,h,l,col){
    parts.push({key,d,x,y,w,h,l,col})
  })
  for(const [key,dir] of [['K1',1],['Kd',1],['K7',-1]]){
    const c=course(key,dir)
    const nose=c.stations.at(-1).d+c.halfTrain
    parts.length=0
    for(const [a,z] of [[-15,0],[0,7.8],[7.8,9]])trackSection(c,kit,nose+a,nose+z)
    const limits=parts.filter(p=>p.key==='paint'&&p.w===.25&&p.l===.25)
    assert.equal(limits.length,1,key)
    const [limit]=limits
    assert.ok(limit.d>nose+5&&limit.x*c.layoutSign(limit.d)<0)
    assert.ok(Math.abs(limit.x)-.13>c.line.train.width*.5)
    const cases=parts.filter(p=>p.key==='paint'&&p.w===.214&&p.l===.635)
    const counts=parts.filter(p=>p.key.startsWith('terminal-cars-'))
    const loop=parts.filter(p=>p.key==='rubber'&&p.l===3.24)
    if(key==='K7'){
      assert.equal(cases.length,0)
      assert.equal(counts.length,0)
      assert.equal(loop.length,2)
      const coils=waysidePlan(c).filter(p=>p.kind==='stop'&&p.d>nose-115&&!p.reverse)
      assert.equal(coils.length,4)
      for(const p of loop){
        assert.ok(p.d-p.l/2>coils.at(-1).d+.3&&p.d+p.l/2<nose)
        assert.ok(Math.abs(p.x)+p.w/2<railCentre(c.line.train.gauge)-.1)
      }
    }else{
      assert.equal(loop.length,0)
      assert.equal(cases.length,1)
      assert.ok(cases[0].d<nose&&Math.abs(cases[0].x)+cases[0].w/2<railCentre(c.line.train.gauge)-.1)
      assert.equal(counts.length,1)
      assert.equal(counts[0].key,'terminal-cars-'+c.line.train.count)
      assert.ok(near(counts[0].d,nose-.009))
    }
  }
})

test('No special markers at the opposite terminals or on other Line 1 branches',()=>{
  for(const [key,dir] of [['K1',-1],['Kd',-1],['K7',1],['K1S',1],['K1D',1],['K1G',1]]){
    const b=new Batch(course(key,dir),kit)
    terminalMarkers(b,-200,b.course.length+200)
    assert.equal(b.finish().group.children.length,0,key)
  }
})
