import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import observations from '../src/seoul/platform-details.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {platformDetails} from '../src/scene/platform-details.ts'

test('platform detail keys match a station and override shared observations one field at a time',()=>{
  const net=seoulNetwork(db),seen=new Set()
  for(const row of observations){
    const {route,id,dir,...features}=row
    const key=[route,id,dir].join('/')
    assert.ok(net[route]?.stops.some(s=>s.code===id),key)
    assert.ok([-1,0,1].includes(dir)&&!seen.has(key),key)
    seen.add(key)
    const record=platformDetails(route,id,dir)
    for(const [k,v] of Object.entries(features)){
      if(k==='post'){
        assert.ok(['round','square'].includes(v))
        assert.equal(record.round,v==='round')
      }else if(['postColor','exitPostColor','bench','tile','band','base','floor','beam','ceiling'].includes(k)){
        assert.match(v,/^#[0-9a-f]{6}$/i)
        assert.equal(record[k],parseInt(v.slice(1),16))
      }else{
        if(k==='lights')assert.ok(['line','disc','panel','cross'].includes(v))
        else if(k==='baseHeight')assert.ok(v>0&&v<2)
        else if(k==='benchSeatCount')assert.ok(Number.isInteger(v)&&v>=1&&v<=8)
        else assert.equal(k,'forest')
        assert.equal(record[k],v)
      }
    }
    if(dir!==0){
      for(const [k,v] of Object.entries(platformDetails(route,id,0))){
        if(!(k==='round'?'post' in row:k in row))assert.equal(record[k],v)
      }
    }
  }
  assert.deepEqual(platformDetails('M','D09',1),{})
})

function inspect(route,id,dir){
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
  const course=new Course(plan.line,dir,tracks)
  const st=course.stations.find(p=>p.stop.code===id)
  const kit={material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}}
  const m=new Station(course,kit,st,{},null,{})
  const boxes=[],posts=[],sweeps=[]
  const b=m.batch
  for(const batch of [b,m.slideA,m.slideB,m.steps])batch.add=()=>{}
  b.pole=(key,d,x,y,r,h,color)=>posts.push({key,d:d-st.d,x,y,r,h,color})
  b.box=(key,d,x,y,w,h,l,color)=>boxes.push({key,d:d-st.d,x,y,w,h,l,color})
  b.sweep=(key,a,z,points,color)=>sweeps.push({key,a,z,x:points[0][0],color})
  m.platform()
  m.platformDoors()
  m.furniture()
  m.canopy()
  return {m,boxes,posts,sweeps}
}

for(const dir of [1,-1]){
  test('Yangjae Citizen’s Forest keeps the mural, column and seats on their photographed side, direction '+dir,()=>{
    const {m,boxes,posts,sweeps}=inspect('Kg','D09',dir)
    const edge=m.platformAxis
    for(const service of [1,-1]){
      const side=shape=>(shape.x<edge)===(service===dir)
      const detail=platformDetails('Kg','D09',service)
      assert.ok(sweeps.some(s=>side(s)&&s.key==='paving'&&s.color===detail.floor))
      const columns=posts.filter(p=>side(p)&&p.key==='base'&&p.h===m.y-m.floor)
      assert.ok(columns.some(p=>p.color===detail.postColor))
      assert.ok(columns.every(p=>Math.abs(p.x-(service===dir?0:m.gap))-p.r>m.edge+1.4))
      const boards=boxes.filter(b=>side(b)&&b.key==='rubber'&&b.w>2&&b.y>m.floor+2)
      assert.ok(boards.every(b=>columns.every(p=>Math.abs(p.d-b.d)>p.r+b.l/2||Math.abs(p.x-b.x)>p.r+b.w/2)))
      assert.ok(boxes.some(b=>side(b)&&b.key==='chrome'&&b.h>1))
      const downlights=posts.filter(p=>side(p)&&p.key==='lamp'&&p.y===m.y-.26)
      const strips=boxes.filter(b=>side(b)&&b.key==='lamp'&&b.y===m.y-.26)
      // The strips leave out the opening above the stairs.
      const [from,to]=m.hall.well.map(d=>d-m.st.d),shaft=[...new Set(downlights.map(p=>p.d))].filter(d=>d>from-1.3&&d<to+1.3)
      assert.ok(shaft.length&&strips.length===downlights.length-shaft.length)
      assert.ok(strips.every(b=>b.d<=from-1.3||b.d>=to+1.3))
      assert.ok(downlights.every(p=>Math.abs(p.x-(service===dir?0:m.gap))<m.edge+1.2))
      assert.ok(strips.every(p=>Math.abs(p.x-(service===dir?0:m.gap))>m.edge+3))
      const tactile=sweeps.filter(s=>side(s)&&s.key==='bumps')
      assert.equal(tactile.length,m.c.line.train.count*m.c.line.train.doors.length)
      assert.ok(tactile.every(s=>s.z-s.a<2.5))
      const seats=boxes.filter(b=>side(b)&&b.y===m.floor+.432&&b.key==='paint')
      if(detail.bench!=null){
        assert.ok(seats.length&&seats.every(b=>b.color===detail.bench))
        assert.ok(seats.every(b=>Math.abs(b.d)>12&&columns.every(p=>Math.abs(p.x-b.x)>p.r+b.w/2)))
      }
    }
  })
  test('Cheonggyesan marks only the exit column on either platform, direction '+dir,()=>{
    const {m,posts}=inspect('Kg','D10',dir)
    for(const service of [1,-1]){
      const detail=platformDetails('Kg','D10',service)
      const columns=posts.filter(p=>p.key==='base'&&p.h===m.y-m.floor&&(p.x<m.platformAxis)===(dir===service))
      const marked=columns.filter(p=>p.color===detail.exitPostColor)
      assert.equal(marked.length,1)
      assert.ok(Math.abs(marked[0].d)<.01)
      assert.ok(columns.length>3&&columns.every(p=>p===marked[0]||p.color===detail.postColor))
    }
  })
  test('short-platform seating and split ceiling beams follow their observed side, direction '+dir,()=>{
    for(const [route,id,service] of [['Kl','S111',-1],['Km','G102',1]]){
      const {m,boxes}=inspect(route,id,dir)
      const detail=platformDetails(route,id,service)
      const seats=boxes.filter(b=>b.key==='paint'&&b.y===m.floor+.432&&b.color===detail.bench)
      assert.equal(seats.length,2*(detail.benchSeatCount??5))
      assert.ok(seats.every(b=>(b.x<m.platformAxis)===(service===dir)))
      assert.ok(seats.every(b=>Math.abs(b.d)+b.l/2<m.st.half&&Math.abs(b.d)>11))
    }
    const {m,boxes}=inspect('K1','131',dir)
    const beams=boxes.filter(b=>b.key==='steel'&&b.y===m.y-.037&&b.h===.137)
    const measured=beams.filter(b=>b.color===platformDetails('K1','131',-1).beam)
    assert.ok(measured.length)
    const [from,to]=m.hall.well.map(d=>d-m.st.d),over=b=>b.d>from&&b.d<to
    const whole=beams.filter(b=>!over(b))
    assert.equal(measured.filter(b=>!over(b)).length*2,whole.length)
    assert.ok(measured.every(b=>(b.x<m.platformAxis)===(dir===-1)))
    assert.ok(whole.every(b=>Math.abs(Math.abs(b.x-m.platformAxis)-b.w/2)<1e-6))
    // Beams end at the opening above either flight.
    for(const b of beams.filter(over))for(const f of m.hall.flights)assert.ok(Math.abs(b.x-f.x)>=(b.w+f.width)/2)
  })
  test('one-way loop and single and paired islands select physical bench rows, direction '+dir,()=>{
    for(const [route,id,service,loop] of [['K6','611',1,true],['K5','538',-1,false],['Kd','K246',1,false]]){
      const {m,boxes}=inspect(route,id,dir)
      const detail=platformDetails(route,id,service)
      const measured=boxes.filter(b=>b.key==='paint'&&b.y===m.floor+.432&&b.color===detail.bench)
      assert.ok(measured.length,route+'/'+id)
      assert.ok(measured.every(b=>(b.x<m.platformAxis)===(loop||dir===service)),route+'/'+id)
      assert.ok(measured.every(b=>m.aprons.some(p=>b.x-b.w/2>p.left&&b.x+b.w/2<p.right)))
    }
  })
}
