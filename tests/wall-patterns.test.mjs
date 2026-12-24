import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import rows from '../native/metal/src/port/data/wall-patterns.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {finishPitch} from '../src/scene/platform-finish.ts'
import {stationPlaque} from '../src/scene/station-plaques.ts'

const courses={}
for(const route of ['K2','K2S','K2D','K3','K4','K5','K5M','K6','K7'])for(const dir of [1,-1]){
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
  courses[route+dir]=new Course(plan.line,dir,tracks)
}
const build=(route,id,dir)=>{
  const course=courses[route+dir],st=course.stations.find(s=>s.stop.code===id)
  const m=new Station(course,{has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
  m.platform()
  return m
}
test('wall patterns name real underground platforms once and use printed joints',()=>{
  const net=seoulNetwork(db),seen=new Set()
  for(const {route,id,dir,wall,tile,layers=[]} of rows){
    const key=[route,id,dir].join('/')
    assert.ok(net[route].stops.some(s=>s.code===id),key)
    assert.ok([0,1,-1].includes(dir)&&!seen.has(key),key);seen.add(key)
    if(wall)assert.ok('wall-'+wall in finishPitch,key)
    const colors=[tile,...layers.flatMap(l=>[l.color,l.rimColor,...Object.values(l.colors??{})])].filter(Boolean)
    for(const c of colors)assert.match(c,/^#[0-9a-f]{6}$/,key)
    for(const l of layers)if(l.rows)assert.ok(l.rows.every(r=>r.length===l.rows[0].length&&[...r].every(c=>c==='.'||l.colors[c])),key)
  }
})
test('patterns stay on the wall plane, inside the hall, in both directions',()=>{
  for(const {route,id,dir:side,layers} of rows)if(layers)for(const dir of side?[side]:[1,-1]){
    const course=courses[route+dir],st=course.stations.find(s=>s.stop.code===id)
    const m=new Station(course,{has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
    let layered=0
    const sweep=m.batch.sweep.bind(m.batch)
    m.batch.sweep=(key,a,z,p,...rest)=>{
      const x=p[0][0],near=Math.min(Math.abs(x-m.wall),Math.abs(x-m.farWall))
      if(/^wall-|^paint$/.test(key)&&near>.006&&near<.03&&p.every(q=>q[0]===x)){
        layered++
        assert.ok(a>=m.a-1e-6&&z<=m.z+1e-6,id)
        assert.ok(p.every(q=>q[1]<=m.y+1e-6),id)
      }
      sweep(key,a,z,p,...rest)
    }
    m.platform()
    assert.ok(layered>=2,route+id)
    for(const g of m.batch.meshes.values())assert.ok(g.p.every(Number.isFinite)&&g.c.every(v=>v>=0),id)
  }
})
test('one-sided photographs leave the opposite wall unchanged',()=>{
  const {batch}=build('K3','341',1)
  assert.ok(batch.meshes.has('wall-brick')&&batch.meshes.has('wall-square'))
})
test('capsule boards belong to underground platforms and keep the strip behind them',()=>{
  const at=(route,id)=>{const c=courses[route+1];return stationPlaque(c.line,c.stations.find(s=>s.stop.code===id))}
  for(const [route,id] of [['K3','325'],['K3','349'],['K4','416'],['K4','434']])assert.equal(at(route,id).bands[0][0],2.49)
  assert.ok(at('K4','440').bands[0][0]>3)
  for(const [route,id] of [['K3','314'],['K3','335'],['K4','421'],['K4','411']])assert.equal(at(route,id),undefined)
  // The posts in front of the platform windows carry a lit capsule.
  for(const id of ['409','410','412','431'])assert.ok(at('K4',id))
  // The hung boards from Geumjeong to Oido have no strip on a wall.
  for(const id of ['443','450','456']){
    const panel=at('K4',id)
    assert.equal(panel.bands,undefined)
    assert.ok(Math.abs(panel.width/panel.height-panel.px/panel.py)<.001)
  }
  // Renewed and extended stations have boards or bare letters and no strip.
  for(const [route,id] of [['K3','317'],['K3','329'],['K3','350'],['K4','405'],['K4','413'],['K4','435']]){
    const panel=at(route,id)
    assert.deepEqual(panel.bands,[])
    assert.ok(Math.abs(panel.width/panel.height-panel.px/panel.py)<.02,id)
  }
  assert.ok(at('K3','351').bands.every(([h])=>h>3.4))
})
test('tile joints keep millimetre texture coordinates at the far end of the line',()=>{
  const {batch,st}=build('K4','440',1)
  assert.ok(st.d>40000)
  for(const key of ['wall-square','paving']){
    const uv=batch.meshes.get(key).uv
    // Half of a 256 px texel is 0.002 of a repeat.
    for(let i=1;i<uv.length;i+=2)assert.ok(Math.abs(Math.fround(uv[i])-uv[i])<.0001,key+' '+uv[i])
  }
})
