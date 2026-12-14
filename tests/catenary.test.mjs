import assert from 'node:assert/strict'
import {test} from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {aerial,overhead,support,supports} from '../src/scene/catenary.ts'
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

test('single-line poles keep their geographic side and terminate both overhead auxiliaries',()=>{
  for(const dir of [-1,1]){
    const {tracks,plan}=departure(db,'K1',1,dir)
    const c=new Course(plan.line,dir,tracks)
    const sections=c.track.sections.filter(s=>s.single)
    assert.equal(sections.length,4)
    for(const {single:[start,end]} of sections){
      const d=Math.ceil(start/30)*30+32
      assert.ok(d+30<end)
      const poles=[],rods=[]
      const b={course:c,coord:(u,x,y)=>[u,x,y],
        rod:(_,a,z,r)=>rods.push({a,z,r}),box(){},
        place:(_shape,_mat,u,x,y,w,h)=>{if(h>6)poles.push([u,x])}}
      for(const u of [d,d+30])support(b,u,[0],-2.41,2.41)
      assert.deepEqual(poles,[[d,-dir*2.41],[d+30,-dir*2.41]])
      const spans=[d,d+2.3,d+10,d+28.8,d+30]
      for(let j=1;j<spans.length;j++)aerial(b,spans[j-1],spans[j],()=>0)
      for(const r of [.017,.012]){
        const wires=rods.filter(rod=>rod.r===r)
        assert.equal(wires.length,8)
        for(const p of [wires[0].a,wires.at(-1).z]){
          assert.equal(Math.sign(p[1]),-dir)
          assert.ok(rods.some(rod=>rod.r!==r&&rod.z.every((x,j)=>Math.abs(x-p[j])<1e-5)))
        }
        for(let j=1;j<wires.length;j++)assert.deepEqual(wires[j-1].z,wires[j].a)
      }
      for(const u of [start,end]){
        const before=overhead(c,u-.001,0),after=overhead(c,u+.001,0)
        assert.ok(Math.abs(before.feed-after.feed)<.001)
        assert.ok(Math.abs(before.height-after.height)<.001)
      }
    }
  }
})
