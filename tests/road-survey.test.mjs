import {test} from 'node:test'
import assert from 'node:assert/strict'
import {surveyRoads} from '../src/scene/road-survey.ts'

// Consecutive segments straddling a 250 m tile edge in seoul-streets.bin.
const east=[5937.5,2015.3,5980.4,2031.5,14,0,4,0,0,6461,719,0,0,-1,0,0,0,0,0,0,0,0,'','',1]
const next=[5980.4,2031.5,6022.6,2047.1,14,0,4,0,0,6461,1178,0,-1,1,0,0,0,0,0,0,0,0,'','',1]
test('Achasan-ro keeps three lanes per carriageway and identical end points across tiles',()=>{
  const [a]=surveyRoads([east])
  const [b]=surveyRoads([next])
  const [west]=surveyRoads([[7545,2613,7502,2596.9,14,0,4,0,0,4552,570,0,-2,1]])
  for(const row of [a,b,west]){
    assert.equal(row[6],3)
    assert.equal(row[7],0)
    assert.ok(Math.abs((row[4]-.62)/3-3.25)<1e-9)
  }
  assert.deepEqual(a.slice(2,4),b.slice(0,2))
  assert.deepEqual(a.slice(9),east.slice(9))
  assert.ok(a[1]<east[1]&&west[1]>2613)
  assert.equal(east[6],4)
})

test('Noryangjin-ro bus lanes are on the median, separate from Nodeul-ro',()=>{
  const original=[
    [-4544.5,5916.7,-4503.5,5904.5,17,0,5,0,0,2220,648,0,-5,0,0,0,39,0,0,0,0,0,'','',1],
    [-2235,5908,-2273,5906.9,17,0,5,0,0,8025,740,1,0,-5,0,0,0,41,314,0,0,0,'노량진로','Noryangjin-ro',1],
    [-4056.6,5697.9,-4012.6,5693.1,17,0,5,0,0,2207,2199,0,-2,1,0,0,0,0,0,50,0,0,'','',1],
    [-2205.2,5687.5,-2244.9,5674.6,17,0,5,0,0,3585,28188,0,-7,9,0,0,0,0,0,50,0,0,'','',1]
  ]
  const roads=surveyRoads(original)
  assert.deepEqual(roads.map(r=>r[6]),[3,3,2,2])
  assert.deepEqual(roads.map(r=>r[21]),[2,2,0,0])
  assert.equal(roads[1][22],'노량진로')
  assert.equal(roads[1][11],1)
  assert.equal(roads[1][17],41)
  assert.ok(roads[1][18]>300)
  assert.strictEqual(surveyRoads(roads),roads)
  assert.equal(original[0][21],0)
})

test('a reused chain salt cannot redirect a bridge, side road or opposite direction',()=>{
  for(const [column,value] of [[0,6010],[1,3100],[5,1],[7,1],[8,1],[22,'상계로']]){
    const input=[east.with(column,value)]
    assert.strictEqual(surveyRoads(input),input)
  }
})

test('Manyang-ro and 14ga-gil clear the oblique junction for bus 8641',()=>{
  const rows=[
    [-2983,5852,-2983,5831,7,0,1,1,0,3826,11068,0,0,0,0,0,36,0,0,0,0,0],
    [-2983,5831,-2983,5820,7,0,1,1,0,3826,11278,2,0,0,0,0,0,41,109,0,0,0],
    [-2971,5827,-2983,5820,7,0,1,1,0,2315,367,2,-53,0,0,0,27,41,138,0,0,0]
  ]
  const roads=surveyRoads(rows)
  const [previous,main,branch]=roads
  assert.strictEqual(surveyRoads(roads),roads)
  assert.deepEqual(previous.slice(2,4),main.slice(0,2))
  assert.equal(main[10]-previous[10],10*(previous[1]-previous[3]))
  assert.equal(main[10]+10*(main[1]-main[3]),11388)
  // Perpendicular distance from each sidewalk corner to the other road.
  const distance=(along,lateral)=>(along*12-lateral*7)/Math.hypot(12,7)
  for(const road of [main,branch]){
    assert.ok(distance(road[17]*.1,3.5+1.64+.1)>=3.5)
    assert.ok((road[16]+road[17])*.1<Math.hypot(road[2]-road[0],road[3]-road[1]))
  }
  assert.equal(branch[11],0)
  assert.equal(main[11],2)
  const toJunction=main[1]-main[3]-main[18]*.1
  assert.ok(distance(toJunction-2.54,3.5+.62)>3.5+.21)
  assert.ok(distance(toJunction-2.09,3.5+.76+1.59/2)>3.5)
})

test('Dongho-ro stays outside the platforms of Oksu station',()=>{
  const beside=[3486,2684,3472,2645,17,1,5,0,0,1884,954,0,2,5,38,38]
  const beyond=[3456,2584,3446,2546,17,1,5,0,0,1884,1999,0,-2,6,38,38]
  const [near,far]=surveyRoads([beside,beyond])
  // The way runs 12.4 m from the middle of the tracks, the platform ends at 7.7 m.
  assert.ok(12.4-near[4]/2>7.7)
  assert.equal(near[6],2)
  assert.deepEqual(near.slice(0,4),beside.slice(0,4))
  assert.strictEqual(far,beyond)
  assert.equal(surveyRoads([near])[0],near)
})

test('Dongil-ro halves carry four lanes each and stay beside one median',()=>{
  const original=[
    [7055,-10876.5,7063,-10836.5,27,0,8,0,0,1292,9684,0,2,-2,0,0,0,0,0,50,0,0,'','',1],
    [7063,-10836.5,7072,-10795.4,27,0,8,0,0,1292,10092,0,-2,0,0,0,0,0,0,50,0,0,'','',1],
    [7090,-10842.5,7082,-10882.5,27,0,8,0,0,7264,9129,0,2,-2,0,0,0,0,0,50,0,0,'','',1]
  ]
  const [a,b,back]=surveyRoads(original)
  for(const row of [a,b,back])assert.deepEqual([row[4],row[6],row[7]],[13.62,4,0])
  assert.deepEqual(a.slice(2,4),b.slice(0,2))
  // Perpendicular gap between the inner edges of the two carriageways.
  const [x,z,u,v]=back,l=Math.hypot(u-x,v-z)
  const gap=Math.abs((a[2]-x)*(v-z)-(a[3]-z)*(u-x))/l-13.62
  assert.ok(gap>.2&&gap<1.6,String(gap))
  const rows=surveyRoads(original)
  assert.strictEqual(surveyRoads(rows),rows)
  const north=[original[0].with(1,-12000)]
  assert.strictEqual(surveyRoads(north),north)
})
