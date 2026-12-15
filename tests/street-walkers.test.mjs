import {campusVerge} from '../src/scene/campus.ts'
import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {streetWalkers,updateStreetWalkers,disposeStreetWalkers,walkingDensity} from '../src/scene/street-walkers.ts'

function block({water=false,high=false,clear=true,freeway=0,bridge=0}={}){
  const scene=new T.Scene(),group=new T.Group()
  const kit={material:()=>new T.MeshStandardMaterial()}
  const batch={kit,course:{line:{code:'Kc'}},group}
  scene.add(group)
  const land={water:()=>water,ground:()=>high?3:0}
  const side={at:(t,q,h)=>new T.Vector3(-q,h+t*.01,t),edge:6,sign:1,side:2.56,from:0,to:48,
    width:12,yaw:0,lampAt:11,crossingAt:33,blocked:(t,r)=>Math.abs(23-t)<2+r,clear:()=>clear}
  for(let i=0;i<120;i++)streetWalkers(batch,land,[i,20,0,48,12,bridge,1,1,freeway,1,0,0,0,0,0,0,0,0,0,0,0,0,'한강로'],side)
  const draw=(elapsed=0,clock=8.25*3600,enabled=true,low=false,eye=new T.Vector3())=>{
    updateStreetWalkers(kit,scene,eye,elapsed,clock,enabled,low)
    return scene.getObjectByName('Seoul sidewalk walkers')
  }
  return {kit,group,scene,draw}
}

test('Sidewalk commuters follow the Korean clock across midnight',()=>{
  assert.ok(walkingDensity(8*3600)>walkingDensity(13*3600))
  assert.ok(walkingDensity(18*3600)>walkingDensity(14*3600))
  assert.ok(walkingDensity(13*3600)>walkingDensity(2*3600))
  assert.equal(walkingDensity(26*3600),walkingDensity(2*3600))
})

test('Walkers use one bounded batch, animate, pause and hide on demand',()=>{
  const {kit,scene,group,draw}=block()
  const mesh=draw()
  assert.ok(mesh.count>500&&mesh.count<=96*20)
  const points=()=>Array.from(mesh.instanceMatrix.array.slice(0,mesh.count*16))
  const before=points()
  assert.equal(draw(),mesh)
  assert.deepEqual(points(),before)
  draw(1)
  assert.notDeepEqual(points(),before)
  for(let i=0;i<mesh.count;i++){
    const offset=i*16
    const x=mesh.instanceMatrix.array[offset+12],z=mesh.instanceMatrix.array[offset+14]
    assert.ok(x< -6.25&&x> -8.56)
    assert.ok(Math.abs(z-11)>1&&Math.abs(z-33)>2.5&&Math.abs(z-23)>2.7)
  }
  assert.equal(draw(1,3600,false).visible,false)
  assert.equal(draw().visible,true)
  const distant=draw(0,8.25*3600,true,false,new T.Vector3(95,0,0))
  assert.ok(distant.visible&&distant.count<=96*8)
  assert.ok(draw(1,8*3600,true,true).count<=28*20)
  assert.equal(draw(1,3600,true,false,new T.Vector3(600,0,0)).visible,false)
  group.visible=false
  assert.equal(draw().visible,false)
  group.visible=true
  assert.equal(draw().visible,true)
  scene.remove(group)
  assert.equal(draw().visible,false)
  disposeStreetWalkers(kit)
  assert.equal(draw(),undefined)
})

test('No walkers on flooded or buried sidewalks, blocked tracks, bridges or motorways',()=>{
  for(const opt of [{water:true},{high:true},{clear:false},{freeway:1},{bridge:1}]){
    assert.equal(block(opt).draw(),undefined)
  }
})

test('Pedestrians stay on campus walks clear of doorways and driveways',()=>{
  const scene=new T.Scene(),group=new T.Group()
  const kit={material:()=>new T.MeshStandardMaterial(),has:()=>false}
  const batch={kit,course:{line:{code:'K2'}},group}
  scene.add(group)
  const land={ground:()=>15,water:()=>false,onTrack:()=>false,roofAt:(x,z)=>z>19?26:-Infinity,
    railPierClear:(x,z,r,paths)=>paths&&Math.abs(z-9)>r+1}
  for(let x=0;x<80;x+=4){
    campusVerge(batch,batch,[x,0,x,25,2,0,0,0,0],land,{})
    campusVerge(batch,batch,[x+2,0,x+2,25,4,0,1,1,0],land,{})
  }
  for(const t of [0,3,6,9]){
    updateStreetWalkers(kit,scene,new T.Vector3(40,15,0),t,8*3600,true,false)
    const mesh=scene.getObjectByName('Seoul sidewalk walkers')
    assert.ok(mesh.count>0)
    for(let i=0;i<mesh.count;i++){
      const x=mesh.instanceMatrix.array[i*16+12],z=mesh.instanceMatrix.array[i*16+14]
      assert.ok(Math.abs(x-4*Math.round(x/4))<.7)
      assert.ok(z<19.5&&Math.abs(z-9)>1.4)
    }
  }
  disposeStreetWalkers(kit)
})
