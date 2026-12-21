import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Simulation} from '../src/simulation.ts'

function circuit(start,dir){
  const {plan,tracks}=departure(db,'K2',start,dir)
  return {course:new Course(plan.line,dir,tracks),plan}
}

for(const dir of [1,-1])test('K2 platforms and automatic stops survive every loop rotation '+dir,()=>{
  const {course:base}=circuit(0,dir)
  const count=base.stations.length-1
  for(let start=0;start<count;start++){
    const {course:c,plan}=circuit(start,dir)
    const name=db.K2.stops[start][1]
    assert.equal(c.stations[0].stop.name,name)
    assert.equal(c.stations.at(-1).stop.name,name)
    assert.ok(Math.abs(c.length-base.length)<1e-6)
    const origin=dir===1?start:count-start
    for(let i=0;i<count;i++){
      const j=(origin+i)%count
      const [s,t]=[c.stations[i],base.stations[j]]
      assert.equal(s.stop.code,t.stop.code)
      assert.equal(s.side,t.side)
      assert.equal(c.tunnel(s.d),base.tunnel(t.d))
      const gap=c.stations[i+1].d-s.d,reference=base.stations[j+1].d-t.d
      assert.ok(Math.abs(gap-reference)<1e-6,name+' → '+s.stop.name)
    }
    const ref=base.frame(base.stations[origin].d)
    for(const d of [0,c.length]){
      const p=c.frame(d)
      assert.ok(Math.hypot(p.x-ref.x,p.z-ref.z)<.15,name+' platform centre')
      assert.ok(Math.hypot(p.dx-ref.dx,p.dz-ref.dz)<.005,name+' tangent')
    }
    const sim=new Simulation(c,plan,'ride')
    while(sim.elapsed<12000&&sim.phase!=='end'){
      sim.step(1)
      if(sim.doors)assert.equal(sim.speed,0)
    }
    assert.equal(sim.phase,'end',name)
    assert.equal(sim.results.length,count)
    assert.ok(sim.results.every(r=>!r.corrected&&Math.abs(r.error)<.15),name)
  }
})
