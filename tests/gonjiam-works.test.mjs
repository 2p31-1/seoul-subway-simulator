import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gonjiamWorks,worksSite} from '../src/scene/stations/gonjiam-works.ts'

test('the works past Gonjiam stand clear of the line and on one spot for both directions',()=>{
  const middles=[1,-1].map(dir=>{
    const {plan,tracks}=departure(db,'Kh',dir>0?0:db.Kh.stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks),{st,d}=worksSite(c)
    const b=new Batch(c,{tile:{},has:()=>true,material:()=>new T.MeshBasicMaterial(),keep:x=>x,set(){}})
    const box=new T.Box3(),quad=b.quad.bind(b)
    b.quad=(key,...q)=>{
      for(const v of q.slice(0,4)){
        box.expandByPoint(v)
        let best=Infinity
        for(let t=850;t<=1480;t+=4){const p=c.frame(d(t));best=Math.min(best,Math.hypot(v.x-p.x,v.z-p.z))}
        assert.ok(best>9.5,best+'')
      }
      return quad(key,...q)
    }
    const lo=Math.min(d(850),d(1480)),hi=Math.max(d(850),d(1480))
    // Streaming sections must not repeat or drop a building.
    for(let a=lo;a<hi;a+=60)gonjiamWorks(b,a,Math.min(hi,a+60))
    assert.ok(!box.isEmpty()&&st.stop.code==='K415')
    return box.getCenter(new T.Vector3())
  })
  assert.ok(Math.hypot(middles[0].x-middles[1].x,middles[0].z-middles[1].z)<6,JSON.stringify(middles))
})
