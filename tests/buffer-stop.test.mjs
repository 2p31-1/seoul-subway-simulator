import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {bufferSite,bufferStop} from '../src/scene/buffer-stop.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt,trackSection} from '../src/scene/way.ts'

const ends=[['K1',1,18.2],['K9',-1,43.1],['Kd',1,61.1],['Kk',-1,5.135],['KjD',1,9.23]]
function course(key,dir){
  const line=key==='K9X'?db.K9:db[key]
  const {plan,tracks}=departure(db,key,dir>0?0:line.stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
function close(a,b){
  assert.ok(Math.abs(a-b)<.00001,a+' vs '+b)
}

test('Only inbound trains at mapped track ends have a reachable contact position',()=>{
  for(const key of [...Object.keys(db),'K9X'])for(const dir of [1,-1]){
    const c=course(key,dir)
    const entry=ends.find(([route,d])=>route===key&&dir===d)
    if(!entry){
      assert.equal(bufferStop(c),undefined,key+' '+dir)
      continue
    }
    const overrun=bufferStop(c)-c.stations.at(-1).d
    close(overrun,entry[2])
    assert.ok(overrun>0&&overrun<Math.min(120,c.halfTrain+20))
    assert.equal(bufferStop({...c,stations:c.stations.slice(0,-1)}),undefined)
    assert.equal(bufferStop({...c,halfTrain:130}),undefined)
  }
})

test('Track chunks draw the pads once and terminate at the back of the frame',t=>{
  const kit={has:()=>true,material:name=>({name}),ownSign(){}}
  const pads=[]
  t.mock.method(Batch.prototype,'box',function(key,d,x,y,w,h,l){
    if(key==='rubber'&&w===.34&&l===.178)pads.push({x,d,l})
  })
  for(const [key,dir] of [...ends.filter(([key])=>key!=='K1'),['K9',1]]){
    const c=course(key,dir)
    const site=bufferSite(c)
    const {face}=site
    if(site.dir===1)close(face,bufferStop(c)+c.halfTrain)
    else close(face,c.stations[0].d-105)
    pads.length=0
    trackSection(c,kit,face-6,face)
    trackSection(c,kit,face,face+6)
    assert.equal(pads.length,4,key)
    for(const {d,l} of pads)close(d-site.dir*l/2,face)
    close((pads[0].x+pads[1].x)/2,0)
    close((pads[2].x+pads[3].x)/2,gapAt(c,face))
    const beyond=face+site.dir*6
    assert.equal(trackSection(c,kit,beyond-2,beyond+2).group.children.length,0)
  }
})
