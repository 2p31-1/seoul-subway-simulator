import assert from 'node:assert/strict'
import {test} from 'node:test'
import {auditCourse,wireGeometry} from '../scripts/seoul/audit-ocs.mjs'
import {cheongdamRoofEnd,spans} from '../src/scene/bridges.ts'
import {overhead,supports} from '../src/scene/catenary.ts'
import {contactRun,gapAt,viaduct} from '../src/scene/way.ts'

function capture(course){
  const rods=[],boxes=[]
  return {course,rods,boxes,coord:(d,x,y)=>({d,x,y}),sweep(){},place(){},
    box:(key,d,x,y,w,h)=>boxes.push({key,d,x,y,w,h}),
    rod:(_,a,z,r)=>rods.push({a,z,r})}
}

for(const dir of [1,-1]){
  const c=auditCourse('K7',dir),st=c.stations.find(s=>s.stop.code==='728')
  const [bridge]=spans(c),roof=cheongdamRoofEnd(c,bridge)
  const north=dir>0?bridge.a:bridge.b,south=dir>0?bridge.b:bridge.a

  test('Both Jayang catenaries continue under the road to the Cheongdam tunnel, direction '+dir,()=>{
    // Force a streamed boundary through a dropper and through both ends
    // of the road cover. Only the actual tunnel should get a termination.
    const edges=[st.d,st.d+dir*st.half,north,roof,south,Math.round(bridge.mid/30)*30+7]
    for(let d=bridge.a+65;d<bridge.b;d+=65)edges.push(d)
    edges.sort((a,b)=>a-b)
    for(const axis of [()=>0,d=>gapAt(c,d)]){
      const b=capture(c)
      for(let i=1;i<edges.length;i++)contactRun(b,edges[i-1],edges[i],axis)
      assert.ok(!b.rods.some(r=>r.r===.066))
      assert.deepEqual(b.boxes.filter(q=>q.w===.09).map(q=>q.d),[south])
      const lines=[.013,.014,.017].map(r=>b.rods.filter(q=>q.r===r))
      for(const line of lines){
        assert.equal(line[0].a.d,edges[0])
        assert.equal(line.at(-1).z.d,edges.at(-1))
        for(let i=1;i<line.length;i++)assert.deepEqual(line[i-1].z,line[i].a)
      }
      // The feeder must clear the final roadway flange as it climbs to
      // the open frames, then pass below the steel lip of the portal.
      for(const line of lines.slice(1))for(const {a,z} of line)for(const q of [a,z]){
        if((q.d-roof)*dir<=0)assert.ok(q.y+.017<6.491)
        if(Math.abs(q.d-south)<.35)assert.ok(q.y+.017<5.485)
      }
      const drops=b.rods.filter(q=>q.r===.01)
      assert.ok(drops.length>175)
      assert.equal(new Set(drops.map(q=>q.a.d)).size,drops.length)
      for(const {a,z} of drops){
        assert.deepEqual(lines[0].find(q=>q.z.d===a.d)?.z,a)
        assert.deepEqual(lines[1].find(q=>q.z.d===z.d)?.z,z)
      }
      const tunnel=wireGeometry(c,Math.min(south,south+dir*5),Math.max(south,south+dir*5),axis)
      assert.ok(tunnel.points.length>0)
      const end=dir>0?lines[0].at(-1).z:lines[0][0].a
      const start=dir>0?tunnel.points[0]:tunnel.points.at(-1)
      assert.ok(Math.hypot(end.x-start.x,end.y-.013-start.y)<.001)
    }
  })

  test('Cheongdam bridge supports carry the wires below the highway and on the open curve, direction '+dir,()=>{
    const b=capture(c)
    viaduct(b,bridge.a,roof)
    viaduct(b,roof,bridge.b)
    let covered=0,open=0
    supports(bridge.a,bridge.b,d=>{
      const parts=b.boxes.filter(q=>q.d===d)
      for(const axis of [0,gapAt(c,d)]){
        const p=overhead(c,d,axis)
        for(const [x,y] of [[p.x,p.y+.013],[p.x,p.top],[p.feed,p.height]]){
          assert.ok(parts.some(q=>q.w<.15&&Math.abs(q.x-x)<=q.w/2&&Math.abs(q.y-y)<=q.h/2),
            'missing wire support at '+[d,x,y])
        }
      }
      const feet=parts.filter(q=>q.key==='cement')
      if(Math.abs(d-south)<.35){
        assert.equal(feet.length,0)
        assert.ok(parts.every(q=>q.y+q.h/2<5.63))
        return
      }
      if((d-roof)*dir<0){
        covered++
        assert.ok(parts.every(q=>q.y+q.h/2<6.491))
      }else{
        open++
        assert.ok(parts.filter(q=>q.y>6.5).length>=2)
      }
      assert.equal(feet.length,2)
      for(const q of feet){
        assert.ok(q.y-q.h/2<=.06)
        assert.ok(Math.min(Math.abs(q.x),Math.abs(q.x-gapAt(c,d)))-q.w/2>1.7)
      }
      const lamps=parts.filter(q=>q.key==='dim')
      assert.equal(lamps.length,2)
      assert.ok(lamps.every(q=>q.y-q.h/2>c.line.train.height+.2))
    })
    assert.equal(covered,30)
    assert.equal(open,3)
  })
}
