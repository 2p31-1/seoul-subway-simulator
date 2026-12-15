import assert from 'node:assert/strict'
import {test} from 'node:test'
import {Matrix4,MeshBasicMaterial,Scene,Vector3} from 'three'
import {RoadTraffic,lanes,VehicleGrid} from '../src/scene/road-traffic.ts'
import {RoadFlow,vehicleHalf,vehicleKind} from '../src/scene/road-flow.ts'
import {streetLighting} from '../src/scene/street-finish.ts'
import {nearbyBusStops} from '../src/scene/bus-routes.ts'

const road={x:-177,z:0,dx:1,dz:0,a:0,b:0,length:354,forward:2,back:2,salt:45,
  width:14,entry:0,exit:0,freeway:false,offset:0}
const extra=['kia','truck','van']
test('the moving fleet keeps stable identities and right-lane buses and deliveries',()=>{
  const [outer,inner]=lanes(road)
  const counts=lane=>{
    const result={}
    for(let id=0;id<10000;id++){
      const {kind}=vehicleKind(lane,id)
      result[kind]=(result[kind]??0)+1
    }
    return result
  }
  const a=counts(outer),b=counts(inner)
  assert.deepEqual(a,counts({...outer,x:100,offset:277}))
  for(const kind of Object.keys(vehicleHalf))assert.ok(a[kind]>100&&a[kind]<4000,kind)
  assert.ok(a.truck>b.truck*2)
  assert.ok(!b.blue&&!b.green)
  const freeway=counts(lanes({...road,freeway:true})[0])
  assert.ok(!freeway.blue&&!freeway.green)
})

test('a longer van clears the stop line and adjacent lanes without clipping a second vehicle',()=>{
  const grid=new VehicleGrid(),m=new Matrix4(),p=new Vector3()
  assert.ok(grid.claim(p,m,'van'))
  assert.ok(!grid.claim(p.set(0,0,5.46),m,'truck'))
  assert.ok(grid.claim(p.set(0,0,5.8),m,'truck'))
  assert.ok(grid.claim(p.set(2.75,0,0),m,'van'))
  assert.ok(grid.claim(p.set(0,5,0),m,'kia'))
})

function scene(t){
  // Supply already-created surfaces to exercise the instance buffers in Node.
  const materials=new Map()
  const kit={has:()=>true,material:key=>{
    if(!materials.has(key))materials.set(key,new MeshBasicMaterial())
    return materials.get(key)
  }}
  const traffic=new RoadTraffic(new Scene(),kit)
  t.after(()=>{
    traffic.dispose()
    for(const mat of materials.values())mat.dispose()
  })
  return {traffic,kit}
}

test('new body types roll, stop, and cast paired headlamps only after dark',t=>{
  const {traffic,kit}=scene(t)
  const rows=Array.from({length:6},(_,i)=>lanes({...road,z:i*14-35,salt:107*i+45})
    .map(l=>({...l,stop:l.sign>0?172:182})))
  const model=name=>traffic.group.getObjectByName(name)
  const positions=mesh=>Array.from({length:mesh.count},(_,i)=>{
    const m=new Matrix4()
    mesh.getMatrixAt(i,m)
    return new Vector3().setFromMatrixPosition(m)
  })
  streetLighting(kit,'day','clear')
  traffic.update(0,0,80,true,rows,true)
  const beams=model('Road lamp reflections')
  assert.equal(beams.count,0)
  const stops=positions(model('Vehicle brake lamps'))
  const stopped=new Map()
  for(const kind of extra){
    const cars=positions(model(kind))
    assert.ok(cars.length,kind)
    for(const p of cars)assert.ok(Math.abs(p.x)>=5+vehicleHalf[kind]-.001,kind)
    // Both tail lamps must sit at the back of the same car.
    const lit=cars.filter(p=>stops.filter(q=>Math.abs(Math.abs(q.x-p.x)-vehicleHalf[kind])<.05&&Math.abs(q.z-p.z)<1).length===2)
    assert.ok(lit.length,kind)
    stopped.set(kind,lit[0])
  }
  streetLighting(kit,'night','rain')
  traffic.update(0,0,80,true,rows,false)
  assert.ok(beams.count>stops.length)
  const lights=positions(beams)
  for(const [kind,p] of stopped){
    const front=p.x-Math.sign(p.x)*(vehicleHalf[kind]+2.66)
    assert.equal(lights.filter(q=>Math.abs(q.x-front)<.001&&Math.abs(q.z-p.z)<1).length,2,kind)
  }
  for(let time=81;time<=100;time++)traffic.update(0,0,time,true,rows,false)
  for(const [kind,p] of stopped)
    assert.ok(!positions(model(kind)).some(q=>p.distanceTo(q)<.01),kind)
  traffic.update(0,0,100,false,rows,false)
  assert.ok(!traffic.group.visible)
})

test('Sinyongsan buses keep local routes and leading zeroes across streamed cells',t=>{
  const flow=new RoadFlow()
  const x=-1042.5,z=4296.1
  const tiles=[0,158].map(offset=>lanes({...road,salt:12,x:-1200+offset,z,length:158,offset}))
  flow.update(tiles,0,true)
  const routes=new Map()
  flow.each((lane,f,kind,seed,slow,route)=>{
    if(kind!=='blue'&&kind!=='green')return
    const stops=nearbyBusStops(lane.x+lane.length*f,z+lane.q,240)
    assert.ok(stops.some(stop=>stop[kind].includes(route)))
    routes.set(seed,route)
  })
  assert.ok([...routes.values()].includes('0017'))
  assert.ok([...routes.values()].some(r=>r.length===3))
  flow.update(tiles,8,true)
  let kept=0
  flow.each((lane,f,kind,seed,slow,route)=>{
    if(routes.has(seed)){assert.equal(route,routes.get(seed));kept++}
  })
  assert.ok(kept>1)
  const {traffic}=scene(t)
  traffic.update(x,z,0,true,tiles,true)
  const shared=traffic.group.getObjectByName('green 0017')
  assert.ok(shared.count>1)
  traffic.update(x+400,z,1,true,tiles,true)
  assert.equal(shared.parent,null)
  assert.ok(traffic.group.getObjectByName('far green').count>0)
})
