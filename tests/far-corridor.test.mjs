import test from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {FarCorridor,corridorAxes,distantProfile,openCuts} from '../src/scene/far-corridor.ts'
import {SeoulLand} from '../src/scene/seoul-land.ts'
import {spans} from '../src/scene/bridges.ts'
import {hanBridgeModels} from '../src/scene/far-bridges.ts'
import {guroBounds,guroJunctionLayout} from '../src/scene/guro-junction.ts'
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import db from '../public/data/seoul.json' with {type:'json'}

function course(code,dir){
  const {plan,tracks}=departure(db,code,dir===1?0:db[code].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const empty={ground:()=>10,railPierClear:()=>true,water:()=>false,*backgroundTracks(){}}

test('distant rails split at the exact tunnel limits even within one 60 m tile',()=>{
  const c={track:{zones:[[0,0],[80.4,1],[82.2,0],[93,1]]}}
  assert.deepEqual(openCuts(c,60,120),[[60,80.4],[82.2,93]])
  assert.deepEqual(openCuts(c,93,180),[])
  assert.deepEqual(openCuts(c,80.4,82.2),[])
})

test('distant siding and close mast use the actual horizontal length with no frame windows',()=>{
  const row=[803,96,815,105]
  const cleared=[]
  const ground=new SeoulLand({}, {line:{code:'K9'},track:{},dir:1,stations:[]},{},{
    floor:(...args)=>{
      assert.ok(args.every(Number.isFinite))
      cleared.push(args)
      return -Infinity
    }
  })
  ground.yards={'3,0':[row]}
  ground.water=()=>false
  ground.ground=()=>12
  const [axis]=ground.backgroundTracks(3,0)
  assert.equal(axis.length,15)
  assert.equal(axis.y,axis.h)
  const old=Object.getOwnPropertyDescriptor(globalThis,'length')
  try{
    Object.defineProperty(globalThis,'length',{value:0,configurable:true})
    ground.sidetrack({add:(_g,_k,m)=>assert.ok(m.elements.every(Number.isFinite))},row)
    assert.ok(cleared.some(([_x,_z,w])=>w===1.52))
  }finally{
    if(old)Object.defineProperty(globalThis,'length',old)
    else delete globalThis.length
  }
})

test('both directions retain the six tracks across the Han and the shared northern single track',()=>{
  for(const dir of [1,-1]){
    const c=course('K1',dir)
    const {north,south}=c.track.han
    const axes=corridorAxes(c,(north+south)*.5)
    assert.equal(axes.length,6)
    assert.equal(axes[0],0)
    assert.ok(axes[1]>4&&axes[1]<42)
    assert.equal(new Set(axes).size,6)
    const [a,b]=c.track.sections.find(s=>s.single).single
    assert.deepEqual(corridorAxes(c,(a+b)*.5),[0])
  }
})

test('the custom Gyeongwon yards continue through the far LOD in either direction',()=>{
  for(const dir of [1,-1]){
    const c=course('Kc',dir)
    for(const name of ['서빙고','왕십리']){
      const station=c.stations.find(s=>s.stop.name===name)
      const axes=corridorAxes(c,station.d)
      assert.ok(axes.length>=5,name)
      assert.equal(new Set(axes).size,axes.length)
    }
  }
})

test('distant yards retain parallel approaches, both levels of the Guro junction and the triangle',()=>{
  for(const dir of [1,-1]){
    const c=course('K1',dir)
    for(const [name,count] of [['용산',14],['영등포',9],['신도림',6],['구로',11]]){
      const station=c.stations.find(s=>s.stop.name===name)
      const axes=corridorAxes(c,station.d)
      assert.equal(axes.length,count,name)
      assert.equal(new Set(axes).size,count)
    }
    const scene=new T.Scene(),far=new FarCorridor(scene,c,empty,{},null)
    const fork=guroBounds(c),edge=Math.floor(fork.a/60)*60
    const {roads}=guroJunctionLayout(c,fork)
    far.update(0,0,true,false,true,'day',[edge-1380,edge])
    const g=scene.getObjectByName('Distant track').geometry
    const {position:p,sectionData:data}=g.attributes
    const centres=[]
    for(let i=0;i<g.drawRange.count/6*4;i+=2){
      if(data.getY(i)>=0)continue
      const a=new T.Vector3().fromBufferAttribute(p,i)
      const b=new T.Vector3().fromBufferAttribute(p,i+1)
      centres.push(a.lerp(b,.5))
    }
    for(const id of [0,9,12]){
      const {nodes}=roads[id]
      const target=nodes[Math.floor(nodes.length/2)].p.clone()
      target.y-=.19
      assert.ok(centres.some(q=>q.distanceTo(target)<.06),'missing Guro axis '+id)
    }
    far.dispose()
  }
})

test('the approach hands the Han tracks to the distant bridge at 2160 m within a single tile',()=>{
  for(const dir of [1,-1]){
    const scene=new T.Scene(),c=course('K1',dir)
    const [river]=hanBridgeModels(c,spans(c)).values()
    const d=river.a-2160,i=Math.floor(d/60)
    const extent=[(i-12)*60,(i+13)*60],p=c.frame(d)
    const far=new FarCorridor(scene,c,empty,{},null)
    const count=(at,models=true)=>{
      far.update(p.x,p.z,true,true,false,'day',extent,at,models)
      return scene.getObjectByName('Distant track').geometry.drawRange.count
    }
    const detailed=count(d+.01),remote=count(d)
    assert.ok(detailed>remote&&remote>0)
    assert.equal(count(d-.01),remote)
    assert.ok(count(d-.01,false)>detailed)
    assert.equal(count(d+.01),detailed)
    far.dispose()
  }
})

test('outer road cells preserve solved nodes and use mapped ramp lift at unsolved endpoints',()=>{
  const row=[756,55,769,59,12,1,1,1,0,0,0,0,0,0,38,32]
  const grade={known:()=>undefined,knownHeight:x=>x===756?13.7:undefined}
  const {a,b}=distantProfile(empty,grade,row)
  assert.equal(a,13.7)
  assert.ok(Math.abs(b-13.34)<1e-6)
})

test('terrain crests keep lane grade limits and obey the active render distance',()=>{
  const scene=new T.Scene()
  const land={...empty,ground:(x)=>10+Math.max(0,3-Math.abs(x-2530))}
  const roads={'10,0':[[2510,20,2550,20,12,0,2,2,1]]}
  const grade={known:()=>({a:10,b:10,roof:-Infinity})}
  const far=new FarCorridor(scene,course('K7',1),land,roads,grade)
  const mesh=scene.getObjectByName('Distant streets')
  far.update(0,0,true,true,true,'day')
  assert.equal(mesh.visible,false)
  far.update(0,0,true,true,false,'day')
  assert.equal(mesh.visible,true)
  const {position:p,sectionData:data}=mesh.geometry.attributes
  assert.equal(mesh.geometry.drawRange.count,2*3*6)
  assert.equal(p.getX(2),2530)
  assert.ok(Math.abs(p.getY(2)-11.1)<.0001)
  assert.equal(p.getY(2),p.getY(12))
  assert.equal(data.getZ(2),data.getZ(12))
  far.update(0,0,true,true,true,'day')
  assert.equal(mesh.visible,false)
  far.dispose()
})

test('road handoff uses the 250 m pavement tile and ignores near cells and dedicated bridge models',()=>{
  const scene=new T.Scene()
  const c=course('K7',1)
  const roads={
    '2,0':[[521,15,540,15,12,0]],
    '3,0':[[760,12,780,12,10,0],[768,42,786,42,11,1]],
    '4,0':[[1010,32,1026,32,8,0]]
  }
  const grade={known:()=>({a:11,b:11.1,roof:-Infinity})}
  const far=new FarCorridor(scene,c,empty,roads,grade)
  far.update(0,0,true,true,true,'day')
  const road=scene.getObjectByName('Distant streets')
  assert.equal(road.geometry.drawRange.count,2*3*6)
  const old=road.geometry.attributes.position.data.version
  far.update(249,110,true,true,true,'night')
  assert.equal(road.geometry.attributes.position.data.version,old)
  far.update(250,110,true,true,true,'day')
  assert.equal(road.geometry.drawRange.count,3*6)
  far.update(250,110,true,false,true,'day')
  assert.equal(road.visible,false)
  far.dispose()
  assert.equal(scene.children.length,0)
})

test('the far track meets both ends of the actual near extent without drawing inside it',()=>{
  const scene=new T.Scene()
  const c=course('Kc',1)
  const at=c.stations.find(s=>s.stop.name==='서빙고').d
  const a=60*Math.floor(at/60)-660,b=a+1380
  const far=new FarCorridor(scene,c,empty,{},null)
  far.update(0,0,true,false,false,'day',[a,b])
  const mesh=scene.getObjectByName('Distant track')
  const g=mesh.geometry,p=g.attributes.position
  assert.ok(mesh.visible)
  const centres=[]
  for(let i=0;i<g.drawRange.count/6*4;i+=2){
    const p0=new T.Vector3().fromBufferAttribute(p,i)
    const p1=new T.Vector3().fromBufferAttribute(p,i+1)
    assert.ok(p0.toArray().every(Number.isFinite)&&p1.toArray().every(Number.isFinite))
    centres.push(p0.lerp(p1,.5))
  }
  for(const d of [a,b]){
    const q=c.frame(d)
    assert.ok(centres.some(v=>Math.hypot(v.x-q.x,v.z-q.z)<.01))
  }
  const train=c.frame(at)
  assert.ok(centres.every(v=>Math.hypot(v.x-train.x,v.z-train.z)>540))
  far.update(0,0,false,true,false,'day',[a,b])
  assert.equal(mesh.visible,false)
  far.dispose()
})
