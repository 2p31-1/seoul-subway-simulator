import test from 'node:test'
import assert from 'node:assert/strict'
import {Scene,Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import rows from '../native/metal/src/port/data/intercity-data.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {gwangmyeongLayout} from '../src/scene/gwangmyeong.ts'
import {hanLayout} from '../src/scene/han.ts'
import {gapAt} from '../src/scene/way.ts'
import {IntercityTraffic,intercityAxis,intercityClock,intercityPaths,intercityPosition} from '../src/scene/intercity.ts'

function course(key,dir=1){
  const {plan,tracks}=departure(db,key,0,dir)
  return new Course(plan.line,dir,tracks)
}
const station=(c,name)=>c.stations.find(s=>s.stop.name===name).d
const run=(paths,n)=>paths.find(p=>p.number===String(n))

test('game clock honours KST, simulated time, timetable day and midnight',()=>{
  const sim={plan:{},environmentStart:Date.UTC(2026,0,3,14,59,55),elapsed:0}
  assert.deepEqual(intercityClock(sim),{day:6,time:86395})
  sim.elapsed=8
  assert.deepEqual(intercityClock(sim),{day:7,time:3})
  sim.plan.service={day:1}
  sim.serviceTime=6*3600
  assert.deepEqual(intercityClock(sim),{day:7,time:21600})
  sim.serviceTime+=86400
  assert.deepEqual(intercityClock(sim),{day:1,time:21600})
  sim.plan.service.day=0
  assert.deepEqual(intercityClock(sim),{day:2,time:21600})
})

test('KTX and conventional services use only common corridors',()=>{
  const one=course('K1S')
  const paths=intercityPaths(one,rows)
  assert.ok(paths.some(p=>p.kind==='mugunghwa'))
  assert.ok(!paths.some(p=>p.kind==='eum'||p.number==='368'))
  const conventional=run(paths,1001)
  const at=station(one,'영등포')
  assert.equal(intercityPosition(conventional,22050),at)
  assert.ok(intercityPosition(conventional,22020)<at)
  assert.ok(intercityPosition(conventional,22080)>at)
  assert.equal(intercityPosition(conventional,0),undefined)
  assert.equal(intercityAxis(one,run(paths,201),station(one,'안양')),undefined)
  assert.ok(intercityAxis(one,conventional,station(one,'안양'))>3.6)
  const throat=(station(one,'군포')+station(one,'당정'))/2
  assert.equal(intercityAxis(one,conventional,throat),undefined)
  const west=course('K1')
  assert.equal(intercityAxis(west,run(intercityPaths(west,rows),1001),station(west,'구일')),undefined)
  assert.deepEqual(intercityPaths(course('K2'),rows),[])
  for(const [key,name] of [['Kc','덕소'],['Kf','중랑'],['Kh','부발']]){
    const c=course(key),out=intercityPaths(c,rows)
    assert.ok(out.some(p=>p.kind==='eum'),key)
    assert.ok(!out.some(p=>p.viaGm))
    for(const sign of [-1,1]){
      const p=out.find(p=>p.forward===sign)
      const d=station(c,name),x=intercityAxis(c,p,d)
      assert.ok(Math.abs(x)>3.5&&Math.abs(gapAt(c,d)-x)>3.5,key+' '+sign)
    }
  }
})

for(const dir of [1,-1]){
  test('Han crossing follows both main roads and clears the subway pair, direction '+dir,()=>{
    const c=course('K1D',dir),paths=intercityPaths(c,rows)
    const {yongsan,noryangjin}=c.track.han
    for(const [id,axis] of [[201,4],[202,5]]){
      const p=run(paths,id)
      for(let d=yongsan;(noryangjin-d)*dir>=0;d+=dir*13){
        const x=intercityAxis(c,p,d),layout=hanLayout(c,d)
        assert.equal(x,layout.positions[axis])
        assert.ok(Math.min(Math.abs(x),Math.abs(x-layout.gap))>=3.6)
      }
      c.track.han.road='main'
      assert.equal(intercityAxis(c,p,yongsan),undefined)
      c.track.han.road='local'
    }
  })

  test('Gwangmyeong uses distinct stop and through roads, direction '+dir,()=>{
    const c=course('K1G',dir),paths=intercityPaths(c,rows)
    const gm=gwangmyeongLayout(station(c,'광명'),dir)
    assert.equal(paths.filter(p=>p.kind==='cheongryong').length,rows.filter(r=>r.type==='KTX-청룡').length)
    for(const [id,road] of [[201,2],[202,5],[21,3],[36,4]]){
      const path=run(paths,id)
      assert.equal(intercityAxis(c,path,gm.center),gm.tracks[road])
      assert.equal(intercityAxis(c,path,gm.start-5),undefined)
      const call=path.calls.find(q=>q.at===gm.center)
      assert.equal(intercityPosition(path,call.time),gm.center)
      assert.equal(intercityPosition(path,call.time+5)===gm.center,path.stopGm)
    }
    assert.equal(intercityAxis(c,run(paths,1001),gm.center),undefined)
  })
}

test('coupled services create one model, follow game time and release scene resources',async()=>{
  const c=course('K1G'),scene=new Scene()
  const traffic=new IntercityTraffic(scene,c)
  await traffic.open()
  const {intercityLengths}=await import('../src/train/intercity.ts')
  const sim={plan:{service:{day:0}},serviceTime:19320,position:station(c,'광명')}
  traffic.update(sim)
  const visible=()=>scene.children.filter(o=>o.visible)
  assert.equal(visible().length,intercityLengths('sancheon').length)
  const lead=visible()[0],p=lead.position.clone(),v=new Vector3(0,0,-1).applyQuaternion(lead.quaternion)
  traffic.update(sim)
  assert.equal(visible()[0],lead)
  assert.deepEqual(lead.position,p)
  sim.serviceTime+=22
  traffic.update(sim)
  assert.ok(lead.position.clone().sub(p).dot(v)>0)
  sim.serviceTime=3*3600
  traffic.update(sim)
  assert.equal(scene.children.length,0)
  sim.serviceTime=19320
  traffic.update(sim)
  assert.ok(visible().length>0)
  traffic.dispose()
  traffic.update(sim)
  assert.equal(scene.children.length,0)
})

for(const key of ['Kc','Kf']){
  test(key+' Eum 801 keeps all six cars across the Jungnang points',async()=>{
    const c=course(key,-1),scene=new Scene(),traffic=new IntercityTraffic(scene,c)
    await traffic.open()
    const d=station(c,'중랑')
    const sim={plan:{service:{day:0}},position:d,serviceTime:19894.85}
    const path=run(traffic.paths,801)
    const visible=()=>traffic.models.get(path)?.cars.filter(car=>car.visible)??[]
    assert.ok(Math.abs(intercityPosition(path,sim.serviceTime)-d-159)<1)
    traffic.update(sim)
    assert.equal(visible().length,6)
    const lead=visible()[0]
    let prev=lead.position.clone()
    for(let t=19895;t<=19920;t+=.25){
      sim.serviceTime=t
      traffic.update(sim)
      const cars=visible()
      assert.equal(cars.length,6,'cars at '+t)
      assert.equal(cars[0],lead)
      assert.ok(lead.position.distanceTo(prev)<3.5)
      prev.copy(lead.position)
      for(let i=1;i<cars.length;i++){
        const gap=cars[i].position.distanceTo(cars[i-1].position)
        assert.ok(gap>24&&gap<26,'car spacing at '+t)
      }
    }
    // Only the two main roads continue across the junction. Do not
    // transfer any part of a KTX to the Gyeongchun branch.
    assert.equal(intercityAxis(c,path,d-310),gapAt(c,d-310))
    if(key==='Kf'){
      assert.equal(intercityAxis(c,path,d-466),undefined)
      assert.equal(intercityAxis(c,path,station(c,'망우')),undefined)
      sim.position=d-440
      sim.serviceTime=19941
      traffic.update(sim)
      assert.equal(visible().length,0)
    }
    traffic.dispose()
    assert.equal(scene.children.length,0)
  })
}

test('A shared road is reserved for the player or a visible opposing local as a whole',async()=>{
  for(const dir of [1,-1]){
    const c=course('Kc',dir),scene=new Scene(),traffic=new IntercityTraffic(scene,c)
    await traffic.open()
    const d=station(c,'중랑'),path=run(traffic.paths,801)
    const sim={plan:{service:{day:0}},position:d,serviceTime:19894.85}
    const local={visible:true,position:new Vector3()}
    const place=at=>{
      const p=c.place(at,gapAt(c,at))
      local.position.set(p.x,p.y,p.z)
    }
    const visible=()=>traffic.models.get(path)?.cars.filter(car=>car.visible).length??0
    place(d)
    traffic.update(sim,[local])
    assert.equal(visible(),6)
    // Only the rear of the intercity train reaches this occupied section.
    const occupied=d-dir*220
    if(dir===1)sim.position=occupied
    else place(occupied)
    traffic.update(sim,[local])
    assert.equal(visible(),0)
    sim.position=d
    local.visible=false
    traffic.update(sim,[local])
    assert.equal(visible(),6)
    traffic.dispose()
  }
})

test('A train passes the whole Hoegi platform before it leaves the scene',async()=>{
  for(const [key,dir] of [['Kc',1],['Kf',-1]]){
    const c=course(key,dir),scene=new Scene(),traffic=new IntercityTraffic(scene,c)
    await traffic.open()
    const d=station(c,'회기'),path=run(traffic.paths,801)
    const sim={plan:{service:{day:0}},position:dir===1?d-300:d,serviceTime:0}
    const seen=[]
    for(let t=path.calls[0].time;t<path.calls[1].time;t++){
      const at=(intercityPosition(path,t)-d)*dir
      if(Math.abs(at)>800)continue
      sim.serviceTime=t
      traffic.update(sim)
      const cars=traffic.models.get(path)?.cars.filter(car=>car.visible).length??0
      assert.ok(cars===0||cars===6)
      if(cars)seen.push(at)
    }
    assert.ok(Math.max(...seen)>85)
    assert.ok(Math.min(...seen)<-85-75-200)
    traffic.dispose()
  }
})
