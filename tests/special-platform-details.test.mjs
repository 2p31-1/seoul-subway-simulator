import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {incheonTerminal} from '../src/scene/incheon-terminal.ts'
import {yeongdeungpoLayout} from '../src/scene/yeongdeungpo.ts'
import {platformDetails} from '../src/scene/platform-details.ts'

// Capture station primitives in a frame fixed to the increasing route
// kilometre, without allocating any GPU buffers or mounting a window.
function inspect(route,dir){
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
  const course=new Course(plan.line,dir,tracks)
  return id=>{
    const st=course.stations.find(p=>p.stop.code===id)
    const kit=new Map()
    kit.keep=x=>x
    kit.has=()=>true
    kit.ownSign=()=>{}
    kit.material=()=>({})
    const m=new Station(course,kit,st,{},null,{})
    const boxes=[],posts=[],sweeps=[]
    const b=m.batch
    const position=(d,x)=>[Math.round((d-st.d)*dir*1000),Math.sign(x-m.platformAxis)*dir]
    b.add=()=>{}
    b.box=(mat,d,x,y,w,h,l,color)=>boxes.push({d,x,pos:position(d,x),y:y-m.floor,w,h,l,color})
    b.pole=(mat,d,x,y,r,h,color)=>posts.push({d,x,pos:position(d,x),y:y-m.floor,r,h,color})
    b.sweep=(mat,a,z,profile,color)=>sweeps.push({mat,color,length:z-a,side:position(a,profile[0][0])[1]})
    if(id==='161'){
      for(const part of [m.slideA,m.slideB,m.steps])part.add=()=>{}
      incheonTerminal(b,st,m.labels,m.floor,m.gap,[m.slideA,m.slideB],()=>{},m.steps)
    }else{
      if(id!=='139')m.platform()
      m.canopy()
    }
    return {boxes,posts,sweeps,course,st}
  }
}

function fixed(objects,match,side){
  const found=objects.filter(match)
  assert.ok(found.length)
  if(side)assert.ok(found.every(o=>o.pos[1]===side))
  return found.map(o=>o.pos).sort()
}

for(const [route,id] of [['K3','335'],['Kc','K114']]){
  test(route+' Oksu columns and window seats stay on the photographed platform when the train reverses',()=>{
    const outbound=platformDetails(route,id,1),inbound=platformDetails(route,id,-1)
    const sides=[1,-1].map(dir=>{
      const {posts,boxes,sweeps}=inspect(route,dir)(id)
      const positions=[
        fixed(posts,p=>p.color===outbound.postColor&&p.h>3,-1),
        fixed(boxes,b=>b.color===inbound.bench&&b.y<.5,1)
      ]
      if(route==='K3'){
        assert.deepEqual(sweeps.filter(p=>p.mat==='oksu-mosaic'&&p.length>100).map(p=>p.side),[-1])
        assert.deepEqual(sweeps.filter(p=>p.color===0xac7658).map(p=>p.side),[1,1])
        for(const [side,row] of [[-1,outbound],[1,inbound]]){
          positions.push(fixed(posts,p=>p.r===.224&&p.h===row.baseHeight&&Math.abs(p.y-p.h/2)<.001,side))
        }
      }else positions.push(fixed(posts,p=>p.color===outbound.band,-1))
      return positions
    })
    assert.deepEqual(sides[0],sides[1])
  })
}

test('Line 1 and 7 details follow their specific decks, shared islands and numbered platforms',()=>{
  const positions=[1,-1].map(dir=>{
    const read=inspect('K1',dir)
    const detail=id=>platformDetails('K1',id,0)
    const hall=read('139'),local=platformDetails('K1','139',1)
    assert.ok(hall.sweeps.some(p=>p.color===detail('139').ceiling))
    const piers=hall.posts.filter(p=>p.color===local.postColor)
    assert.ok(piers.length)
    for(const {d,x} of piers){
      const axes=yeongdeungpoLayout(hall.course,hall.st,d)
      assert.ok(Math.abs(x-(axes[1]+axes[2])/2)<.001)
    }
    assert.ok(read('140').boxes.some(p=>p.color===detail('140').ceiling))
    const guro=read('141')
    assert.ok(guro.sweeps.some(p=>p.color===detail('141').ceiling))
    assert.ok(guro.boxes.some(p=>p.h===detail('141').baseHeight&&Math.abs(p.y-p.h/2)<.001))
    // Guil: the upper deck, the island and platform 1 all have blue sheets.
    const lower=read('142')
    assert.deepEqual(lower.sweeps.filter(p=>p.color===platformDetails('K1','142',-1).ceiling).map(p=>p.side).sort(),[-1,1,1])
    const guil=lower.boxes.filter(p=>p.color===detail('142').bench&&p.w===.444)
    assert.ok(guil.length&&guil.length%4===0)
    const seven=inspect('K7',dir),jangam=seven('709')
    const lining=platformDetails('K7','728',1).ceiling
    // One photo takes in both platforms at Jayang under the same teal vault.
    assert.deepEqual(seven('728').sweeps.filter(p=>p.color===lining).map(p=>p.side).sort(),[-1,1])
    const terminal=read('161'),island=detail('161')
    const grid=terminal.posts.filter(p=>p.color===island.postColor)
    assert.ok(grid.length)
    const offsets=grid.map(p=>p.pos[0]+(dir<0?64300:0)).sort()
    const seat=platformDetails('K7','709',1).bench
    return [offsets,guil.map(p=>p.pos[0]).sort(),fixed(jangam.boxes,p=>p.color===seat,1)]
  })
  assert.deepEqual(positions[0],positions[1])
})
