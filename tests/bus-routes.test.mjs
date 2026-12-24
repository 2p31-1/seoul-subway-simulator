import assert from 'node:assert/strict'
import test from 'node:test'
import {busTerminals,getBusRoute,nearbyBusStops} from '../src/scene/bus-routes.ts'
import data from '../native/metal/src/port/data/bus-stops.json' with {type:'json'}

test('Seoul bus stops retain ARS IDs, published lane types and TOPIS assignments',()=>{
  const seen=new Set()
  const colors=new Map()
  for(const stop of data.stops){
    assert.match(stop.id,/^\d{5}$/)
    assert.ok(!seen.has(stop.id))
    seen.add(stop.id)
    assert.ok(['중앙차로','일반차로','가로변시간','가로변전일'].includes(stop.type))
    assert.ok(stop.name&&stop.blue.length+stop.green.length>0)
    assert.ok(nearbyBusStops(stop.x,stop.z,0).some(s=>s.id===stop.id))
    for(const kind of ['blue','green']){
      assert.deepEqual(stop[kind],[...new Set(stop[kind])].sort())
      for(const number of stop[kind]){
        assert.match(number,/^\d{3,4}$/)
        if(colors.has(number))assert.equal(colors.get(number),kind)
        colors.set(number,kind)
        assert.equal(busTerminals[number].length,2)
        assert.ok(busTerminals[number].every(Boolean))
      }
    }
  }
  assert.equal(colors.size,Object.keys(busTerminals).length)
  assert.equal(colors.get('040'),'blue')
  assert.equal(colors.get('0017'),'green')
  assert.equal(colors.get('8146'),'blue')
  assert.ok(!colors.has('6001')) // Airport service
})

test('Neighbouring bus stops remain separate across tile boundaries and river crossings',()=>{
  const x=(126.943811-126.978)*88400,z=(37.566-37.513733)*110990
  const stop=nearbyBusStops(x,z,1)[0]
  assert.equal(stop.id,'20011')
  assert.equal(stop.name,'노량진역')
  assert.equal(stop.type,'중앙차로')
  assert.deepEqual(stop.blue,['150','360','507','605','640'])
  assert.deepEqual(stop.green,['5531','6211','6411','8641'])
  assert.deepEqual(nearbyBusStops(x,z,90).filter(s=>s.name==='노량진역').map(s=>s.id).sort(),['20011','20012'])
  assert.deepEqual(busTerminals['605'],['강서공영차고지.개화역','서울역.후암동'])
})

test('Bus numbers come from the closest matching stop and are stable for a lane',()=>{
  assert.equal(getBusRoute(-15913.9,-1356.3,'blue',1),'605')
  assert.equal(getBusRoute(-15913.9,-1356.3,'blue',4),'605')
  assert.equal(getBusRoute(-1315.3,4656,'green',0),'0017')
  assert.equal(getBusRoute(6703.3,2284.2,'green',1),'2224')
  assert.equal(getBusRoute(6703.3,2284.2,'blue',1),undefined)
  assert.equal(getBusRoute(40000,40000,'green',2),undefined)
  assert.deepEqual(nearbyBusStops(0,0,-10),[])
})
