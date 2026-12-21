import assert from 'node:assert/strict'
import {test} from 'node:test'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {hanLayout,hanSiding,onHan} from '../src/scene/han.ts'
import {gapAt} from '../src/scene/way.ts'
import {spans} from '../src/scene/bridges.ts'

const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))
function booked(run){
  const [,,key,dir,calls]=run
  const {tracks,plan}=departure(db,key,calls[0][0],dir,{run,at:0,runs:[],day:0})
  return new Course(plan.line,dir,tracks)
}

for(const dir of [1,-1]){
  const down=dir===1
  const select=(key,type)=>runs.find(r=>r[2]===key&&r[1]===type&&r[3]===dir&&
    r[4].some(([i])=>db[key].stops[i][1]==='노량진'))
  test('Cheongnyangni express shares the local D road, Seoul express passes on C '+dir,()=>{
    // OSM relations 16850861/16851104, 10565519/10565521 and 10685419/10685420.
    const base=booked(select('K1','일반'))
    for(const type of ['일반','급행']){
      const c=booked(select('K1S',type))
      assert.equal(c.track.han.road,'local')
      for(const [name,platform] of [['용산',down?'5':'6'],['노량진',down?'4':'5']]){
        const s=c.stations.find(st=>st.stop.name===name)
        assert.equal(s.platform,platform)
        assert.ok(c.track.service.times[s.i])
        const p=c.frame(s.d),q=base.frame(base.stations.find(st=>st.stop.name===name).d)
        assert.ok(Math.hypot(p.x-q.x,p.z-q.z)<.1)
      }
    }
    const through=runs.filter(r=>r[1]==='서울 급행'&&r[3]===dir)
    assert.ok(through.length)
    for(const run of through){
      const c=booked(run)
      assert.equal(c.track.han.road,'main')
      for(const name of ['용산','노량진']){
        const s=c.stations.find(st=>st.stop.name===name)
        assert.equal(c.track.service.times[s.i],undefined)
        assert.ok(c.track.service.passTimes[s.i]>0)
      }
    }
  })
  test('Yongsan–Guro uses the same B/A alignment in all three timetables '+dir,()=>{
    const shuttle=select('K1','일반·급행선')
    const base=booked(shuttle)
    for(const key of ['K1','K1D','K1S']){
      const c=booked(runs.find(r=>r[0]===shuttle[0]&&r[2]===key))
      assert.equal(c.track.han.road,'express')
      const y=c.stations.find(s=>s.stop.name==='용산'),n=c.stations.find(s=>s.stop.name==='노량진')
      assert.equal(y.platform,down?'3':'4')
      assert.equal(n.platform,down?'1':'2')
      assert.equal(c.doorSide(n),down?-1:1)
      for(const s of c.stations.filter(st=>c.track.service.times[st.i])){
        const other=base.stations.find(st=>st.stop.code===s.stop.code)
        const p=c.frame(s.d),q=base.frame(other.d)
        assert.ok(Math.hypot(p.x-q.x,p.z-q.z)<.3,key+' '+s.stop.name)
      }
    }
  })
}
for(const dir of [1,-1])for(const [line,type,road] of [
  ['K1','일반','local'],['K1','급행','express'],['K1S','서울 급행','main']
]){
  test(line+' '+type+' '+dir+' uses its mapped Han bridge and continuous approaches',()=>{
    const run=runs.find(r=>r[2]===line&&r[1]===type&&r[3]===dir&&r[4].some(x=>x[0]===38))
    const {tracks,plan}=departure(db,line,run[4][0][0],dir,{run,at:0,runs:[],day:0})
    const c=new Course(plan.line,dir,tracks)
    const h=c.track.han
    assert.equal(h.road,road)
    assert.ok(Math.abs(h.south-h.north)>1100&&Math.abs(h.south-h.north)<1120)
    const [bridge]=spans(c)
    assert.equal(bridge.a,Math.min(h.north,h.south))
    assert.equal(bridge.b,Math.max(h.north,h.south))
    for(const d of [bridge.a,bridge.b]){
      assert.ok(onHan(c,d))
      const p=hanLayout(c,d-.1),q=hanLayout(c,d+.1)
      for(let i=0;i<6;i++)assert.ok(Math.abs(p.positions[i]-q.positions[i])<.03)
    }
    for(let d=bridge.a-50;d<bridge.b+50;d+=2){
      const {positions,pair}=hanLayout(c,d)
      assert.equal(positions[pair+(dir===1?0:1)],0)
      assert.equal(positions[pair+(dir===1?1:0)],gapAt(c,d))
      for(let j=1;j<6;j++)assert.ok(dir*(positions[j]-positions[j-1])>3.5)
    }
    const {positions}=hanLayout(c,h.yongsan)
    const tracksAtStation=[...positions,...hanSiding(c,h.yongsan)]
    assert.equal(new Set(tracksAtStation).size,14)
    for(const s of c.stations.filter(s=>['남영','용산','노량진'].includes(s.stop.name))){
      const f=c.frame(s.d)
      // Parallel roads can be 20 m apart laterally, but the projected
      // boarding centres should coincide along the track.
      assert.ok(Math.abs(f.dx*(f.x-s.stop.x)+f.dz*(f.z-s.stop.y))<1)
    }
  })
}

test('bank stays level in stations and changes gradually on Seoul Line 1',()=>{
  const {tracks,plan}=departure(db,'K1',38,1)
  const c=new Course(plan.line,1,tracks)
  for(const s of c.stations){
    for(const d of [s.d-s.half,s.d,s.d+s.half])assert.ok(Math.abs(c.frame(d).roll)<1e-6)
  }
  const gauge=c.line.train.gauge+.067
  let min=0,max=0,previous=0
  for(let d=0;d<c.length;d+=2){
    const rise=gauge*Math.sin(c.frame(d).roll)
    assert.ok(Math.abs(rise)<=.13001)
    assert.ok(Math.abs(rise-previous)<=.00251)
    min=Math.min(rise,min);max=Math.max(rise,max);previous=rise
  }
  assert.ok(min<-.04&&max>.04)
})

for(const dir of [1,-1])for(const line of ['K2','K4','K7']){
  test(line+' '+dir+' keeps river viaducts outside the tunnel and station',()=>{
    const {tracks,plan}=departure(db,line,0,dir)
    const c=new Course(plan.line,dir,tracks)
    const crossings=spans(c)
    assert.equal(crossings.length,line==='K2'?2:1)
    for(const {a,b} of crossings){
      assert.ok(b-a>850)
      for(let d=a+2;d<b-1;d+=4){
        assert.equal(c.tunnel(d),false)
        const st=c.nearest(d)
        assert.ok(Math.abs(st.d-d)>st.half)
        assert.equal(gapAt(c,d),3.86)
      }
      if(line==='K7'){
        const portal=dir===1?b:a
        assert.equal(c.tunnel(portal+dir*3),true)
      }
    }
  })
}
