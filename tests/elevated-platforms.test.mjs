import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {platformDetails} from '../src/scene/platform-details.ts'

// Record the model calls using the real aprons. Nothing is mounted or rendered.
let cached
function observe(route,id,dir,doors=false){
  if(cached?.line.code!==route||cached.dir!==dir){
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
    cached=new Course(plan.line,dir,tracks)
  }
  const c=cached,st=c.stations.find(s=>s.stop.code===id)
  const m=new Station(c,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{})
  const log={box:[],sweep:[],pole:[],face:[],rod:[]}
  const leaves=[[],[]]
  for(const [i,b] of [m.batch,m.slideA,m.slideB,m.steps].entries()){
    b.add=b.quad=()=>{}
    for(const method of Object.keys(log))b[method]=(...args)=>{
      if(i===0)log[method].push(args)
      else if(i<=2&&method==='box')leaves[i-1].push(args)
    }
  }
  m.platform()
  if(doors)m.platformDoors()
  m.canopy()
  return {...log,leaves,st,aprons:m.aprons,f:m.floor,axis:m.gap/2}
}

for(const dir of [1,-1]){
  test('Konkuk University preserves the slide groups below a single roof light, direction '+dir,()=>{
    const {box,sweep,leaves,st,f,axis}=observe('K2','212',dir,true)
    assert.equal(sweep.filter(([mat,,,,paint])=>mat==='glass'&&paint===0xb0ccce).length,2)
    assert.equal(sweep.filter(([mat,,,,paint])=>mat==='glass'&&paint===0xd9e9ee).length,1)
    for(const group of leaves){
      const panes=group.filter(([mat])=>mat==='glass')
      assert.equal(panes.length,40)
      assert.ok(panes.every(([,,,y,,h])=>y+h/2<f+1.6))
    }
    const kiosks=box.filter(([,,,,,,,paint])=>paint===0x171920)
    assert.equal(kiosks.length,1)
    assert.ok((kiosks[0][2]-axis)*dir<0)
    assert.equal((kiosks[0][1]-st.d)*dir,25)
  })

  test('Sindap garden and Yongdap assistance point remain on the Sinseol-dong platform, direction '+dir,()=>{
    const {sweep,st,axis}=observe('K2S','211-2',dir)
    const beds=sweep.filter(([mat,,,,paint])=>mat==='stone'&&paint===0x88755f)
    assert.equal(beds.length,2)
    assert.ok(beds.every(([,,,profile])=>profile.every(([x])=>(x-axis)*dir<0)))
    const lights=sweep.filter(([mat,,,,paint])=>mat==='glass'&&paint===0x43d4e6)
    assert.ok(lights.length>15)
    assert.ok(lights.every(([,a,z])=>z<=st.d-6||a>=st.d+6))
    const station=observe('K2S','211-1',dir)
    const help=station.box.filter(([,,,,,,,paint])=>paint===0xc82e32)
    assert.equal(help.length,1)
    assert.ok((help[0][2]-station.axis)*dir<0)
    assert.ok(Math.abs((help[0][1]-station.st.d)*dir-15.1)<1e-6)
  })

  test('Through roads stay clear of the northbound wall and cladding, direction '+dir,()=>{
    for(const [route,id] of [['K1S','P151'],['K1S','P159'],['K1D','P151']]){
      const {sweep,box,pole,axis,aprons}=observe(route,id,dir)
      const wall=sweep.filter(([mat,,,,paint])=>mat==='glass'&&paint===(id==='P151'?0x7ac4cc:0xb8d0dc))
      assert.equal(wall.length,1)
      const edge=dir>0?aprons[1].right:aprons[0].left
      assert.ok(wall[0][3].every(([x])=>x===edge))
      const detail=platformDetails(route,id,-1)
      const posts=detail.round?pole.filter(([,,,,,h,paint])=>h>3&&paint===detail.postColor):
        box.filter(([,,,,,h,,paint])=>h>3&&paint===detail.postColor)
      assert.ok(posts.length>5&&posts.every(([,,x])=>(x-axis)*dir>0))
    }
  })

  test('Blue bracing sits outside U-Line glazing, away from the passenger aisle, direction '+dir,()=>{
    const {rod,box,sweep,aprons}=observe('Kj','U118',dir)
    assert.equal(rod.filter(([,,,,paint])=>paint===0x267c9e).length,20)
    assert.equal(sweep.filter(([mat,,,,paint])=>mat==='glass'&&paint===0xb8d0dc).length,2)
    const posts=box.filter(([mat,,,,w,h,l])=>mat==='paint'&&w===.44&&h>3&&l===.49)
    assert.equal(posts.length,10)
    for(const [,,x] of posts)assert.ok(Math.min(Math.abs(x-aprons[0].left),Math.abs(x-aprons[1].right))<.3)
  })

  test('Airport maglev lanterns, terminal plinths and Samdong panels follow physical platforms, direction '+dir,()=>{
    const maglev=observe('Kp','104',dir)
    const lamps=maglev.pole.filter(([mat,,,,r])=>mat==='lamp'&&r===.15)
    // Photos 6446 and 6550 show the same standards on both platforms.
    for(const side of [-1,1])assert.equal(lamps.filter(([,,x])=>(x-maglev.axis)*side>0).length,8)
    for(const id of ['A10','A11']){
      const {pole,axis}=observe('Ke',id,dir)
      const {baseHeight}=platformDetails('Ke',id,-1)
      const posts=pole.filter(([mat,,,,r,h])=>mat==='steel'&&r===.467&&h===baseHeight)
      assert.ok(posts.length>4&&posts.every(([,,x])=>(x-axis)*dir>0))
    }
    const {box,axis}=observe('Kh','K412',dir)
    const trim=box.filter(([,,,,,,,paint])=>paint===0x678f7d)
    assert.equal(trim.length,3)
    assert.ok(trim.every(([,,x])=>(x-axis)*dir<0))
  })
}
