import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {seoulNetwork} from '../src/seoul/network.ts'
import {stationSurvey} from '../src/scene/station-survey.ts'
import {platformDetails} from '../src/scene/platform-details.ts'
import {stationInventory} from '../scripts/seoul/station-survey.mjs'

const stations = stationInventory()
const byRoute = Object.groupBy(stations, row => row.route)

test('survey includes all selectable routes and each map pin in order', () => {
  const net = seoulNetwork(db)
  assert.deepEqual(Object.keys(byRoute), Object.keys(net))
  for (const [route, rows] of Object.entries(byRoute)) {
    assert.deepEqual(rows.map(r => [r.index, r.id, r.name, r.x, r.z]),
      net[route].stops.map((s, i) => [i, s.code, s.name, s.x, s.y]))
    for (const row of rows) {
      assert.ok(Number.isFinite(row.lat+row.lon+row.d))
      assert.ok(row.transfers.every(name => name && name !== row.routeName))
      for (const index of [row.forward, row.reverse]) {
        if (index !== null) assert.ok(rows[index] && Math.abs(row.index-index) === 1)
      }
    }
  }
  assert.equal(byRoute.K9X.filter(s => s.boardable).length, 16)
  assert.equal(byRoute.K9X.filter(s => !s.boardable).length, 21)
})

test('survey keeps both circular directions and the one-way Eungam loop', () => {
  const {K2, K6} = byRoute
  for (const direction of ['forward', 'reverse']) {
    assert.equal(K2.filter(s => s[direction] !== null).length, 43)
  }
  const dangsan = K2.find(s => s.id === '237')
  assert.equal(K2[dangsan.forward].name, '합정')
  assert.equal(K2[dangsan.reverse].name, '영등포구청')
  assert.deepEqual(dangsan.transfers, ['9호선'])
  assert.deepEqual(K6.slice(0,7).map(s => s.name), ['응암','역촌','불광','독바위','연신내','구산','응암'])
  assert.ok(K6.slice(0,7).every(s => s.reverse === null))
  assert.equal(K6[7].reverse, 6)
  assert.equal(K6[6].forward, 7)
  for (const name of ['신촌','양평']) {
    assert.ok(stations.filter(s => s.name === name).every(s => !s.transfers.length))
  }
})

test('services that call at the same platform read the same finish',()=>{
  const shared=[['K117',['Kc','Kf']],['K118',['Kc','Kf']],['K119',['Kc','Kf']],['K121',['Kc','Kf','KfG']],['K335',['Kc','KcN','KcS']],
    ...['U110','U114','U119','U125'].map(id=>[id,['Kj','KjD']])]
  for(const [id,[first,...rest]] of shared)for(const route of rest){
    assert.deepEqual(stationSurvey(route,id),stationSurvey(first,id),route+'/'+id)
    for(const dir of [1,-1])assert.deepEqual(platformDetails(route,id,dir),platformDetails(first,id,dir),route+'/'+id+'/'+dir)
  }
})
