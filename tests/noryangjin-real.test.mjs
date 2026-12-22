import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {hanLayout,hanSiding} from '../src/scene/han.ts'

const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))

function station(dir,type){
  const key=type==='서울 급행'?'K1S':'K1'
  const run=runs.find(r=>r[1]===type&&r[2]===key&&r[3]===dir&&r[4].some(([i])=>db[key].stops[i][1]==='노량진'))
  const {plan,tracks}=departure(db,key,run[4][0][0],dir,{run,at:0,runs:[],day:0})
  const c=new Course(plan.line,dir,tracks)
  const st=c.stations.find(s=>s.stop.name==='노량진')
  const {positions}=hanLayout(c,st.d),zero=positions[2]+dir*2.6
  const u=x=>(x-zero)*dir
  // Defer the browser's canvas/texture uploads, run the real geometry jobs.
  const station=new Station(c,{},st,{},null,{})
  const boxes=[],faces=[],roofs=[],skins=[],doors=new Set()
  for(const b of [station.batch,station.slideA,station.slideB,station.steps]){
    b.add=()=>{}
    b.face=(key,d,x,y,w,h,yaw)=>faces.push({key,d,u:u(x),y,w,h,yaw})
    b.pole=(key,d,x,y,r,h)=>boxes.push({key,d,x,u:u(x),y,w:2*r,h,l:2*r})
    b.box=(key,d,x,y,w,h,l)=>{
      boxes.push({key,d,x,u:u(x),y,w,h,l})
      if(key==='glass'&&h>2&&y<3)doors.add(Math.round(u(x)/2)*2)
    }
    b.sweep=(key,a,z,profile,color,tile,step,shift)=>{
      const heights=profile.map(([,h])=>h),xs=profile.map(([x])=>x)
      if(shift&&key==='cement'&&z-a>200&&Math.max(...heights)<.6){
        const x=shift(st.d),lo=Math.min(...heights),hi=Math.max(...heights)
        boxes.push({key,d:(a+z)/2,x,u:u(x),y:(lo+hi)/2,w:Math.max(...xs)-Math.min(...xs),h:hi-lo,l:z-a})
      }
      if(key==='base'&&profile.some(([,y])=>y>4.6&&y<5.2)){
        roofs.push(profile.map(([x])=>u(x)))
        skins.push({top:Math.max(...heights)-Math.min(...heights)>.45,color})
      }
    }
  }
  station.platform()
  station.platformDoors()
  station.canopy()
  return {c,st,boxes,faces,roofs,skins,doors,labels:station.labels}
}

for(const dir of [1,-1])for(const type of ['일반','일반·급행선','서울 급행']){
  test(`Noryangjin keeps low platforms 6 and 7 bare and signs on the street frontage (${type} ${dir})`,()=>{
    const {c,st,boxes,faces,roofs,skins,doors,labels}=station(dir,type)
    const decks=boxes.filter(b=>b.key==='cement'&&b.l>200&&b.y>0&&b.y+b.h/2<.6)
    assert.equal(decks.length,2)
    assert.ok(decks[0].u>9&&decks[0].u<13&&decks[1].u>24)
    for(const deck of decks){
      const lo=deck.u-deck.w/2,hi=deck.u+deck.w/2
      for(const d of [st.d-deck.l/2,st.d,st.d+deck.l/2]){
        for(const x of [...hanLayout(c,d).positions,...hanSiding(c,d)])
          assert.ok(Math.abs(x-deck.x)-deck.w/2>=st.edge-.001)
      }
      assert.ok(!roofs.some(p=>Math.max(...p)>lo+.01&&Math.min(...p)<hi-.01))
      const obstruction=boxes.find(b=>b.u>lo+.1&&b.u<hi-.1&&Math.abs(b.d-st.d)<90&&b.y>.55&&b.y<5)
      assert.equal(obstruction,undefined)
    }
    // Every canopy has a light weather skin above the dark surveyed soffit.
    assert.deepEqual([true,false].map(top=>skins.filter(p=>p.top===top).length),[4,4])
    for(const p of skins)assert.equal(p.color===0x858c8c,p.top)
    // 1, 2, 4 and 5 retain their glazed door lines on all three routes.
    assert.deepEqual([...doors].sort((a,b)=>a-b),[-30,-20,-4,4])
    const signs=faces.filter(f=>f.key===labels.exterior||f.key===labels.liftName)
    assert.equal(signs.length,2)
    const [lift,entrance]=signs.sort((a,b)=>a.u-b.u)
    assert.ok(lift.u< -51&&Math.sin(lift.yaw)*dir<-.99)
    assert.ok(entrance.u< -43&&entrance.y<11&&Math.cos(entrance.yaw)*dir<-.99)
  })
}
