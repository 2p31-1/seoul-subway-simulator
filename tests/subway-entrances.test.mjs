import {test} from 'node:test'
import assert from 'node:assert/strict'
import entries from '../native/metal/src/port/data/subway-entrances.json' with {type:'json'}
import {subwayEntrances} from '../src/scene/subway-entrances.ts'

const tile=e=>Math.floor(e.x/176)+','+Math.floor(e.z/176)

test('Street entrances use one map node per shared exit',()=>{
  const nodes=new Set(),roofs=new Set()
  for(const e of entries){
    // 지도에 쓸 출구가 없는 역의 입구는 추정한 자리라 번호가 없다.
    const guessed=e.node.startsWith('+')
    assert.match(e.node,guessed?/^\+\S+( \w+)?$/:/^\d+$/)
    if(guessed)assert.ok(e.node.split(' ')[0]==='+'+e.station)
    assert.ok(!nodes.has(e.node),e.node)
    nodes.add(e.node)
    roofs.add(e.roof)
    assert.ok(e.station&&e.en)
    assert.match(e.exit,guessed?/^$/:/^\d+(-\d+)?$/)
    assert.ok(['granite','glass','tile'].includes(e.wall))
    assert.ok([e.x,e.z,e.yaw,e.width,e.length,e.tint].every(Number.isFinite))
    assert.equal(e.apron.length,4)
    assert.ok(e.apron.every(d=>Number.isFinite(d)&&d>=0&&d<=4.5))
    assert.ok(e.width>1.8&&e.length>1.2&&Math.abs(e.yaw)<=Math.PI)
    assert.ok(Number.isInteger(e.tint)&&e.tint>=0&&e.tint<=0xffffff)
  }
  assert.deepEqual(roofs,new Set(['arch','open','glass','slab','wall']))
})

test('Street tiles build one grounded entrance per sign, and reject occluded or steep sites',()=>{
  const seen=new Set()
  let slabs=0
  const batch={
    kit:{has:()=>true},
    ownSign(key){
      assert.ok(!seen.has(key),key)
      seen.add(key)
    },
    block(key,x,y,z,w,h,l,color,yaw){
      assert.ok([x,y,z,w,h,l,color,yaw].every(Number.isFinite),key)
      assert.ok(w>0&&h>0&&l>0,key)
      if(key==='base'&&color===0x999991){
        const ends=[-.5,.5].map(k=>x+k*l*Math.sin(yaw))
        assert.ok(y-h/2<Math.min(...ends)*.02)
        assert.ok(y+h/2>Math.max(...ends)*.02)
        slabs++
      }
    },
    rod(_key,a,b){assert.ok(a.distanceTo(b)>0)},
    quad(_key,a,b,c,d){assert.ok(a.distanceTo(b)>0&&c.distanceTo(d)>0)}
  }
  for(const key of new Set(entries.map(tile))){
    subwayEntrances(batch,{ground:x=>.02*x,onTrack:()=>false},key)
    subwayEntrances(batch,{ground:()=>0,onTrack:()=>true},key)
    subwayEntrances(batch,{ground:x=>10*x,onTrack:()=>false},key)
  }
  assert.equal(slabs,entries.length)
  // Some roofs carry no board, there the pillar beside the mouth names the exit.
  for(const e of entries)assert.ok(seen.has('Seoul exit '+e.node)||seen.has('Seoul exit pole '+e.node),e.node)
})
