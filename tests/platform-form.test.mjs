import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import rows from '../src/seoul/platform-form.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {gapAt} from '../src/scene/way.ts'
import {formCeiling,platformForm} from '../src/scene/stations/platform-form.ts'

test('each platform form names one real station',()=>{
  const net=seoulNetwork(db),seen=new Set()
  for(const {route,ids,...fields} of rows)for(const id of ids){
    const key=route+'/'+id
    // Several rows can describe one station, but never the same part.
    for(const field in fields){assert.ok(!seen.has(key+field),key+' '+field);seen.add(key+field)}
    assert.ok(net[route]?.stops.some(s=>s.code===id)||net[route+'M']?.stops.some(s=>s.code===id),key)
  }
  assert.equal(platformForm('K5M','P549'),platformForm('K5','P549'))
  assert.equal(platformForm('G','G09'),undefined)
})

// Only the ceiling is drawn here, on its real course.
function ceiling(route,id,dir){
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
  const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code===id)
  const m=new Station(course,{has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
  for(const part of [m.batch,m.slideA,m.slideB,m.steps])part.add=()=>{}
  const sweeps=[],lamps=[],b=m.batch
  b.sweep=()=>{};m.platform()
  b.sweep=(key,a,z,points)=>sweeps.push({key,a:a-st.d,z:z-st.d,points})
  b.box=(key,d,x,y)=>key==='lamp'&&lamps.push({d:d-st.d,x,y})
  b.pole=b.box
  m.canopy()
  return {m,sweeps,lamps}
}

test('lowered ceilings clear the door heads, leave the wire alone and open over the stairs',()=>{
  for(const {route,ids,ceiling:kind} of rows)if(kind)for(const id of [ids[0],ids.at(-1)]){
    const line=id.startsWith('P')?route+'M':route
    for(const dir of [1,-1]){
      const {m,sweeps,lamps}=ceiling(line,id,dir),tag=[id,kind,dir].join(' ')
      const f=m.floor,low=sweeps.filter(s=>(s.key==='base'||s.key==='ceiling-panel'&&s.points[0][1]!==m.y+.043)&&Math.max(...s.points.map(p=>p[1]))<m.y+.15)
      assert.ok(low.length&&lamps.length,tag)
      for(const s of low)for(const [x,h] of s.points){
        assert.ok(h>f+2.7,tag+' headroom '+(h-f))
        // Trains and the contact line pass within 1.6 m of either track.
        if(kind!=='cavern')assert.ok(Math.min(Math.abs(x),Math.abs(x-m.gap))>1.6,tag+' track '+x)
      }
      for(const l of lamps)assert.ok(l.y>f+2.95,tag+' lamp')
      const x=m.side>0?m.gap/2:m.wall+1.26
      const over=low.filter(s=>s.a<-4&&s.z>-4&&s.points.length>1&&
        Math.min(...s.points.map(p=>p[0]))<x-.2&&Math.max(...s.points.map(p=>p[0]))>x+.2)
      assert.equal(over.length,0,tag+' stairs')
    }
  }
})

test('columns between the tracks leave room for both trains, and island skirts have an outer wall',()=>{
  for(const {route,ids,pier,skirt,outer,between} of rows)if(pier||skirt||outer||between)for(const id of ids)for(const dir of [1,-1]){
    const line=id.startsWith('P')?route+'M':route
    const {plan,tracks}=departure(db,line,dir===1?0:db[line].stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code===id)
    const m=new Station(course,{has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
    // Trains to Sinnae use the far road of the island at Saejeol. The piers
    // stand beyond it, between the other two roads.
    const beside=st.siding==='beside',half=beside?(gapAt(course,st.d)-m.gap)/2:m.gap/2,mid=beside?m.gap+half:half
    // Gwangmyeongsageori has a curved wall behind its island only.
    if(id==='748')continue
    assert.equal((m.side<0||beside)&&!m.single,!!(pier||between),id)
    if(!pier&&!between)continue
    let count=0
    m.batch.box=(key,d,x,y,w)=>{if(Math.abs(x-mid)<.01){count++;assert.ok(half-w/2>1.74,id+' '+w)}}
    m.batch.pole=(key,d,x,y,r)=>{if(Math.abs(x-mid)<.01){count++;assert.ok(half-r>1.74,id+' '+r)}}
    m.batch.sweep=(key,a,z,points)=>{if(between)for(const [x] of points)if(Math.abs(x-mid)<.2)assert.ok(half-Math.abs(x-mid)>1.74,id)}
    m.platform()
    assert.ok(count>(between?15:40),id+' '+count)
  }
})

test('a wall down the middle leaves both aisles and the stairs open',()=>{
  for(const {route,ids,core} of rows)if(core)for(const id of ids)for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code===id)
    const m=new Station(course,{has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{}),b=m.batch
    assert.ok(m.side>0,id)
    m.platform()
    const walls=[],posts=[]
    b.pole=(key,d,x,y,r)=>r>.3&&posts.push(x);b.box=b.face=b.wrap=b.rod=()=>{}
    b.sweep=(key,a,z,points)=>points[0][1]===m.floor&&Math.abs(Math.abs(points[0][0]-m.gap/2)-.9)<.01&&walls.push({a:a-st.d,z:z-st.d,x:points[0][0]})
    m.furniture()
    assert.equal(walls.length,4,id);assert.equal(posts.length,0,id+' columns')
    for(const w of walls){
      assert.ok(Math.min(w.x-m.edge,m.gap-m.edge-w.x)>3,id+' aisle')
      assert.ok(w.z<-13||w.a>-.2,id+' foot of the stairs')
    }
  }
})

test('open metal ceilings stay above the walkway and leave the stairs open',()=>{
  for(const {route,ids,grille} of rows)if(grille)for(const id of ids)for(const dir of [1,-1]){
    const {m,sweeps}=ceiling(route,id,dir),panels=sweeps.filter(s=>s.key.startsWith('panel-')),tag=id+' '+dir
    assert.ok(panels.length>=2,tag+' '+panels.length)
    const x=m.side>0?m.gap/2:m.wall+1.26
    for(const {a,z,points} of panels){
      for(const [q,h] of points){
        assert.ok(h>m.floor+2.95,tag+' headroom')
        assert.ok(Math.min(Math.abs(q),Math.abs(q-m.gap))>2.3,tag+' track '+q)
      }
      const [u,v]=points.map(p=>p[0])
      if(a<-1&&z>-8)assert.ok(v<x-1||u>x+1,tag+' stairs '+a+' '+z)
    }
  }
})

test('ceilings leave a hole for every flight that goes on through the slab',()=>{
  // Beside both walls, where the flights of a side platform stand.
  const spans=[[-7.27,-5.41],[8.91,10.77]],well=[-10,-1]
  for(const {route,ids} of rows.filter(r=>r.ceiling&&r.ceiling!=='cavern')){
    const form=platformForm(route,ids[0]),sweeps=[]
    const b=new Proxy({kit:{has:()=>true},course:{line:{}},coord:()=>({}),sweep:(_k,a,z,points)=>sweeps.push({a,z,points})},{get:(t,k)=>t[k]??(()=>{})})
    formCeiling(b,form,{a:-60,z:60,f:1.13,y:6.05,d:0,wall:-7.6,farWall:11.1,gap:3.5,side:-1,single:false,ceiling:0xffffff,walls:[0xffffff,0xffffff],glow:1,
      aprons:[{left:-7.6,right:-1.6,fence:-1.6},{left:5.1,right:11.1,fence:5.1}],stairs:[-9.5,-6.34,1.64],openings:{well,spans}})
    const lid=sweeps.filter(s=>s.z-s.a>1&&s.points.every(p=>p[1]>3.8&&p[1]<6))
    assert.ok(lid.length>1,ids[0])
    for(const {a,z,points} of lid)for(const [lo,hi] of spans){
      const xs=points.map(p=>p[0])
      if(a<-9&&z>-9||a<-2&&z>-2)assert.ok(Math.max(...xs)<=lo+.01||Math.min(...xs)>=hi-.01,ids[0]+' '+lo)
    }
  }
})
