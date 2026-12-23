import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {wallPattern} from '../src/scene/stations/wall-patterns.ts'
import {Station} from '../src/scene/station.ts'

function platform(route,id,dir){
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks)
  const st=c.stations.find(p=>p.stop.code===id)
  const kit={material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}}
  const model=new Station(c,kit,st,{},null,{})
  const solids=[],sweeps=[],b=model.batch
  b.add=b.rod=b.quad=()=>{}
  b.pole=(key,d,x,y,r,h,color)=>solids.push({shape:'round',key,d,x,y,w:2*r,h,color})
  b.place=(shape,key,d,x,y,w,h,l,color)=>solids.push({shape:key==='post-tile-flat'?'square':'round',key,d,x,y,w,h,color})
  b.box=(key,d,x,y,w,h,l,color)=>solids.push({shape:'square',key,d,x,y,w,h,l,color})
  // Tiled posts carry their size in their own shape.
  b.place=(shape,key,d,x,y,w,h,l,color)=>solids.push({shape:key==='post-tile'?'round':'square',key,d,x,y,w,h,l,color})
  b.sweep=(key,a,z,points,color)=>sweeps.push({key,a,z,points,color})
  model.platform()
  if(!model.outdoor){
    model.furniture()
    model.canopy()
  }
  return {model,solids,sweeps}
}

for(const dir of [1,-1]){
  test('surveyed posts, finishes and fixtures follow each platform in direction '+dir,()=>{
    for(const [route,id,light] of [
      ['K1','126','disc'],['K1','129','line'],['K2','216','cross'],['K2','218','cross'],['K2','219','panel']
    ]){
      const {model,solids,sweeps}=platform(route,id,dir)
      const {survey,aprons,y,floor}=model
      assert.equal(survey.lights,light)
      if(survey.floor!=null)assert.ok(sweeps.some(s=>s.key===(model.finish.floor?'line2-'+model.finish.floor:'paving')&&s.color===survey.floor))
      const tile=wallPattern(route,id,0)?.tile??survey.tile
      if(tile!=null)assert.ok(sweeps.some(s=>s.color===tile))
      if(survey.postColor!=null){
        const posts=solids.filter(p=>/^(base|steel|post-tile)/.test(p.key)&&p.h===y-floor&&p.color===survey.postColor)
        assert.ok(posts.length>0)
        assert.ok(posts.every(p=>p.shape===(survey.round?'round':'square')))
      }
      const slats=sweeps.filter(s=>s.key==='base'&&s.points[0][1]===y+.19)
      const grid=solids.filter(p=>p.key==='base'&&p.y===y+.11)
      assert.equal(slats.length>0,!!(survey.louver||survey.mesh))
      assert.equal(grid.length>0,!!survey.mesh)
      const lamps=solids.filter(p=>p.key==='lamp'&&p.y===y-.26)
      assert.ok(lamps.length)
      for(const {shape,w,l,x} of lamps){
        assert.ok(aprons.some(p=>x-w/2>=p.left&&x+w/2<=p.right))
        assert.equal(shape==='round'?'disc':w===l?'panel':w>l?'cross':'line',light)
      }
    }
  })
  test('Dangsan keeps the slab continuous between its outside stairs in direction '+dir,()=>{
    const {model,sweeps}=platform('K2','237',dir)
    const floor=sweeps.filter(s=>s.key==='dangsan-floor')
    for(const {points} of floor)for(let i=1;i<points.length;i++)assert.ok(points[i][0]>=points[i-1][0])
    assert.equal(sweeps.filter(s=>s.key==='ribs').length,2)
    assert.equal(floor.length,2)
    for(const {left,right} of model.aprons){
      assert.ok(floor.some(s=>s.a===model.a&&s.z===model.z&&s.points[0][0]===left&&s.points.at(-1)[0]===right))
      assert.ok(sweeps.some(s=>s.key==='cement'&&s.a===model.a&&s.z===model.z&&
        s.points[0][0]===left&&s.points.some(([x,y])=>x===right&&y===-1.36)))
    }
  })
}
