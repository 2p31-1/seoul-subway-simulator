import {test} from 'node:test'
import assert from 'node:assert/strict'
import {Vector3} from 'three'
import {busBerth,drawStop,shelter} from '../src/scene/bus-shelter.ts'
import {roadStops} from '../src/scene/seoul-roads.ts'
import {nearbyBusStops} from '../src/scene/bus-routes.ts'

const stop={type:'일반차로',id:'03134',name:'용산전자상가10동',blue:['505'],green:['5012'],x:12,z:8}
const road=[0,0,30,0,14,0,2,2,0]

test('bus shelters stay on the closest usable curb and shrink at junctions',()=>{
  const shifted=[0,2,30,2,14,0,2,2,0]
  const match=busBerth(stop,[shifted,road])
  assert.equal(match.row,road)
  assert.equal(match.sign,1)
  assert.equal(match.span,6.64)
  assert.equal(busBerth({...stop,x:2},[road]).span,1.58)
  assert.equal(busBerth({...stop,z:-8},[road]).sign,-1)
  const crossing=road.slice()
  crossing[11]=1
  crossing[18]=174
  assert.equal(busBerth(stop,[crossing]).span,0)
  crossing[18]=130
  assert.equal(busBerth(stop,[crossing]),undefined)
})

test('median stops, bridges, freeways and the wrong side of a one-way road are omitted',()=>{
  assert.equal(busBerth({...stop,type:'중앙차로'},[road]),undefined)
  for(const i of [5,8])assert.equal(busBerth(stop,[road.with(i,1)]),undefined)
  assert.equal(busBerth({...stop,z:-8},[road.with(7,0)]),undefined)
  assert.equal(busBerth({...stop,x:30.1},[road]),undefined)
})

test('streaming an adjacent cell first does not duplicate or steal a surveyed stop',()=>{
  const item=nearbyBusStops(-1248,3708.2,1).find(s=>s.id==='03252')
  assert.ok(item)
  const {x,z}=item
  const near=[x-8,z-8,x+12,z-8,14,0,2,2,0]
  const other=[x-37,z-9,x+2,z-9,14,0,2,2,0]
  const key=r=>Math.floor((r[0]+r[2])/500)+','+Math.floor((r[1]+r[3])/500)
  assert.notEqual(key(near),key(other))
  const rows={[key(near)]:[near],[key(other)]:[other]}
  const ids=r=>[...roadStops([r],rows).values()].flat().map(m=>m.stop.id)
  assert.ok(!ids(other).includes(item.id))
  assert.ok(ids(near).includes(item.id))
  assert.ok(!ids(other).includes(item.id))
})

test('a sloped sidewalk supports the feet and the board faces the road with recorded routes',()=>{
  for(const sign of [1,-1]){
    const item=busBerth({...stop,z:stop.z*sign},[road])
    const boxes=[],panels=[]
    const at=(t,q,h)=>new Vector3(-q,2+t*.035+h,t)
    shelter({block:(...args)=>boxes.push(args)},{post:(_,key,position,yaw)=>panels.push({key,position,yaw})},item,at,0)
    for(const [material,x,y,z,w,h] of boxes){
      assert.ok(-sign*x-w/2>7)
      if(material==='paint'&&h>1)assert.ok(Math.abs(y-h/2-(2+z*.035+.09))<.001)
    }
    const {key,yaw}=panels[0]
    assert.ok(Math.sin(yaw)*sign>.99)
    const words=[]
    drawStop({fillRect(){},fillText:s=>words.push(s)},key)
    assert.deepEqual(words,[stop.name,stop.id,'505','5012'])
  }
})
