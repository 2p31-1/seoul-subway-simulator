import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Simulation} from '../src/simulation.ts'
import {Batch} from '../src/scene/geometry.ts'
import {aspectFor,wayside,updateWayside} from '../src/scene/wayside.ts'
import {waysidePlan} from '../src/scene/waysidePlan.ts'

const kit={material:()=>new T.MeshBasicMaterial(),has:()=>true,ownSign(){},dropSign(){}}
const index=name=>db.K1.stops.findIndex(s=>s[1]===name)
const home=(c,target,reverse=false)=>waysidePlan(c).find(p=>p.kind==='signal'&&p.signal.role==='home'&&
  p.signal.reverse===reverse&&p.signal.station===target.index).signal

function trip(dir,type,others=[]){
  const j=index('부개')
  const rows=[[j-dir,0,100],[j,180,210],[j+dir,300,0]]
  const run=['PLAYER',type,'K1',dir,rows]
  const {plan,tracks}=departure(db,'K1',j-dir,dir,{day:0,at:0,run,runs:[run,...others]})
  const c=new Course(plan.line,dir,tracks)
  const sim=new Simulation(c,plan,'drive')
  const h=home(c,sim.target)
  sim.position=h.d-c.halfTrain-30
  sim.phase='driving'
  return {c,sim,h}
}

test('Local and express heads both use Y/R/G, keeping their own proceed tint in either running direction',()=>{
  for(const dir of [1,-1])for(const type of ['일반','급행']){
    const {c,sim,h}=trip(dir,type)
    assert.equal(aspectFor(h,sim),'G')
    const b=new Batch(c,kit)
    wayside(b,h.d-.01,h.d+.01)
    b.finish()
    updateWayside(b,sim)
    const lamps=b.group.children.find(m=>m.geometry.type==='CircleGeometry')
    assert.equal(lamps.count,6)
    const colour=i=>new T.Color().fromArray(lamps.instanceColor.array,i*3)
    const fast=type==='급행'
    for(const i of [0,1,3,4])assert.ok(colour(i).g<.1)
    assert.ok(colour(2).g>1&&colour(5).g>1)
    assert.ok(colour(fast?2:5).b>colour(fast?5:2).b)
    sim.position=h.d
    updateWayside(b,sim)
    assert.ok(colour(1).r>1&&colour(2).g<.1&&colour(5).g>1)
    b.dispose()
  }
})

test('A booked leading train occupies its own road, clearing to caution in the next block and then proceed',()=>{
  const j=index('부개')
  const calls=[[j-1,0,10],[j,95,130],[j+1,220,245],[j+2,330,0]]
  const {sim,h}=trip(1,'일반',[['LOCAL','경원 급행','K1',1,calls],['FAST','급행','K1',1,[[j-1,0,210],[j,280,0]]]])
  assert.equal(sim.plan.service.runs,undefined)
  assert.equal(sim.plan.service.signalTrains.length,2)
  sim.elapsed=110-sim.plan.service.start
  assert.equal(aspectFor(h,sim),'R')
  assert.equal(aspectFor(h,sim,true),'G')
  const next=(h.end+h.following)/2
  const fraction=(next-sim.target.d)/(sim.final.d-sim.target.d)
  sim.elapsed=130+90*fraction-sim.plan.service.start
  assert.equal(aspectFor(h,sim),'Y')
  sim.elapsed=280-sim.plan.service.start
  assert.equal(aspectFor(h,sim),'G')
  assert.equal(aspectFor(h,sim,true),'R')
})

test('An ordinary stop does not demand caution on the metro, another KORAIL branch or an ATP line',()=>{
  for(const key of ['K2','K1S','Kd','Kc']){
    const start=key==='Kd'?db.Kd.stops.findIndex(s=>s[1]==='송도'):0
    const {plan,tracks}=departure(db,key,start,1)
    const c=new Course(plan.line,1,tracks)
    const sim=new Simulation(c,plan,'drive')
    const h=home(c,sim.target)
    assert.equal(aspectFor(h,sim),'G',key)
    const reverse=home(c,sim.target,true)
    const d=(reverse.d+reverse.end)/2
    sim.plan.service={start:120,opposing:[[[d+125,10,20],[d,110,140],[d-125,180,200]]]}
    assert.equal(aspectFor(reverse,sim),'R',key)
    assert.equal(aspectFor(h,sim),'G',key)
  }
})
