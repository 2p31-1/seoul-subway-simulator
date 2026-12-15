import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {departures} from '../src/seoul/service.ts'
import {Dispatch,estimate} from '../src/seoul/dispatch.ts'
import {Simulation} from '../src/simulation.ts'
import {Course} from '../src/course.ts'

function play(key,dir=1,start=0,booking){
  const {plan,tracks}=departure(db,key,start,dir,booking)
  return new Simulation(new Course(plan.line,dir,tracks),plan,'drive')
}
const lock=s=>{s.useDoor();s.step(4.5);assert.equal(s.phase,'closed')}
test('ATO runs for one stop after door lock, hands back at arrival and disengages on intervention',()=>{
  for(const k of ['K1','K3','K4','Kc','Kd'])assert.equal(play(k).atoAvailable,false)
  for(const k of ['K2','K2D','K5','K5M','K6','K7','K8','K9','K9X','Ka','Kb','Ke','Kg','Kj','Kk','Kl','Km','Kn']){
    const s=play(k)
    s.operateATO()
    assert.ok(!s.ato)
    lock(s)
    s.setNotch(-9);s.operateATO()
    assert.ok(!s.ato)
    s.setNotch(0);s.operateATO()
    s.step(6)
    assert.ok(s.ato&&s.speed>0,k)
    for(let i=0;i<600&&s.phase==='driving';i++)s.step(1)
    assert.equal(s.phase,'stopped',k)
    assert.ok(!s.ato&&s.results[0].automatic&&Math.abs(s.lastError)<.15,k)
    s.useDoor();s.step(3)
    if(s.phase==='end')continue
    lock(s);s.operateATO();s.step(5);s.setNotch(-9);s.step(1)
    assert.equal(s.notch,-9);assert.ok(!s.ato)
  }
})
test('Timetable estimates respect dwell, terminal endpoints and both directions through City Hall',()=>{
  for(const dir of [1,-1]){
    const a=dir>0?42:0,b=42-a
    const run=['S21','일반','K2',dir,[[a,85000,85100],[b,85200,85230]]]
    assert.equal(estimate(run,84999,43),undefined)
    assert.equal(estimate(run,85050,43),a)
    assert.equal(estimate(run,85150,43),42.5)
    assert.equal(estimate(run,85230,43),b)
    assert.equal(estimate(run,85231,43),undefined)
  }
})
test('Scheduled dispatch holds for departure and displays canonical stations on a rotated loop',async()=>{
  const net=seoulNetwork(db)
  const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K2-0.bin',import.meta.url)))).filter(r=>r[2]==='K2')
  for(const dir of [1,-1]){
    const index=21
    const ticket=departures(runs,'K2',index,dir,0).find(b=>b.run[4][b.at][2]>=28800)
    const s=play('K2',dir,index,ticket)
    const d=new Dispatch(s,net)
    await d.load(s)
    const data=d.update(s)
    assert.ok(data.others.length>10)
    assert.equal(data.position,index)
    assert.equal(data.calls[0].name,net.K2.stops[index].name)
    assert.ok(data.others.every(o=>o.number!==data.number&&o.position>=0&&o.position<43))
    lock(s);s.operateATO();s.step(4)
    assert.equal(s.phase,'closed')
    s.step(5)
    assert.equal(s.phase,'driving')
    assert.ok((d.update(s).position-index)*dir>0)
  }
})
test('Both Line 5 branches share approaching trains up to Gangdong without offering false destinations',async()=>{
  const {corridorRuns}=await import('../src/seoul/service.ts')
  for(const day of [0,1]){
    const all=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K5-'+day+'.bin',import.meta.url))))
    for(const key of ['K5','K5M']){
      const runs=corridorRuns(all,key),boardable=all.filter(r=>r[2]===key)
      assert.equal(db[key].stops[38][1],'강동')
      assert.equal(new Set(runs.map(r=>r[0])).size,runs.length)
      assert.ok(runs.length>boardable.length+100)
      for(const r of runs.filter(r=>r[2]!==key)){
        assert.ok(r[4].every(([id])=>id<=38))
        const end=r[4].at(-1)
        assert.equal(estimate(r,(end[2]||end[1])+1,0),undefined)
      }
      for(const dir of [1,-1]){
        const choices=departures(runs,key,15,dir,day)
        assert.equal(choices.length,departures(boardable,key,15,dir,day).length)
        assert.ok(choices.every(b=>b.run[2]===key))
      }
    }
  }
})
test('Reverse Line 6 uses the last trunk segment before entering the one-way loop',()=>{
  const s=play('K6',-1,9)
  const d=new Dispatch(s,seoulNetwork(db))
  const steps=s.course.stations
  const at=i=>steps.find(p=>p.i===i).d
  s.position=(at(7)+at(6))/2
  assert.ok(Math.abs(d.update(s).position-6.5)<1e-6)
  assert.equal(d.update(s).markerDir,-1)
  s.position=(at(6)+at(5))/2
  assert.ok(Math.abs(d.update(s).position-.5)<1e-6)
  assert.equal(d.update(s).markerDir,1)
  assert.deepEqual(d.update(s).itinerary.slice(-7),['응암','역촌','불광','독바위','연신내','구산','응암'])
})
