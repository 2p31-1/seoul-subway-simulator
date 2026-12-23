import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import observations from '../native/metal/src/port/data/platform-details.json' with {type:'json'}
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
      }else if(['postColor','exitPostColor','bench','tile','band','base','floor','beam','ceiling','guide','tiled'].includes(k)){
        assert.match(v,/^#[0-9a-f]{6}$/i)
        assert.equal(record[k],parseInt(v.slice(1),16))
      }else{
        if(k==='lights')assert.ok(['line','disc','panel','cross','along'].includes(v))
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
  test('Yangjae Citizen’s Forest keeps the mural on both walls and the seats on their photographed side, direction '+dir,()=>{
    const {m,boxes,posts,sweeps}=inspect('Kg','D09',dir)
    for(const service of [1,-1]){
      const side=shape=>(shape.x<m.platformAxis)===(service===dir),axis=service===dir?0:m.gap
      const {bench}=platformDetails('Kg','D09',service)
      const columns=posts.filter(p=>side(p)&&p.key==='paint'&&p.h>3)
      assert.ok(columns.length>4&&columns.every(p=>p.r===.64&&Math.abs(p.x-axis)-p.r>m.edge+1.4))
      assert.ok(boxes.some(b=>side(b)&&b.key==='chrome'&&b.h>1))
      // One pad at each door and no line along the platform.
      const tactile=sweeps.filter(s=>side(s)&&s.key==='bumps'&&s.z-s.a>1.5)
      assert.equal(tactile.length,m.c.line.train.count*m.c.line.train.doors.length)
      const seats=boxes.filter(b=>side(b)&&b.key==='paint'&&b.l===1.64&&b.h===.05)
      if(bench===undefined)assert.equal(seats.length,0)
      else assert.ok(seats.length>2&&seats.every(b=>b.color===bench&&columns.every(p=>Math.abs(p.x-b.x)>p.r+b.w/2)))
    }
  })
  test('Cheonggyesan marks the columns beside the stairs on either platform, direction '+dir,()=>{
    const {m,posts}=inspect('Kg','D10',dir)
    for(const near of [true,false]){
      const columns=posts.filter(p=>p.key==='paint'&&p.h>3&&(p.x<m.platformAxis)===near)
      const colors=new Set(columns.map(p=>p.color.getHex())),count=[...colors].map(c=>columns.filter(p=>p.color.getHex()===c).length)
      assert.equal(colors.size,2)
      assert.ok(Math.min(...count)>=2&&Math.max(...count)>=3,count.join())
    }
  })
  test('short-platform seating and split ceiling beams follow their observed side, direction '+dir,()=>{
    // Ui-Sinseol benches are single slabs.
    for(const [route,id,service,height,each] of [['Kl','S111',-1,.425,1]]){
      const {m,boxes}=inspect(route,id,dir)
      const detail=platformDetails(route,id,service)
      const seats=boxes.filter(b=>b.key==='paint'&&b.y===m.floor+height&&b.color===detail.bench)
      assert.equal(seats.length,2*(each||(detail.benchSeatCount??5)))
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
  test('one-way loop and single islands select physical bench rows, direction '+dir,()=>{
    for(const [route,id,service,loop] of [['K6','611',1,true],['K5','538',-1,false]]){
      const {m,boxes}=inspect(route,id,dir)
      const detail=platformDetails(route,id,service)
      const measured=boxes.filter(b=>b.key==='paint'&&b.y===m.floor+.432&&b.color===detail.bench)
      assert.ok(measured.length,route+'/'+id)
      assert.ok(measured.every(b=>(b.x<m.platformAxis)===(loop||dir===service)),route+'/'+id)
      assert.ok(measured.every(b=>m.aprons.some(p=>b.x-b.w/2>p.left&&b.x+b.w/2<p.right)))
    }
  })
}
