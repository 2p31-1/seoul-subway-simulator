import assert from 'node:assert/strict'
import {test} from 'node:test'
import {audit,auditCourse,cuts,wireGeometry} from '../scripts/seoul/audit-ocs.mjs'
import {gapAt} from '../src/scene/way.ts'

for(const dir of [1,-1]){
  test('Contact profiles meet at portals, station roofs, Cheongdam and Gwangmyeong '+dir,()=>{
    for(const key of ['K1D','K1G','K4','K7','K9','Kd','Ke','Kf','Kg']){
      const c=auditCourse(key,dir)
      const edges=cuts(c)
      for(let i=1;i<edges.length-1;i++){
        const d=edges[i]
        // A cell can begin less than a metre from the exact zone boundary,
        // inside the rounding error of the two-metre simulation grid.
        const start=Math.max(edges[i-1],d-.12),end=Math.min(edges[i+1],d+.12)
        for(const axis of [()=>0,q=>gapAt(c,q)]){
          const p=wireGeometry(c,start,d,axis).points.at(-1)
          const q=wireGeometry(c,d,end,axis).points[0]
          const label=key+' at '+d+' / '+axis(d)
          assert.ok(Math.hypot(p.x-q.x,p.y-q.y,p.d-q.d)<.001,label)
          const roll=c.frame(d).roll*c.layoutSign(d)
          const height=q.y*Math.cos(roll)-(q.x-axis(d))*Math.sin(roll)
          assert.ok(Math.abs(height-c.line.train.wire)<.001,label)
        }
      }
    }
  })
  test('Line 9 tunnel clamps and both collector strips follow the canted running road '+dir,()=>{
    const report=audit(auditCourse('K9',dir))
    assert.ok(report.clips>7000&&report.poles>25)
    assert.equal(report.misses,0)
    assert.equal(report.gaps,0)
    assert.ok(report.shoe.mm<12)
    assert.ok(report.clip.mm<1&&report.height.mm<1&&report.pole.mm<1)
  })
}
test('An unelectrified roof is excluded from overhead contact counts',()=>{
  assert.equal(audit(auditCourse('Kj',1)).overhead,false)
})
