import assert from 'node:assert/strict'
import {test} from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {aerial,overhead,supports} from '../src/scene/catenary.ts'
import {hanLayout} from '../src/scene/han.ts'

test('the inclined contact strip meets the wire throughout a span',()=>{
  for(const sign of [-1,1])for(const angle of [-.087,0,.087]){
    const c={frame:()=>({roll:angle}),layoutSign:()=>sign,line:{train:{wire:4.6}}}
    const t=angle*sign
    for(let d=-29;d<=92;d+=.5){
      const p=overhead(c,d,0)
      const height=p.y*Math.cos(t)-p.x*Math.sin(t)
      const reach=p.x*Math.cos(t)+p.y*Math.sin(t)
      assert.ok(Math.abs(height-c.line.train.wire)<1e-8)
      assert.ok(Math.abs(reach)<=.155001)
      assert.ok(p.top-p.y>.6&&p.top-p.y<1.081)
    }
  }
})

test('all six catenaries meet at streamed seams and droppers hit both span wires',()=>{
  const {tracks,plan}=departure(db,'K1',38,1)
  const c=new Course(plan.line,1,tracks)
  const h=c.track.han
  const d=Math.ceil((h.north+122)/30)*30+2
  const points=[]
  supports(d,d+30,u=>points.push(u))
  supports(d+30,d+60,u=>points.push(u))
  assert.deepEqual(points,[d,d+30])
  for(let i=0;i<6;i++){
    const axis=u=>hanLayout(c,u).positions[i]
    const rods=[]
    const b={course:c,coord:(u,x,y)=>[u,x,y],rod:(_,a,z,r)=>rods.push({a,z,r})}
    const splits=[d,d+3.4,d+10,d+18.7,d+30]
    for(let j=1;j<splits.length;j++)aerial(b,splits[j-1],splits[j],axis)
    for(const r of [.013,.014,.017]){
      const line=rods.filter(segment=>segment.r===r)
      assert.equal(line[0].a[0],d)
      assert.equal(line.at(-1).z[0],d+30)
      for(let j=1;j<line.length;j++)assert.deepEqual(line[j-1].z,line[j].a)
    }
    const drops=rods.filter(segment=>segment.r===.01)
    assert.equal(drops.length,5)
    for(const {a,z} of drops){
      assert.ok(rods.some(segment=>segment.r===.013&&segment.z.every((x,j)=>x===a[j])))
      assert.ok(rods.some(segment=>segment.r===.014&&segment.z.every((x,j)=>x===z[j])))
    }
  }
})
