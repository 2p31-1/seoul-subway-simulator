import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {seoulNetwork,departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Simulation} from '../src/simulation.ts'

const net=seoulNetwork(db)
test('Seoul main lines, branches, extensions and rolling stock',()=>{
  const stations=new Set()
  for(const line of Object.values(net)){
    assert.equal(line.train.gauge,1.435)
    assert.ok(line.train.doors.length>=2)
    assert.ok(line.home>=0)
    if(line.code.startsWith('K1'))for(const stop of line.stops)stations.add(stop.name)
  }
  assert.equal(stations.size,102)
  for(const name of ['연천','청산','인천','수원','천안','탕정','신창','광명','서동탄'])assert.ok(stations.has(name))
  assert.deepEqual(Object.values(db).slice(0,15).map(r=>r.stops.length),[65,80,49,7,44,5,5,44,51,49,46,40,53,24,38])
})
for(const [key,line] of Object.entries(net))for(const dir of [1,-1]){
  test(key+' '+dir+' full automated run',()=>{
    const start=key==='K2'?21:dir===1?0:line.stops.length-1
    const {plan,tracks}=departure(db,key,start,dir)
    const c=new Course(plan.line,dir,tracks)
    const sim=new Simulation(c,plan,'ride')
    for(let d=0;d<=c.length;d+=2)assert.ok(Math.abs(c.grade(d))<=(/^K[14c-io]/.test(key)?.030:.035))
    for(const [i,[d,tunnel]] of c.track.zones.entries()){
      if(!i)continue
      const [prev,wasTunnel]=c.track.zones[i-1]
      assert.ok(d>prev)
      assert.notEqual(tunnel,wasTunnel)
      const station=c.nearest(d)
      assert.ok(Math.abs(station.d-d)>station.half,station.stop.name)
    }
    for(const s of c.stations){
      assert.ok(Math.abs(c.chainage(s.d)-s.stop.d)<.01)
      const p=c.frame(s.d)
      assert.ok(Math.hypot(p.x-s.stop.x,p.z-s.stop.y)<180,s.stop.name)
      assert.ok(Number.isFinite(p.y))
      assert.ok(!s.index||s.d-c.stations[s.index-1].d>250)
    }
    if(key==='K2')assert.equal(sim.final.stop.name,'강남')
    if(key==='K6')assert.deepEqual(sim.calls.slice(dir===1?0:-7,dir===1?7:undefined).map(s=>s.stop.name),['응암','역촌','불광','독바위','연신내','구산','응암'])
    if(key==='K9X')assert.equal(sim.calls.length,16)
    while(sim.elapsed<24000&&sim.phase!=='end'){
      sim.step(1)
      assert.equal(sim.doors*sim.speed,0)
    }
    assert.equal(sim.phase,'end',sim.current.stop.name)
    assert.equal(sim.results.length,sim.calls.length-1)
    assert.ok(sim.results.every(r=>!r.corrected&&Math.abs(r.error)<.15))
  })
}
