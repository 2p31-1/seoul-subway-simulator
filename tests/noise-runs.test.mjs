import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {barriers,routeBarriers} from '../src/scene/verge.ts'
import {sections,dangsan} from '../src/seoul/noise.ts'

function course(key,dir,station){
  const start=db[key].stops.findIndex(([,name])=>name===station)
  const {plan,tracks}=departure(db,key,start,dir)
  return new Course(plan.line,dir,tracks)
}

test('K2 rotation moves the cab marker, not the silver/teal changeover',()=>{
  for(const dir of [1,-1]){
    const pins=['시청','건대입구','구의'].map(station=>{
      const c=course('K2',dir,station)
      const run=routeBarriers(c).find(r=>r.style==='teal'&&r.side*dir*c.layoutSign(r.first)===-1)
      const d=dir>0?run.first:run.last
      const before=barriers(c,d-dir-.1,d-dir+.1)
      assert.ok(before.some(r=>r.side===run.side&&r.style==='silver'))
      return c.frame(d)
    })
    for(const p of pins)assert.ok(Math.hypot(p.x-pins[0].x,p.z-pins[0].z)<2)
  }
})

test('Sinnae walls follow shared Gyeongchun tracks, not the Gwangun feeder or tunnel',()=>{
  for(const key of ['Kf','KfG'])for(const dir of [1,-1]){
    const c=course(key,dir,'신내')
    const stop=c.stations.find(s=>s.stop.name==='신내')
    const at=m=>barriers(c,stop.d+dir*m-1,stop.d+dir*m+1)
    for(const [m,style] of [[300,'lowGlass'],[450,'clear'],[1500,'lime']]){
      const [r]=at(m)
      assert.equal(r.style,style)
      assert.equal(r.side*c.layoutSign(r.first),dir)
    }
    assert.deepEqual(at(1050),[])
    if(key==='KfG')assert.ok(!routeBarriers(c).some(r=>r.style==='mosaic'))
  }
})

test('line 2 branch and bridge remain separate; section export is finite',()=>{
  for(const dir of [1,-1]){
    const c=course('K2S',dir,'용답')
    assert.ok(routeBarriers(c).some(r=>r.style==='greenMesh'&&r.side*c.layoutSign(r.first)===dir))
    assert.ok(!routeBarriers(c).some(r=>r.style==='teal'))
  }
  assert.equal(dangsan[120][0],0)
  assert.ok(dangsan[226][0]<dangsan[230][0]&&dangsan[230][1]===0&&dangsan[236][2]>8)
  assert.doesNotMatch(JSON.stringify(sections),/null/)
})
