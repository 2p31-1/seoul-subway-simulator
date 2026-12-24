import {test} from 'node:test'
import assert from 'node:assert/strict'
import entries from '../native/metal/src/port/data/subway-entrances.json' with {type:'json'}
import {streetLiftRows,streetLifts} from '../src/scene/stations/street-lifts.ts'

const tile=e=>Math.floor(e.x/176)+','+Math.floor(e.z/176)

test('Street lifts stand clear of the exits of their own station',()=>{
  for(const e of streetLiftRows){
    const exits=entries.filter(o=>o.station===e.station)
    assert.ok(exits.length,e.station)
    assert.ok(Math.min(...exits.map(o=>Math.hypot(o.x-e.x,o.z-e.z)))<70,e.station)
    for(const o of entries){
      // Centre of the lift in the frame of the stairs.
      const x=e.x-o.x,z=e.z-o.z,s=Math.sin(o.yaw),c=Math.cos(o.yaw)
      const u=Math.abs(c*x-s*z),v=Math.abs(s*x+c*z)
      assert.ok(u>o.width/2+1.5||v>o.length/2+1.5,e.station+o.exit)
    }
  }
})

test('Every lift is built once, on the ground and inside its own footprint',()=>{
  const signs=new Set();let shafts=0,here
  const near=(x,z,r)=>assert.ok(here.some(e=>Math.hypot(x-e.x,z-e.z)<r),here[0].station)
  const batch={kit:{has:()=>true},ownSign:k=>signs.add(k),
    block(key,x,y,z,w,h,l,color,yaw){
      assert.ok([x,y,z,w,h,l,color,yaw].every(Number.isFinite)&&w>0&&h>0&&l>0,key)
      near(x,z,2.6);if(color===0x6d7475)shafts++
    },
    rod(_,a,b){assert.ok(a.distanceTo(b)>0);near(a.x,a.z,4.2);near(b.x,b.z,4.2)},
    quad(_,a,b,c,d){assert.ok(a.distanceTo(b)>0&&c.distanceTo(d)>0)}}
  for(const key of new Set(streetLiftRows.map(tile))){
    here=streetLiftRows.filter(e=>tile(e)===key)
    streetLifts(batch,{ground:x=>.02*x},key)
  }
  assert.equal(shafts,streetLiftRows.length)
  assert.deepEqual(signs,new Set(['Seoul lift blue','Seoul lift white','Seoul lift dark']))
})
