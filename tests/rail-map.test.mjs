import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {roads} from '../src/seoul/rail-map.ts'
import {inTrough,mappedAxes,mappedEdges,mappedPlan} from '../src/scene/mapped-roads.ts'
import {platformEnd} from '../src/scene/turnout.ts'
import {gapAt} from '../src/scene/way.ts'

function run(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const shuttle={1:run('K1G',1),[-1]:run('K1G',-1)}
/** Distance along a course abreast of a point, and the offset of the point. */
function foot(c,{x,z}){
  let d=0,best=Infinity
  for(let u=0;u<c.length;u+=20){const p=c.frame(u),r=Math.hypot(p.x-x,p.z-z);if(r<best){best=r;d=u}}
  for(let i=0;i<8;i++){const p=c.frame(d);d+=(x-p.x)*p.dx+(z-p.z)*p.dz}
  const p=c.frame(d)
  return {d,off:(z-p.z)*p.dx-(x-p.x)*p.dz,y:p.y}
}

test('both shuttles run on the roads of the map, at its levels',()=>{
  for(const [dir,name] of [[1,'gwangmyeong-down'],[-1,'gwangmyeong-up']]){
    let n=0
    for(const [x,z,y] of roads[name].slice(2,-2)){
      const p=foot(shuttle[dir],{x,z})
      assert.ok(Math.abs(p.off)<.05,`${name} ${z}: ${p.off} m aside`)
      assert.ok(Math.abs(p.y-y)<.05,`${name} ${z}: ${p.y-y} m above`)
      n++
    }
    assert.ok(n>500)
  }
})
test('the opposite track is where the train of the other direction runs',()=>{
  for(const dir of [1,-1]){
    const c=shuttle[dir],other=shuttle[-dir],p=mappedPlan(c)
    let n=0
    // Between the spreading tracks at Geumcheon-gu Office and those of the hall.
    const [from,to]=dir===1?[p.a+80,p.z-600]:[p.a+600,p.z-80]
    for(let d=from;d<to;d+=25){
      const q=c.place(d,gapAt(c,d)*c.layoutSign(d)),f=foot(other,q)
      assert.ok(Math.abs(f.off)<.05,`${dir} at ${d}: ${f.off}`)
      assert.ok(Math.abs(gapAt(c,d))>=3.99,`${dir} at ${d}: tracks ${gapAt(c,d)} m apart`)
      n++
    }
    assert.ok(n>140)
  }
})
test('the junction has the same six turnouts in both directions',()=>{
  const place=c=>mappedPlan(c).points.map(p=>{
    const q=c.place(p.toe,p.main(p.toe)*c.layoutSign(p.toe))
    return [q.x,q.z]
  })
  const a=place(shuttle[1]),b=place(shuttle[-1])
  assert.equal(a.length,6);assert.equal(b.length,6)
  // Toes are searched every two metres.
  for(const [x,z] of a)assert.ok(b.some(([u,v])=>Math.hypot(u-x,v-z)<4.5),`${x},${z}`)
})
test('the link leaves the surface between the mains and has room for its walls',()=>{
  for(const dir of [1,-1]){
    const c=shuttle[dir],p=mappedPlan(c)
    assert.ok((p.mouth-p.trough)*dir>250)
    assert.ok(c.tunnel(p.mouth+dir*4)&&!c.tunnel(p.mouth-dir*4))
    assert.ok(c.surfaceLevel(p.mouth)-c.frame(p.mouth).y>6.5)
    for(let d=p.trough+dir*4;(p.mouth-d)*dir>0;d+=dir*10){
      assert.ok(inTrough(c,d))
      const gap=gapAt(c,d),near=mappedAxes(c,d)
      assert.equal(near.length,4)
      for(const x of near)assert.ok(x<-3.85||x>gap+3.85,`${dir} at ${d}: road at ${x}, gap ${gap}`)
      assert.deepEqual(mappedEdges(c,d),[0,gap])
      assert.ok(Math.abs(c.grade(d))<.0305)
    }
  }
})
test('platforms keep the length for ten cars when four stop at them',()=>{
  for(const dir of [1,-1]){
    const c=shuttle[dir]
    for(const s of c.stations){
      if(['139','P144-1'].includes(s.stop.code))continue
      const length=platformEnd(c,s,1)-platformEnd(c,s,-1)
      assert.ok(length>=210,`${s.stop.name}: ${length} m`)
      assert.ok(platformEnd(c,s,1)>s.d+c.halfTrain&&platformEnd(c,s,-1)<s.d-c.halfTrain)
    }
  }
})
