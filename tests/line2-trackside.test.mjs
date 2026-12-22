import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {routeBarriers} from '../src/scene/verge.ts'
import {dangsanRail,jamsilOuter,jamsilRail,pickets} from '../src/scene/stations/line2-rails.ts'

const course=(route,dir)=>{
  const {plan,tracks}=departure(db,route,dir>0?0:db[route].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
test('bridge railings keep a fixed grid across streamed sections and stay see-through',()=>{
  for(const rail of [dangsanRail,jamsilRail,jamsilOuter]){
    const bars=(a,z)=>{
      const seen=[]
      pickets({sweep(){},box(){},coord:(d,x,y)=>new T.Vector3(x,y,d),quad:(_,p)=>seen.push(p.z)},a,z,2.6,rail)
      return seen
    }
    const whole=bars(100,220)
    assert.deepEqual([...bars(100,151.3),...bars(151.3,220)],whole)
    assert.ok(Math.abs(whole.length-120/rail.pitch)<=1)
    assert.ok(rail.width<rail.pitch/2&&rail.to>rail.from)
  }
})
test('the Seongsu branch parapets keep their side in both directions',()=>{
  const spot=(dir,style)=>{
    const c=course('K2S',dir),[st,end]=['성수','용답'].map(n=>c.stations.find(s=>s.stop.name===n))
    // The two tracks reach the junction over different lengths.
    return routeBarriers(c).filter(r=>r.style===style).map(r=>{
      const d=(r.first+r.last)/2
      return {from:(d-st.d)/(end.d-st.d),side:r.side*dir*c.layoutSign(d)}
    }).sort((p,q)=>p.from-q.from)
  }
  for(const style of ['parapet','precast','louver']){
    const out=spot(1,style),back=spot(-1,style)
    assert.equal(out.length,style==='parapet'?2:1)
    out.forEach((r,i)=>{
      assert.equal(r.side,back[i].side)
      assert.ok(Math.abs(r.from-back[i].from)<.01)
    })
  }
})
