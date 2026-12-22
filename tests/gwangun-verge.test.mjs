import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gwangunCover,gwangunVerge} from '../src/scene/gwangun-verge.ts'
import {gapAt} from '../src/scene/way.ts'
import {vergeLand} from '../src/scene/verge.ts'

// Terrain keeps its rasters on the instance, as SeoulLand does.
class Land{
  level=24
  ground(){return this.level}
}

test('The switchgear house beside Gwangun University reads the terrain in both directions',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'KfG',dir===1?0:db.KfG.stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks),from=c.stations.find(s=>s.stop.name==='광운대').d
    vergeLand.set(c,new Land())
    const b=new Batch(c,{has:()=>false})
    let boxes=0
    b.box=()=>{boxes++}
    const d=from+dir*985
    gwangunVerge(b,d-30,d+30)
    assert.ok(boxes>40,`${dir}: ${boxes}`)
  }
})

test('The teal track cover stands on one side only and clear of the running line',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'KfG',dir===1?0:db.KfG.stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks),from=c.stations.find(s=>s.stop.name==='광운대').d
    const b=new Batch(c,{has:()=>false,material:()=>({})}),d=from+dir*1300
    assert.equal([1,-1].filter(s=>gwangunCover(c,d,s)).length,1)
    assert.equal([1,-1].some(s=>gwangunCover(c,from+dir*1600,s)),false)
    const side=[1,-1].find(s=>gwangunCover(c,d,s)),gap=gapAt(c,d)
    let posts=0
    b.box=(key,u,x,y,w,h)=>{
      if(h>6)posts++
      assert.ok(side>0?x-gap>3:x<-3,`${dir}: ${x}`)
    }
    b.sweep=b.rod=()=>{}
    gwangunVerge(b,d-30,d+30)
    assert.ok(posts>5)
  }
})
