import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import rows from '../src/seoul/platform-form.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {formFloor,platformForm} from '../src/scene/stations/platform-form.ts'
import {gapAt} from '../src/scene/way.ts'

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
  for(const {route,ids,ceiling:kind} of rows)if(kind&&kind!=='core')for(const id of [ids[0],ids.at(-1)]){
    const line=id.startsWith('P')?route+'M':route
    for(const dir of [1,-1]){
      const {m,sweeps,lamps}=ceiling(line,id,dir),tag=[id,kind,dir].join(' ')
      const f=m.floor,low=sweeps.filter(s=>(s.key==='base'||s.key==='ceiling-panel'&&s.points[0][1]!==m.y+.043)&&Math.max(...s.points.map(p=>p[1]))<m.y+.15)
      assert.ok(low.length&&lamps.length,tag)
      // Where the wall itself bends, the panels start beside it, over no path.
      const {spring:bend,reach}=platformForm(line,id),back=m.side>0?NaN:m.wall
      for(const s of low)for(const [x,h] of s.points){
        assert.ok(h>f+(bend&&Math.min(Math.abs(x-back),Math.abs(m.gap-x-back))<reach?bend-.01:2.7),tag+' headroom '+(h-f))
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
  for(const {route,ids,pier,pierShape,skirt,outer,between} of rows)if(pier||skirt||outer||between)for(const id of ids)for(const dir of [1,-1]){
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
    let wall=0
    m.batch.sweep=(key,a,z,points)=>{
      if(between)for(const [x] of points)if(Math.abs(x-mid)<.2)assert.ok(half-Math.abs(x-mid)>1.74,id)
      if(pierShape!=='wall'||!points.every(q=>Math.abs(q[0]-mid)<.3))return
      wall++;for(const q of points)assert.ok(half-Math.abs(q[0]-mid)>1.66,id+' '+q[0])
    }
    m.platform()
    // A wall runs the whole hall in one piece; columns come one by one.
    if(pierShape==='wall')assert.ok(wall>10&&count===0,id+' '+wall)
    else assert.ok(count>(between?15:40),id+' '+count)
  }
})

test('a wall down the middle leaves both aisles and the stairs open',()=>{
  for(const {route,ids,core} of rows)if(core)for(const id of ids)for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code===id)
    const m=new Station(course,{material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{}),b=m.batch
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

test('Garak Market lays dark slabs under its columns, clear of the platform edge',()=>{
  const form=platformForm('K8','817'),seen=[]
  const b={sweep(){},box:(key,d,x,y,w,h,l)=>seen.push({key,d,x,w,l})}
  formFloor(b,form,-85,85,-7,-1.65,1.1,[.02,1.02],undefined,[-4,-1])
  assert.ok(seen.length>70)
  for(const p of seen){
    assert.equal(p.key,'granite')
    assert.ok(p.x+p.w/2<=-1.65-1.02+1e-6&&p.x-p.w/2>=-7+.02-1e-6)
    assert.ok(Math.abs(p.d)+p.l/2<85)
  }
})

test('the wall between two platforms leaves the passage at the doors and the stairs free',()=>{
  for(const {route,ids,divider} of rows)if(divider)for(const id of ids)for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code===id)
    const m=new Station(course,{has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
    for(const part of [m.batch,m.slideA,m.slideB,m.steps])part.add=()=>{}
    const skins=[]
    m.batch.sweep=(key,a,z,p)=>{if(key==='base'&&p.length>9)skins.push({a:a-st.d,z:z-st.d,p})}
    m.furniture()
    assert.ok(skins.length>20,id)
    for(const {a,z,p} of skins){
      assert.ok(z<-12.9||a>3,id+' stairs '+a)
      for(const [x,h] of p){
        const door=Math.min(Math.abs(x),Math.abs(x-m.gap))-m.edge
        assert.ok(door>(h>m.floor+2.6?1.6:2.4),id+' '+x+' '+h)
      }
    }
    // Both faces stand back to back around the middle of the platform.
    const foot=skins.map(s=>s.p[0][0])
    assert.ok(Math.min(...foot)<m.gap/2-1.2&&Math.max(...foot)>m.gap/2+1.2,id+' '+foot.slice(0,2))
  }
})

test('the wall of Songpa steps forward past the stairs, with its boards, seats and columns',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K8',dir===1?0:db.K8.stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code==='816')
    const m=new Station(course,{material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
    for(const part of [m.batch,m.slideA,m.slideB,m.steps])part.add=()=>{}
    const {jut:[from,depth],width}=platformForm('K8','816'),b=m.batch,near=-m.edge
    const walls=[],posts=[],steps=[]
    b.sweep=(key,a,z,p)=>{if(key==='wall-upright')walls.push({a:a-st.d,z:z-st.d,x:p[0][0]})}
    b.quad=(key,...p)=>steps.push([key,p])
    b.pole=(key,d,x)=>{if(key.startsWith('post'))posts.push({d:d-st.d,x})}
    m.platform();m.furniture()
    const at=(d,left)=>walls.filter(w=>w.a<=d&&w.z>=d&&w.x<gapAt(course,st.d)/2===left).map(w=>w.x)
    assert.deepEqual(at(0,true).map(x=>+(near-x).toFixed(3)),[width])
    assert.deepEqual(at(30,true).map(x=>+(near-x).toFixed(3)),[depth])
    assert.equal(at(-30,true)[0],at(0,true)[0])
    // The other platform is the same one seen from its far end.
    assert.equal(+(at(0,false)[0]-at(-30,false)[0]).toFixed(3),+(width-depth).toFixed(3))
    assert.ok(posts.length>6&&posts.every(p=>(p.x<gapAt(course,st.d)/2?p.d:-p.d)<from))
    assert.equal(steps.length,6)
  }
})

test('stairs of Lines 7 and 8 are open to the platform, with escalators at three stations',()=>{
  for(const [route,id] of [['K7','718'],['K7','757'],['K7','734'],['K7','752'],['K8','826']])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code===id)
    const m=new Station(course,{material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
    for(const part of [m.batch,m.slideA,m.slideB,m.steps])part.add=()=>{}
    const b=m.batch,boxes=[]
    b.box=(key,d,x,y,w,h,l)=>boxes.push({key,d,x,y,w,h,l})
    m.stairs(st.d-9.5,m.stairAxis)
    const f=m.floor,treads=boxes.filter(q=>q.key==='base'&&q.w>1.2),belt=boxes.filter(q=>q.key==='rubber'&&q.w===.94)
    // No side wall reaches down to the platform.
    assert.ok(boxes.filter(q=>q.key==='paint'&&q.l>5&&q.w===.1).every(q=>q.y-q.h/2>f+2.8),id)
    assert.equal(belt.length>0,platformForm(route,id).lift===true,id)
    const side=m.side>0?m.gap/2:m.wall,inner=Math.min(...treads.map(q=>q.x-q.w/2)),outer=Math.max(...[...treads,...belt].map(q=>q.x+q.w/2))
    if(m.side<0){
      assert.ok(Math.abs((belt.length?inner-1.3:inner)-side)<1e-6,id)
      // Queues and the row of columns keep their floor.
      assert.ok(outer<-m.edge-1.9,id)
    }else assert.ok(m.gap/2-(outer-m.gap/2)>m.edge+1.9,id)
    for(const q of belt)for(const t of treads)assert.ok(Math.abs(q.x-t.x)>(q.w+t.w)/2)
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

test('Sinjung-dong and Bucheon City Hall stand against a wall',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K7',dir===1?0:db.K7.stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks)
    const side=id=>course.stations.find(p=>p.stop.code===id).side
    assert.equal(side('754'),-1);assert.equal(side('755'),-1)
    assert.equal(side('752'),1)
  }
})

test('underground platforms of Line 2 sit under low ceilings that hold the columns',()=>{
  for(const [route,id] of [['K2','201'],['K2','216'],['K2','226'],['K2','234'],['K2','239'],['K2','242'],['K2S','211-4'],['K2D','234-3']])for(const dir of [1,-1]){
    const form=platformForm(route,id);assert.equal(form.ceiling,'flat',id);assert.equal(form.height,3.3)
    const {m,sweeps}=ceiling(route,id,dir)
    assert.ok(sweeps.some(s=>s.z-s.a>8&&s.points.length===2&&s.points.every(p=>Math.abs(p[1]-m.floor-3.3)<1e-9)),id)
  }
  // The wall of Nakseongdae turns into the ceiling in a short bend.
  const bend=platformForm('K2','227');assert.ok(bend.ceiling==='cove'&&bend.reach&&bend.spring)
  // Stations in the open keep their roofs.
  for(const id of ['209','210','211','212','213','214','215','231','232','233','237'])assert.equal(platformForm('K2',id)?.ceiling,undefined,id)
})

test('ceilings of the older stations curve down to the screen-door heads',()=>{
  for(const [route,id] of [['K7','745'],['K7','712'],['K8','819']])for(const dir of [1,-1]){
    const {m,sweeps}=ceiling(route,id,dir),top=platformForm(route,id).height
    const curves=sweeps.filter(p=>p.key==='base'&&p.points.length===6&&p.z-p.a>30)
    assert.ok(curves.length>=2,id)
    for(const {points} of curves){
      const h=points.map(p=>p[1]-m.floor)
      assert.ok(Math.abs(h[0]-top)<1e-9&&Math.abs(h[5]-2.94)<1e-9)
      assert.ok(h.every((v,i)=>!i||v<h[i-1]),'falls towards the doors')
    }
  }
})
