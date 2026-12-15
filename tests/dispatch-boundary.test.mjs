import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {corridorRuns} from '../src/seoul/service.ts'
import {Dispatch,estimate} from '../src/seoul/dispatch.ts'
import {serviceClock} from '../src/seoul/calendar.ts'
import {Simulation} from '../src/simulation.ts'
import {Course} from '../src/course.ts'

const net=seoulNetwork(db)
const file=path=>readFileSync(new URL('../public/'+path.replace(/^\//,''),import.meta.url))
const schedule=(key,day)=>JSON.parse(gunzipSync(file('/data/service/'+key.slice(0,2)+'-'+day+'.bin')))
function play(key,booking){
  const {plan,tracks}=departure(db,key,booking?.run[4][0][0]??0,booking?.run[3]??1,booking)
  const sim=new Simulation(new Course(plan.line,plan.dir,tracks),plan,'drive')
  return {sim,panel:new Dispatch(sim,net)}
}

test('weekday and holiday markers meet each call and cross every segment in order',()=>{
  for(let line=2;line<=8;line++)for(const day of [0,1]){
    const raw=schedule('K'+line,day)
    for(const key of new Set(raw.map(r=>r[2]))){
      const loop=key==='K2'?net.K2.stops.length-1:0
      for(const run of corridorRuns(raw,key)){
        const [number,,,dir,rows]=run
        for(const [j,[i,arr,dep]] of rows.entries()){
          assert.equal(estimate(run,arr||dep,loop),i,number)
          if(dep)assert.equal(estimate(run,dep,loop),i,number)
          if(!j)continue
          const [prev,,start]=rows[j-1]
          const middle=loop?(prev+dir*.5+loop)%loop:(prev+i)/2
          assert.equal(estimate(run,(start+(arr||dep))/2,loop),middle,number)
        }
      }
    }
  }
})

test('Seoul holidays switch at 03:00 KST including election and substitute dates',()=>{
  const clock=(date,time='03:00:00')=>serviceClock(Date.parse(date+'T'+time+'+09:00')/1000)
  for(const date of ['2026-05-01','2026-06-03','2026-07-17','2026-09-24','2027-01-01','2027-09-14']){
    assert.deepEqual(clock(date,'02:59:59'),{day:0,now:97199},date)
    assert.deepEqual(clock(date),{day:1,now:10800},date)
  }
  for(const date of ['2026-02-18','2026-03-02','2026-05-25','2026-08-17','2026-10-05',
    '2027-02-09','2027-05-03','2027-05-13','2027-07-19','2027-08-16','2027-10-04','2027-10-11','2027-12-27'])
    assert.equal(clock(date).day,1,date)
  for(const date of ['2026-06-04','2026-09-28','2027-06-07','2028-05-01'])
    assert.equal(clock(date).day,0,date)
  assert.deepEqual(clock('2026-06-04','00:00:00'),{day:1,now:86400})
  for(const [year,total] of [[2026,120],[2027,119]]){
    let count=0
    for(let i=0;i<365;i++)count+=serviceClock(Date.UTC(year,0,1+i)/1000).day
    assert.equal(count,total)
  }
})

test('free driving keeps Friday trains past midnight and changes days at 03:00 KST',async t=>{
  t.mock.method(globalThis,'fetch',async path=>new Response(file(path)))
  const {sim,panel}=play('K2')
  sim.environmentStart=Date.parse('2026-12-11T23:59:59+09:00')
  await panel.load(sim)
  assert.equal(panel.update(sim).now,86399)
  sim.elapsed=1
  const atMidnight=panel.update(sim)
  assert.equal(atMidnight.now,86400)
  assert.ok(atMidnight.others.some(o=>o.number==='S2494'&&o.position===1&&o.stopped))
  sim.elapsed=10800
  assert.equal(panel.update(sim).now,97199)
  sim.elapsed++
  assert.equal(panel.update(sim).now,10800)
  assert.equal(panel.update(sim).others.length,0)
  sim.elapsed=8*3600+1
  const morning=day=>corridorRuns(schedule('K2',day),'K2')
    .filter(r=>r[4][0][2]<=28800&&r[4].at(-1)[1]>=28800).map(r=>r[0])
  assert.deepEqual(panel.update(sim).others.map(o=>o.number),morning(1))
  // Changing the environment can leave the wall-clock second unchanged.
  sim.environmentStart=Date.parse('2026-12-13T23:59:59+09:00')
  assert.deepEqual(panel.update(sim).others.map(o=>o.number),morning(0))
  sim.environmentStart=Date.parse('2026-12-24T23:59:59+09:00')
  assert.deepEqual(panel.update(sim).others.map(o=>o.number),morning(1))
  assert.equal(panel.update(sim).delaySeconds,undefined)
})

test('a holiday booking ignores the free-drive clock and isolates branches on both lines',async()=>{
  for(const key of ['K2S','K2D','K5','K5M']){
    const runs=schedule(key,1),visible=corridorRuns(runs,key)
    const run=runs.find(r=>r[2]===key&&r[4][0][2]>=28800&&r[4][0][2]<30000)
    const {sim,panel}=play(key,{run,runs,day:1,at:0})
    sim.environmentStart=Date.parse('2026-12-14T00:30:00+09:00')
    await panel.load(sim)
    const {others,now}=panel.update(sim)
    assert.equal(now,Math.floor(sim.serviceTime))
    const expected=visible.filter(r=>r[0]!==run[0]&&(r[4][0][1]||r[4][0][2])<=now&&
      (r[4].at(-1)[2]||r[4].at(-1)[1])>=now)
    assert.ok(expected.length>0)
    assert.deepEqual(others.map(o=>o.number),expected.map(r=>r[0]),key)
    for(const [i,train] of others.entries()){
      assert.ok(train.position>=0&&train.position<net[key].stops.length)
      if(expected[i][2]!==key)assert.ok(train.position<=38)
    }
  }
})

test('an express passing a station is never marked as dwelling at its pass time',async()=>{
  const runs=schedule('K4',0),express=runs.find(r=>r[0]==='K4402')
  const run=runs.find(r=>r[0]!==express[0]&&r[4][0][2]<23700&&r[4].at(-1)[1]>24180)
  const {sim,panel}=play('K4',{run,runs,day:0,at:0})
  await panel.load(sim)
  function marker(time){
    sim.elapsed=time-sim.plan.service.start
    return panel.update(sim).others.find(o=>o.number===express[0])
  }
  assert.equal(marker(23850).stopped,true)
  assert.equal(marker(23880).stopped,true)
  assert.equal(marker(23881).stopped,false)
  assert.equal(marker(24000).position,48)
  assert.equal(marker(24000).stopped,false)
  assert.equal(marker(24120).stopped,true)
  assert.equal(marker(30270).stopped,true)
  assert.equal(marker(30271),undefined)
})

test('late calls follow actual progress across midnight and do not turn dwell into delay',async()=>{
  const runs=corridorRuns(schedule('K2',0),'K2'),run=runs.find(r=>r[0]==='S2494')
  const {sim,panel}=play('K2',{run,runs,day:0,at:0})
  await panel.load(sim)
  const at=(time,stopped)=>{
    sim.phase=stopped?'open':'driving'
    sim.elapsed=time-sim.plan.service.start
    return panel.update(sim)
  }
  const i=run[4].findIndex(c=>c[1]===86400)
  sim.target=sim.calls[i]
  assert.equal(at(86403,false).delaySeconds,3)
  assert.equal(at(86533,false).callIndex,i)
  assert.equal(at(86533,false).stopped,false)
  sim.current=sim.target
  assert.equal(at(86403,true).delaySeconds,0)
  assert.equal(at(86403,true).stopped,true)
  assert.equal(at(86433,true).delaySeconds,3)
  sim.current=sim.final
  const end=at(87460,true)
  assert.equal(end.delaySeconds,undefined)
  assert.equal(end.callIndex,sim.calls.length-1)
  assert.equal(end.calls.at(-1).name,end.calls[0].name)
})
