import assert from 'node:assert/strict'
import {test} from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt,isTube} from '../src/scene/way.ts'
import {lineNineArch,seoulTunnel,tunnelProfile} from '../src/scene/seoul-tunnel.ts'

function route(key,dir){
  const stops=db[key==='K9X'?'K9':key].stops
  const {plan,tracks}=departure(db,key,dir===1?1:stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
function between(c,a,b){
  const at=name=>c.stations.find(s=>s.stop.name===name).d
  return (at(a)+at(b))/2
}
function segment(c,d){
  const b=new Batch(c,{}),boxes=[],sweeps=[]
  b.box=(...args)=>boxes.push(args)
  b.rod=()=>{}
  b.sweep=(...args)=>sweeps.push(args)
  assert.ok(seoulTunnel(b,d-24,d+24,isTube(c,d)))
  return {boxes,sweeps}
}

test('Line 9 shares the Yeouido box, Saetgang vault and Seokchon shield across both services and directions',()=>{
  for(const key of ['K9','K9X'])for(const dir of [1,-1]){
    const c=route(key,dir)
    for(const [a,b,shape] of [
      ['여의도','샛강','box'],['샛강','노량진','arch'],['언주','선정릉','arch'],
      ['석촌','송파나루','shield'],['한성백제','올림픽공원','shield']
    ]){
      const d=between(c,a,b)
      const label=key+' '+dir+' '+a+'–'+b
      assert.equal(isTube(c,d),shape==='shield',label)
      assert.equal(lineNineArch(c,d),shape==='arch',label)
      const {boxes,sweeps}=segment(c,d)
      assert.equal(boxes.some(([name])=>name==='column'),shape==='box',label)
      assert.ok(boxes.some(([name])=>name==='lamp'),label)
      const [,start,end,points,,,,shift,,banked,stretch]=sweeps[0]
      assert.equal(banked,false)
      for(const at of [start,d,end]){
        for(const [offset,y] of points){
          const x=shift(at)+offset*stretch(at)
          const road=shape==='shield'?Math.abs(x):Math.min(Math.abs(x),Math.abs(x-gapAt(c,at)))
          if(road<1.77)assert.ok(y>c.line.train.height+.1||y<-.25,label)
          if(road<.3)assert.ok(y>c.line.train.wire+.2||y<-.25,label)
        }
      }
    }
  }
})

test('Rectangular tunnels use unbanded concrete piers elongated in the direction of travel',()=>{
  for(const key of ['K1','K2','K9'])for(const dir of [1,-1]){
    const c=route(key,dir)
    const d=key==='K1'?between(c,'시청','종각'):key==='K2'?between(c,'강남','교대'):between(c,'여의도','샛강')
    const {boxes,sweeps}=segment(c,d)
    const piers=boxes.filter(([name])=>name==='column')
    assert.ok(piers.length>=4)
    for(const [,at,x,,width,,length] of piers){
      assert.equal(x,gapAt(c,at)/2)
      assert.ok(length>=1.8&&length>width*4)
    }
    assert.ok([...boxes,...sweeps].every(([name])=>name!=='paint'))
  }
})

test('Urban arch and shield have separate crowns above the rectangular tunnel roof',()=>{
  for(const shape of ['arch','shield']){
    const profile=tunnelProfile(shape,shape==='shield'?3.42:2.94,5.86)
    assert.ok(profile[0][1]<0&&profile.at(-1)[1]<0)
    assert.ok(Math.max(...profile.map(([,y])=>y))>5.86)
    assert.ok(profile.every(([x,y])=>Number.isFinite(x)&&Number.isFinite(y)))
  }
})
