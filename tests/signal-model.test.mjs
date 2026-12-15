import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {railCentre} from '../src/scene/turnout.ts'
import {waysidePlan} from '../src/scene/waysidePlan.ts'
import {marker} from '../src/scene/waysideBoards.ts'
import {wayside,updateWayside,aspectFor} from '../src/scene/wayside.ts'

function course(key,dir=1){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const material=new T.MeshBasicMaterial()
const kit={has:()=>true,ownSign(){},dropSign(){},material:()=>material}

test('paired radius boards face the two approaches and report modelled cant in millimetres',()=>{
  for(const dir of [1,-1]){
    const c=course('K2',dir)
    const signs=waysidePlan(c).filter(m=>m.kind==='curve')
    assert.ok(signs.length>2)
    assert.equal(signs.length%2,0)
    for(let i=0;i<signs.length;i+=2){
      const [entry,exit]=signs.slice(i,i+2)
      assert.ok(!entry.exit&&exit.exit&&exit.d>=entry.d+48)
      assert.equal(entry.radius,exit.radius)
      const roll=c.frame((entry.d+exit.d)/2).roll
      assert.equal(entry.cant,Math.round(2000*railCentre(c.line.train.gauge)*Math.abs(Math.sin(roll))))
      assert.equal(entry.cant,exit.cant)
      for(const m of [entry,exit]){
        const faces=[]
        marker({course:c,kit,ownSign(){},box(){},pole(){},face:(...args)=>faces.push(args)},m,-2.23)
        assert.equal(faces[0][0],'kr-way-curve-'+m.radius)
        assert.equal(faces[1][0],'kr-way-cant-'+m.cant)
        assert.equal(faces[0][6],m.exit?Math.PI:0)
        assert.equal(faces[1][6],m.exit?0:Math.PI)
      }
    }
  }
})

test('urban surface and tunnel heads use their own lamp arrangements and terminal aspects',()=>{
  const c=course('K2')
  for(const tunnel of [false,true]){
    const site=waysidePlan(c).find(s=>s.kind==='signal'&&!s.signal.reverse&&s.signal.role==='block'&&c.tunnel(s.d)===tunnel)
    const b=new Batch(c,kit)
    wayside(b,site.d-.01,site.d+.01)
    b.finish()
    const lights=b.group.children.find(m=>m.geometry.type==='CircleGeometry')
    assert.equal(lights.count,tunnel?4:3)
    const sim={course:c,position:site.d,final:{index:1},target:{index:1}}
    updateWayside(b,sim)
    assert.ok(new T.Color().fromArray(lights.instanceColor.array,3).r>1)
    sim.position=site.d-c.halfTrain-50
    assert.equal(aspectFor({...site.signal,role:'home',station:1},sim),tunnel?'YY':'Y')
    b.dispose()
  }
})

test('Yongin tags and stop beacons clear the reaction rail and tilt with the track',()=>{
  for(const dir of [1,-1]){
    const c=course('Kk',dir)
    for(const kind of ['tag','stop']){
      const site=waysidePlan(c).find(s=>s.kind===kind&&!s.reverse&&Math.abs(c.frame(s.d).roll)>.001)
        ??waysidePlan(c).find(s=>s.kind===kind&&!s.reverse)
      const b=new Batch(c,kit),parts=[]
      b.box=(key,d,x,y,w,h,l,color,yaw,pitch,roll)=>parts.push({x,y,w,roll})
      wayside(b,site.d-.01,site.d+.01)
      assert.ok(parts.length>=9)
      for(const part of parts){
        assert.equal(part.roll,c.frame(site.d).roll*c.layoutSign(site.d))
        const x=Math.abs(part.x*Math.cos(part.roll)+part.y*Math.sin(part.roll))
        assert.ok(x-part.w/2>.24)
        assert.ok(x+part.w/2<c.line.train.gauge/2-.08)
      }
    }
  }
})

test('the Bupyeong signal fits outside the canted train on the four-track approach',()=>{
  const c=course('K1')
  const site=waysidePlan(c).find(s=>s.kind==='signal'&&!s.signal.reverse&&
    c.nearest(s.d).stop.name==='부평'&&c.frame(s.d).roll>.08)
  assert.ok(site)
  const b=new Batch(c,kit)
  wayside(b,site.d-.01,site.d+.01)
  b.finish()
  const head=b.group.children.find(m=>m.geometry.type==='CircleGeometry')
  assert.ok(head)
  const matrix=new T.Matrix4()
  head.getMatrixAt(0,matrix)
  const p=c.frame(site.d)
  const x=Math.abs((matrix.elements[12]-p.x)*p.dz-(matrix.elements[14]-p.z)*p.dx)
  const train=c.line.train
  const lean=train.height*Math.abs(Math.sin(p.roll))
  const end=c.bodyEdge(site.d+train.length/2,train.length/2,-1)
  assert.ok(x-.205>Math.max(end,train.width/2)+lean)
  b.dispose()
})
