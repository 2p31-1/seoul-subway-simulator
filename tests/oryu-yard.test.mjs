import assert from 'node:assert/strict'
import {test} from 'node:test'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {gaebongAt} from '../src/scene/gyeongin-station.ts'
import {oryuYard,oryuSection,oryuLimits,oryuMappedYard} from '../src/scene/oryu-yard.ts'

const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))

function model(c,step){
  const b=new Batch(c,{has:()=>true})
  const paths=[],stops=[],machines=[]
  b.place=(shape,key,d,x,y,w,h)=>{
    if(key==='base'&&w===2.33)stops.push([d,x])
    if(key==='grime'&&h===.18)machines.push([d,x])
  }
  b.add=()=>{}
  b.sweep=(key,a,z,profile,color,tile,spacing,axis)=>{
    // Count each road once, at the head of its left rail.
    if(key==='steel'&&spacing===1.7&&profile.length===4&&profile[0][0]<0)
      paths.push({a,z,axis})
  }
  const [first,last]=oryuLimits(c).sort((a,b)=>a-b)
  for(let d=first-17;d<last;d+=step)oryuYard(b,d,d+step)
  return {paths,stops:stops.sort(),machines:machines.sort()}
}

for(const type of ['일반','급행'])for(const dir of [1,-1]){
  test('Oryu '+type+' '+dir+' joins the running tracks, yard ladders and equipment stubs',()=>{
    const run=runs.find(r=>r[2]==='K1'&&r[1]===type&&r[3]===dir&&r[4].some(x=>x[0]===47))
    const {tracks,plan}=departure(db,'K1',run[4][0][0],dir,{run,at:0,runs:[],day:0})
    const c=new Course(plan.line,dir,tracks)
    const centre=c.stations.find(s=>s.stop.code==='144').d
    const {paths,stops,machines}=model(c,1200)
    const streamed=model(c,60)
    assert.equal(stops.length,6)
    assert.equal(machines.length,28)
    assert.deepEqual(streamed.stops,stops)
    assert.deepEqual(streamed.machines,machines)
    const tracksAt=d=>gaebongAt(c,d)?.roads.map(axis=>axis(d))??
      [0,gapAt(c,d),sidingAt(c,d),gapAt(c,d)-sidingAt(c,d)]
    const section=(rows,d)=>rows.filter(r=>r.a<=d&&d<r.z).map(r=>r.axis(d))
    const middle=[...section(paths,centre),...tracksAt(centre)].sort((a,b)=>a-b)
    assert.equal(middle.length,11)
    for(let i=1;i<middle.length;i++)assert.ok(middle[i]-middle[i-1]>3.8)
    // Interior ends have to hit another centre line or a buffer stop.
    for(const r of paths)for(const d of [r.a,r.z]){
      if(oryuLimits(c).includes(d))continue
      const others=paths.filter(s=>s!==r&&s.a<=d&&d<=s.z).map(s=>s.axis(d))
      const buffers=stops.filter(([q])=>q===d).map(([,x])=>x)
      assert.ok([...tracksAt(d),...others,...buffers].some(x=>Math.abs(r.axis(d)-x)<.001))
    }
    for(let u=-560;u<=366;u+=2){
      const d=centre+u*dir
      assert.equal(oryuSection(c,d),true)
      assert.deepEqual(section(streamed.paths,d),section(paths,d))
    }
    assert.ok(oryuMappedYard(c,-11792,7951))
    assert.ok(!oryuMappedYard(c,-11792,8001))
    assert.ok(!oryuSection(c,centre+370*dir))
  })
}

for(const id of ['K1','K66']){
  test(id+' keeps Oryu leads outside the four tracks through the Gaebong crossover',()=>{
    const run=runs.find(r=>r[0]===id&&r[2]==='K1')
    const dir=run[3]
    const {tracks,plan}=departure(db,'K1',run[4][0][0],dir,{run,at:0,runs:[],day:0})
    const c=new Course(plan.line,dir,tracks)
    const n=c.stations.find(s=>s.stop.code==='144').d
    const {paths}=model(c,1200)
    for(let u=-458;u<=-406;u++){
      const d=n+u*dir,g=gaebongAt(c,d)
      for(const p of paths.filter(p=>p.a<=d&&d<=p.z))
        assert.ok(p.axis(d)<=g.left(d)-3.7||p.axis(d)>=g.right(d)+3.7)
    }
    for(const u of [-481,-366]){
      const d=n+u*dir,g=gaebongAt(c,d)
      const north=dir>0?g.right(d):g.left(d)
      assert.ok(paths.some(p=>(p.a===d||p.z===d)&&Math.abs(p.axis(d)-north)<.001))
    }
  })
}

test('the Oryu yard does not replace the generic railway on another line',()=>{
  const c={stations:[]}
  assert.deepEqual(oryuLimits(c),[])
  assert.equal(oryuSection(c,0),false)
  assert.equal(oryuMappedYard(c,-11792,7951),false)
  oryuYard({course:c},0,60)
})
