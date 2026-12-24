import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {noiseRuns} from '../src/seoul/noise.ts'
import {Batch} from '../src/scene/geometry.ts'
import {trackSection} from '../src/scene/way.ts'

for(const dir of [1,-1])test('the plain parapet stops where the picket fence starts, direction '+dir,()=>{
  const {plan,tracks}=departure(db,'Kk',dir===1?0:db.Kk.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks)
  const run=noiseRuns(c,{}).find(r=>r.style==='picketFence')
  assert.ok(run&&run.last-run.first>400)
  const walls=[],sweep=Batch.prototype.sweep
  Batch.prototype.sweep=function(key,a,z,points,...rest){
    const top=Math.max(...points.map(p=>p[1]))
    if(key==='cement'&&Math.abs(top-1.14)<.001&&Math.sign(points[0][0])===run.side)walls.push([a,z])
    return sweep.call(this,key,a,z,points,...rest)
  }
  const kit={tile:new Proxy({},{get:()=>1}),has:k=>k!=='Seoul foliage',material:()=>new T.MeshBasicMaterial(),ownSign(){},dropSign(){},sign(){},keep:x=>x,set:k=>k,remove(){},add(){}}
  for(const end of [run.first,run.last]){
    const a=Math.floor(end/60)*60
    trackSection(c,kit,a,a+60)
  }
  Batch.prototype.sweep=sweep
  assert.ok(walls.length)
  for(const [a,z] of walls)assert.ok(z<=run.first+.01||a>=run.last-.01,`${a} ${z}`)
})
