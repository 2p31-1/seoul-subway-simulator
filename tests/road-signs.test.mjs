import test from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {Batch} from '../src/scene/geometry.ts'
import {roadDestination} from '../src/scene/road-signs.ts'
import {streetLamp,streetLighting} from '../src/scene/street-finish.ts'

// Opposite one-way carriageways of Achasan-ro, from seoul-streets.bin.
const yaw=Math.atan2(6393.7-6360.8,2193.7-2180.5)
test('destination signs use the nearest station ahead on the same corridor',()=>{
  assert.equal(roadDestination('아차산로',6360.8,2180.5,yaw),'성수역')
  assert.equal(roadDestination('아차산로',6433.4,2193,Math.atan2(-35.1,-13.7)),'뚝섬역')
  assert.equal(roadDestination('아차산로',6904,2379,yaw),'건대입구역')
  assert.equal(roadDestination('한강대로',-1100,4370,Math.atan2(201,-279)),'신용산역')
  assert.equal(roadDestination('아차산로',6360.8,2180.5,yaw+Math.PI*.5),'')
  assert.equal(roadDestination('중앙로',6360.8,2180.5,yaw),'')
  assert.equal(roadDestination('아차산로10길',6360.8,2180.5,yaw),'')
})

const dx=Math.sin(yaw),dz=Math.cos(yaw)
const at=(t,q,h)=>new T.Vector3(6360.8+dx*t-dz*q,h,2180.5+dz*t+dx*q)
const site={at,rot:new T.Quaternion(),t:23,edge:7,outside:7.87,width:14,yaw,
  roadName:'아차산로',english:'Achasan-ro',atCrossing:true,speed:50,express:false}

test('street plates face approaching drivers and clear traffic below',()=>{
  const posts=[]
  const signs={post:(_,key,p,angle,w,h)=>posts.push({key,p,angle,w,h})}
  const batch={rod(){},block(){},add(){}}
  streetLamp(batch,signs,site)
  streetLamp(batch,signs,{...site,speed:0,atCrossing:false})
  streetLamp(batch,signs,{...site,speed:0,roadName:''})
  assert.deepEqual(posts.map(p=>p.key),['overhead|아차산로|Achasan-ro|성수역','speed|50','street|아차산로|Achasan-ro|'])
  for(const {p,angle,w,h,key} of posts){
    assert.ok(dx*Math.sin(angle)+dz*Math.cos(angle)<-.99)
    if(key==='speed|50')assert.equal(w,h)
    else assert.ok(p.y-h/2>=4.5)
  }
})

test('lamps share geometry across a tile and only light the pavement after daylight',()=>{
  const items=new Map()
  const kit={has:k=>items.has(k),material:k=>{
    if(!items.has(k))items.set(k,new T.MeshBasicMaterial({name:k}))
    return items.get(k)
  }}
  const batch=new Batch({},kit)
  for(let i=0;i<24;i++)streetLamp(batch,{},{...site,t:i*25,roadName:'',speed:0,express:i%2===0})
  const meshes=batch.finish().group.children
  assert.ok(meshes.length<=4)
  const leds=kit.material('Street LEDs')
  assert.equal(meshes.find(m=>m.material===leds).count,36)
  const pools=kit.material('Street lighting')
  streetLighting(kit,'day')
  const day=leds.color.r
  assert.equal(pools.visible,false)
  streetLighting(kit,'night')
  assert.equal(pools.visible,true)
  assert.ok(leds.color.r>day)
  const dry=pools.opacity
  streetLighting(kit,'night','rain')
  assert.ok(pools.opacity>dry)
  batch.dispose()
})
