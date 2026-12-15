import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Simulation} from '../src/simulation.ts'
import {DriveGuide} from '../src/seoul/drive-guide.ts'
import {formatTime} from '../src/seoul/service.ts'

const network=seoulNetwork(db)
const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K9-0.bin',import.meta.url))))
function trip(key,name,dir=1,number){
  const index=network[key].stops.findIndex(st=>st.name===name)
  const booking=number?{run:runs.find(r=>r[0]===number),runs,at:0,day:0}:undefined
  const {plan,tracks}=departure(db,key,index,dir,booking)
  const sim=new Simulation(new Course(plan.line,dir,tracks),plan,'drive')
  return {sim,guide:new DriveGuide(sim)}
}

test('9호선 time targets use the actual pass rows on both tracks and keep the K9X offset',()=>{
  for(const key of ['K9','K9X'])for(const [origin,dir,id] of [['김포공항',1,'E9504'],['중앙보훈병원',-1,'E9501']]){
    const {sim,guide}=trip(key,origin,dir,id)
    const rows=runs.find(r=>r[0]===id)[4]
    const target=sim.target
    assert.ok(target.index>sim.current.index+1)
    for(let i=sim.current.index+1;i<target.index;i++){
      const station=sim.course.stations[i]
      const row=rows.find(([index])=>index===station.i+Number(key==='K9X'))
      assert.equal(row[1],0)
      assert.equal(sim.plan.service.times[station.i],undefined)
      assert.deepEqual(guide.read(sim.serviceTime+600).pass,{
        name:station.stop.name,distance:station.d-sim.position,time:row[2],basis:'목표'
      })
      sim.position=station.d
    }
    assert.equal(guide.read(sim.serviceTime).pass,undefined)
    assert.equal(sim.target,target)
  }
})

test('missing pass times use the fraction of the booked leg, including midnight',()=>{
  const {sim,guide}=trip('K9X','김포공항',1,'E9504')
  const station=sim.course.stations[sim.current.index+1]
  delete sim.plan.service.passTimes
  sim.plan.service.times[sim.current.i]=[sim.current.i,0,86390]
  sim.plan.service.times[sim.target.i]=[sim.target.i,170,200]
  const expected=Math.round(86390+180*(station.d-sim.current.d)/(sim.target.d-sim.current.d))
  sim.position+=200
  const result=guide.read(86400).pass
  assert.equal(result.basis,'추정')
  assert.equal(result.time,expected)
  assert.match(formatTime(result.time),/^00:00:/)
  assert.equal(guide.read(86500).pass.time,result.time)
})

test('free express shows an ETA and advances the pass point independently of the next stop',()=>{
  const {sim,guide}=trip('K9X','김포공항')
  const start=guide.read(43200).pass
  assert.equal(start.basis,'예상')
  assert.ok(Number.isFinite(start.time)&&start.time>43200)
  assert.equal(guide.read(43260).pass.time,start.time+60)
  sim.position=sim.course.stations[1].d
  assert.equal(guide.read(43200).pass.name,'신방화')
  sim.position=sim.course.stations[2].d
  assert.equal(guide.read(43200).pass,undefined)
  assert.equal(sim.target.stop.name,'마곡나루')
  assert.equal(trip('K9','김포공항').guide.read(43200).pass,undefined)
})

test('changes match the actual speed sample, coalesce curve steps and survive a backward seek',()=>{
  const limit=d=>d<401?100:80
  const sim={
    course:{limit},current:{index:0},target:{index:1,d:1800},final:{d:1800},
    position:0,speed:27,phase:'driving',derailRisk:0,
    get lineSpeed(){return limit(this.position)},
    derailLimitAt(d){return d>=501&&d<601?d<551?65:55:limit(d)}
  }
  const guide=new DriveGuide(sim)
  assert.deepEqual(guide.read(0).next,{kind:'line',limit:80,distance:401,decelerate:false})
  sim.position=395
  assert.equal(guide.read(0).next.decelerate,true)
  sim.position=401
  assert.equal(guide.read(0).limit,80)
  assert.deepEqual(guide.read(0).next,{kind:'curve',limit:55,distance:150,decelerate:true})
  sim.position=551
  assert.equal(guide.read(0).next,undefined)
  sim.position=400.1
  assert.equal(guide.read(0).next.limit,80)
})

test('terminal protection takes precedence down to zero and never suggests departure',()=>{
  const {sim,guide}=trip('Kd','신포')
  sim.phase='driving'
  sim.position=sim.final.d-100
  sim.speed=19
  assert.equal(guide.read(0).limit,sim.terminalSignal.limit)
  assert.equal(guide.read(0).next.kind,'stop')
  assert.equal(guide.read(0).next.limit,0)
  assert.equal(guide.read(0).next.distance,100)
  sim.step(1/60)
  assert.equal(guide.read(0).signal.braking,true)
  sim.position=sim.final.d
  sim.derailRisk=.1
  assert.equal(guide.read(0).limit,0)
  assert.equal(guide.read(0).next.distance,0)
  assert.equal(guide.read(0).pass,undefined)
})
