import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync,readdirSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {available,departures,counterpart,opposingCalls} from '../src/seoul/service.ts'
import {Simulation} from '../src/simulation.ts'
import {Course} from '../src/course.ts'

const read=f=>JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/'+f,import.meta.url))))
test('Every service day has ordered calls, boarding points and monotone times across midnight',()=>{
  let midnight=0
  const files=readdirSync(new URL('../public/data/service/',import.meta.url)).filter(s=>s.endsWith('.bin'))
  const lines=new Set(Object.keys(db).filter(available).map(k=>k.slice(0,2)))
  assert.ok(lines.has('Kg'))
  assert.deepEqual(files.sort(),[...lines].flatMap(k=>[k+'-0.bin',k+'-1.bin']).sort())
  for(const file of files)for(const [number,,key,dir,calls] of read(file)){
    assert.ok(calls.length>=2&&calls[0][2]>0&&calls.at(-1)[1]>0,number)
    let previous=0
    for(const [j,[id,a,b,t,other,end]] of calls.entries()){
      assert.ok(db[key].stops[id],number)
      const step=j?dir*(id-calls[j-1][0]):1
      assert.ok(step>0||key==='K2'&&step===-42,number)
      assert.ok(previous<=(a||b)&&(a||b)<=(b||a),number)
      previous=b||a
      if(t)assert.ok(a<t&&t<=end&&end<b&&other)
    }
    if(previous>=86400)midnight++
  }
  assert.ok(midnight>0)
})
function board(key,origin,dir,choose,day=0){
  const i=db[key].stops.findIndex(s=>s[1]===origin)
  const runs=read(key.slice(0,2)+'-'+day+'.bin').filter(r=>r[2]===key)
  const ticket=departures(runs,key,i,dir,day).find(b=>choose(b.run,b))
  assert.ok(ticket,key+' '+origin)
  const {plan,tracks}=departure(db,key,i,dir,ticket)
  const c=new Course(plan.line,dir,tracks)
  for(let d=0;d<c.length;d+=2)assert.ok(Math.abs(c.grade(d))<=(/^K[14c-io]/.test(key)?.030:.035))
  return new Simulation(c,plan,'ride')
}
function finish(s){
  while(s.phase!=='end'&&s.elapsed<20000)s.step(1)
  assert.equal(s.phase,'end')
  assert.equal(s.calls.length-1,s.results.length)
  assert.ok(s.results.every(r=>!r.corrected))
  return s.serviceTime-s.plan.service.times[s.final.i][1]-2.75
}
test('Gyeongin fast road, weekend pass points and inner platform face',()=>{
  const s=board('K1','용산',1,r=>r[1]==='급행'&&r[4].at(-1)[0]===63,1)
  assert.equal(s.destination,'동인천')
  assert.ok(!s.calls.some(p=>p.stop.name==='구일'))
  assert.equal(s.calls.find(p=>p.stop.name==='역곡').siding,'inner')
  assert.ok(s.plan.service.opposing.length)
  finish(s)
})
test('Gayang refuge and a timed overtake',()=>{
  const s=board('K9','가양',1,(_,b)=>!!b.run[4][b.at][3])
  const [,,dep,arr,,leave]=s.plan.service.times[s.current.i]
  assert.equal(s.current.siding,'outer')
  s.step(arr-s.serviceTime)
  assert.equal(s.phase,'open')
  assert.ok(dep>leave&&leave>arr)
  s.step(dep-s.serviceTime+1)
  assert.equal(s.phase,'driving')
  finish(s)
})
test('Line 9 and Line 4 express services skip the recorded pass points',()=>{
  for(const [key,origin,dir,skip] of [['K9','김포공항',1,'사평'],['K4','오이도',-1,'대야미']]){
    const s=board(key,origin,dir,r=>r[1]==='급행')
    assert.ok(!s.calls.some(p=>p.stop.name===skip))
    finish(s)
  }
})
test('Circular service rotation and one-way Eungam terminus',()=>{
  for(const d of [1,-1]){
    const s=board('K2','강남',d,()=>true)
    assert.equal(s.current.stop.name,'강남')
    finish(s)
  }
  const s=board('K6','신내',-1,()=>true)
  assert.equal(s.destination,'응암')
  assert.equal(s.calls.at(-2).stop.name,'새절')
})
test('Airport express has a separate alignment and no commuter calls',()=>{
  const s=board('Ke','인천공항2터미널',-1,r=>r[0]==='A1002')
  assert.equal(s.plan.line.train.code,'KeX')
  assert.equal(s.calls.length,3)
  assert.ok(Math.abs(finish(s))<5)
})
test('A free run meets the same opposing trains of the timetable as a booking',()=>{
  for(const [key,origin,dir] of [['K2','강남',1],['K2','강남',-1],['K6','신내',-1],['K9','김포공항',1],['K7','자양',1],['K5','여의도',1],['K4','이촌',-1]]){
    // An express has its own road and stop positions. Compare a local.
    const booked=board(key,origin,dir,r=>!/급행|직통/.test(r[1]))
    const i=db[key==='K9X'?'K9':key].stops.findIndex(s=>s[1]===origin)
    const {plan,tracks}=departure(db,key,i,dir)
    const c=new Course(plan.line,dir,tracks)
    const index=key==='K2'?db.K2.stops.findIndex(s=>s[1]===plan.line.stops[plan.start].name):plan.start
    const runs=read(key.slice(0,2)+'-0.bin').filter(r=>r[2]===(key==='K9X'?'K9':key)||key==='K5'&&r[2].startsWith('K5'))
    const free=new Set(opposingCalls(runs,key,dir,index,c.track).map(calls=>JSON.stringify(calls)))
    const opposing=booked.plan.service.opposing
    assert.ok(opposing.length>5,key+" "+opposing.length)
    for(const calls of opposing)assert.ok(free.has(JSON.stringify(calls)),key+' '+origin+' '+dir)
  }
})
test('Counter service uses the same clock and stops for a dwell',()=>{
  const calls=[[1000,0,10],[500,60,80],[0,130,0]]
  assert.equal(counterpart(calls,35).at,750)
  assert.equal(counterpart(calls,61).dwell,19)
  assert.equal(counterpart(calls,131),undefined)
})
test('Intercity mountain tunnels retain line speed with separate curve guidance',()=>{
  for (const [key,origin,dir,no] of [['Kf','춘천',-1,'K8402'],['Kh','판교',1,'K7511']]) {
    const s=board(key,origin,dir,r=>r[0]===no)
    const c=s.course
    let tunnels=0,restricted=0
    for(let d=0;d<c.length;d+=20) {
      if(!c.tunnel(d))continue
      tunnels++
      assert.equal(c.limit(d),110)
      if(c.suggested(d)<100)restricted++
    }
    assert.ok(tunnels>50 && restricted>0)
    assert.ok(Math.abs(finish(s))<20)
  }
})
