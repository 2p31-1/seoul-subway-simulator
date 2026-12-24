import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import rows from '../native/metal/src/port/data/platform-form.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {formCeiling,formFloor,platformForm} from '../src/scene/stations/platform-form.ts'
import {hallAt,hallOpening} from '../src/scene/stations/wide-hall.ts'
import {pitAt,transferOpening} from '../src/scene/stations/transfer-stairs.ts'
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

test('lamps along the wall stay in front of it where the platform narrows',()=>{
  const {m,sweeps}=ceiling('K7','748',1),lines=sweeps.filter(s=>s.key==='lamp')
  const covered=lines.filter(s=>s.points[0][0]<-m.edge-3).map(s=>[s.a,s.z,-m.edge-Math.max(...s.points.map(p=>p[0]))])
  assert.ok(covered.some(([a,z,x])=>z>60&&x<m.form.jut[1]),'narrow part')
  assert.ok(covered.some(([a,,x])=>a<-60&&x>m.form.jut[1]),'broad part')
})

test('the narrow part of a platform has its own rows of lamps',()=>{
  for(const [id,count] of [['740',1],['743',2]]){
    const {m,lamps}=ceiling('K7',id,1),{jut}=m.form,close=lamps.filter(l=>l.d>jut[0]+3&&l.d<jut[0]+15&&l.x<-m.edge-1.1)
    assert.equal(new Set(close.map(l=>l.x.toFixed(2))).size,count,id)
    assert.ok(close.every(l=>-m.edge-l.x<jut[1]-.5),id)
  }
})

test('a barrel vault covers only the narrow end of Gasan',()=>{
  const {m,sweeps}=ceiling('K7','746',1),h=m.floor+m.form.height,step=m.form.jut[0]
  const vaults=sweeps.filter(s=>s.key==='base'&&s.points.length===13&&s.z-s.a>10)
  assert.equal(vaults.length,2)
  for(const v of vaults){
    assert.ok(Math.abs(Math.min(Math.abs(v.a),Math.abs(v.z))-step)<.01)
    assert.ok(v.points.every(p=>p[1]>=h-.001&&p[1]<m.y+.2))
  }
  assert.ok(!sweeps.some(s=>s.points.every(p=>Math.abs(p[1]-h)<.001&&p[0]<-m.edge-1.5)&&s.z>step+1&&s.z-s.a>5))
})

test('the blades at Amsa History Park run across the platform and open over the stairs',()=>{
  const {m,sweeps,lamps}=ceiling('K8','809',1),h=m.floor+m.form.height
  const blades=sweeps.filter(s=>s.z-s.a<.1&&s.points.every(p=>Math.abs(p[1]-h)<.001))
  assert.ok(blades.length>600)
  const x=m.wall+1.26
  assert.ok(!blades.some(s=>s.a>-9&&s.z<-1&&s.points[0][0]<x-.2&&s.points[1][0]>x+.2))
  assert.ok(lamps.some(l=>l.x<m.wall+2.1&&l.x>m.wall+1.8))
})

test('cross beams hang over the walkway with a tube under each',()=>{
  for(const id of ['813','815','817'])for(const dir of [1,-1]){
    const {m,lamps}=ceiling('K8',id,dir),tag=id+' '+dir
    assert.ok(lamps.some(l=>l.y<m.floor+m.form.height-m.form.girderDrop),tag)
    for(const l of lamps)assert.ok(Math.min(Math.abs(l.x),Math.abs(l.x-m.gap))>1.9,tag+' '+l.x)
  }
})

test('lowered ceilings clear the door heads, leave the wire alone and open over the stairs',()=>{
  for(const {route,ids,ceiling:kind} of rows)if(kind&&kind!=='core')for(const id of [ids[0],ids.at(-1)]){
    const line=id.startsWith('P')?route+'M':route
    for(const dir of [1,-1]){
      const {m,sweeps,lamps}=ceiling(line,id,dir),tag=[id,kind,dir].join(' ')
      const f=m.floor,low=sweeps.filter(s=>(s.key==='base'||s.key==='ceiling-panel'&&s.points[0][1]!==m.y+.043)&&Math.max(...s.points.map(p=>p[1]))<m.y+.15)
      assert.ok(low.length&&lamps.length,tag)
      for(const s of low)for(const [x,h] of s.points){
        // A cove may leave the wall lower down, where nobody walks.
        const reach=Math.min(Math.abs(x-m.wall),Math.abs(x-m.farWall))
        assert.ok(h>f+(kind==='cove'&&reach<.4?2.2:2.7),tag+' headroom '+(h-f))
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
    const m=new Station(course,{has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{}),b=m.batch
    assert.ok(m.side>0,id)
    m.platform()
    const walls=[],posts=[]
    b.pole=(key,d,x,y,r)=>r>.3&&posts.push(x);b.place=(shape,key,d,x)=>key.startsWith('post')&&posts.push(x);b.box=b.face=b.wrap=b.rod=()=>{}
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
    const m=new Station(course,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{})
    for(const part of [m.batch,m.slideA,m.slideB,m.steps])part.add=()=>{}
    const {jut:[from,depth],width}=platformForm('K8','816'),b=m.batch,near=-m.edge
    const walls=[],posts=[],steps=[]
    b.sweep=(key,a,z,p)=>{if(key==='wall-upright'&&z-a>10)walls.push({a:a-st.d,z:z-st.d,x:p[0][0]})}
    b.quad=(key,...p)=>steps.push([key,p])
    b.pole=(key,d,x)=>{if(key.startsWith('post'))posts.push({d:d-st.d,x})}
    b.place=(shape,key,d,x)=>b.pole(key,d,x)
    m.platform()
    assert.equal(steps.length,6)
    m.furniture()
    const at=(d,left)=>walls.filter(w=>w.a<=d&&w.z>=d&&w.x<gapAt(course,st.d)/2===left).map(w=>w.x)
    assert.deepEqual(at(0,true).map(x=>+(near-x).toFixed(3)),[width])
    assert.deepEqual(at(30,true).map(x=>+(near-x).toFixed(3)),[depth])
    assert.equal(at(-30,true)[0],at(0,true)[0])
    // The other platform is the same one seen from its far end.
    assert.equal(+(at(0,false)[0]-at(-30,false)[0]).toFixed(3),+(width-depth).toFixed(3))
    assert.ok(posts.length>6&&posts.every(p=>(p.x<gapAt(course,st.d)/2?p.d:-p.d)<from))
  }
})

test('stairs of Lines 7 and 8 are open to the platform, with escalators at three stations',()=>{
  for(const [route,id] of [['K7','718'],['K7','757'],['K7','734'],['K7','752'],['K8','826']])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code===id)
    const m=new Station(course,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{})
    for(const part of [m.batch,m.slideA,m.slideB,m.steps])part.add=()=>{}
    const b=m.batch,boxes=[],cheeks=[],back=[]
    b.box=(key,d,x,y,w,h,l)=>boxes.push({key,d,x,y,w,h,l})
    b.sweep=(key,a,z,points)=>{if(key.startsWith('wall'))cheeks.push({a:a-st.d,z:z-st.d,x:points[0][0],top:points.at(-1)[1]})}
    b.quad=key=>back.push(key)
    m.stairs(st.d-9.5,m.stairAxis)
    const f=m.floor,treads=boxes.filter(q=>q.key==='base'&&q.w>1.2&&q.l>.2),belt=boxes.filter(q=>q.key==='rubber'&&q.w===.94)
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
    // The wall finish closes the room below, up to the treads and no higher.
    assert.equal(new Set(cheeks.map(c=>c.x)).size,m.side>0?2:1,id)
    const nosing=d=>Math.max(...treads.filter(t=>Math.abs(t.d-st.d-d)<=t.l/2).map(t=>t.y+t.h/2))
    for(const c of cheeks)if(c.z<-1.95)assert.ok(Math.abs(c.top-nosing((c.a+c.z)/2))<1e-6,id)
    assert.ok(cheeks.some(c=>c.z>-.2&&Math.abs(c.top-m.y)<1e-6)&&back.length>0,id)
    assert.ok(boxes.some(q=>q.key==='paint'&&q.h===2.04&&Math.abs(q.d-st.d+.106)<.01),id+' door')
    // Three more treads lead through the slab into the hall.
    assert.equal(treads.length,Math.ceil((m.y-f)/.157)+3,id)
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
  const bend=platformForm('K2','227');assert.ok(bend.ceiling==='cove'&&bend.reach&&bend.coveFrom<2.75)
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

test('the yellow path runs between doors and columns, only where the platform is wide',()=>{
  for(const id of ['754','755'])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K7',dir===1?0:db.K7.stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code===id)
    const m=new Station(course,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{}),b=m.batch,tag=id+' '+dir
    for(const part of [b,m.slideA,m.slideB,m.steps])part.add=()=>{}
    const lanes=[],posts=[]
    b.sweep=(key,a,z,points,color)=>{if(color===0xd9a24a)lanes.push({a:a-st.d,z:z-st.d,x:(points[0][0]+points[1][0])/2})}
    b.pole=(key,d,x,y,r,h)=>{if(h>2.5&&r>.5)posts.push({d:d-st.d,x,r})}
    b.place=(shape,key,d,x,y,w,h)=>{if(key.startsWith('post'))b.pole(key,d,x,y,w/2,h)}
    m.platform();m.furniture()
    assert.ok(lanes.length>=8&&posts.length>4,tag)
    for(const s of [-1,1]){
      // Near side towards the wall behind the passenger, far side opposite.
      const mine=lanes.filter(l=>Math.sign(l.x-m.platformAxis)===s),row=posts.filter(p=>Math.sign(p.x-m.platformAxis)===s)
      assert.ok(mine.length&&row.length,tag)
      for(const l of mine)for(const p of row)assert.ok(s*(p.x-l.x)>p.r+.4,tag)
      const from=Math.min(...mine.map(l=>l.a)),to=Math.max(...mine.map(l=>l.z))
      assert.ok(Math.min(-from,to)<16.6&&Math.max(-from,to)>40,tag+' '+from+' '+to)
      for(const l of mine)assert.ok(s*(l.x-m.platformAxis)>m.gap/2-m.platformAxis+m.edge,tag)
    }
  }
})

test('guiding paths stay clear of the columns and off the platform edge',()=>{
  const ids=rows.filter(r=>r.lane).flatMap(r=>r.ids.map(id=>[r.route,id,parseInt(r.lane.slice(1),16)]))
  for(const [route,id,color] of ids)for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code===id)
    const m=new Station(course,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{}),b=m.batch,tag=route+'/'+id+' '+dir
    for(const part of [b,m.slideA,m.slideB,m.steps])part.add=()=>{}
    const lanes=[],posts=[],post=(d,x,r)=>posts.push({d:d-st.d,x,r})
    b.sweep=(key,a,z,points,c)=>{if(key==='base'&&c===color&&points[0][1]<m.floor+.03)lanes.push({a:a-st.d,z:z-st.d,x:(points[0][0]+points[1][0])/2})}
    b.pole=b.octagon=(key,d,x,y,r,h)=>{if(h>2.5&&r>.3)post(d,x,r)}
    b.place=(shape,key,d,x,y,w,h)=>{if(key.startsWith('post'))b.pole(key,d,x,y,w/2,h)}
    b.box=(key,d,x,y,w,h)=>{if(h>2.5&&w>.5&&w<1.2)post(d,x,w/2)}
    m.platform();m.furniture()
    assert.ok(lanes.length,tag)
    for(const l of lanes)for(const p of posts)if(p.d>l.a&&p.d<l.z)assert.ok(Math.abs(p.x-l.x)>p.r+.15,tag+' '+[l.x,p.x,p.r].map(v=>v.toFixed(2)))
  }
})

test('nothing covers the stairs down to another line, and no column blocks them',()=>{
  const ids=rows.filter(r=>r.down!==undefined||r.pit).flatMap(r=>r.ids.map(id=>[r.route,id]))
  assert.equal(ids.length,2)
  for(const [route,id] of ids)for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code===id)
    const m=new Station(course,{has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{}),b=m.batch,tag=id+' '+dir
    for(const part of [b,m.slideA,m.slideB,m.steps])part.add=()=>{}
    const form=platformForm(route,id),f=m.floor
    const o=transferOpening(form,st.d,dir,m.gap/2)??pitAt(form,st.d,m.wall,1,dir)??pitAt(form,st.d,m.farWall,-1,dir),mid=o.x
    assert.ok(o.from>st.d-st.half+8&&o.to<st.d+st.half-8,tag)
    const flat=[],posts=[]
    b.sweep=(key,a,z,points)=>{if(z>o.from+.05&&a<o.to-.05)flat.push({key,points})}
    b.pole=(key,d,x,y,r,h)=>{if(h>2.5)posts.push({d,x,r})}
    b.place=(shape,key,d,x,y,w,h)=>b.pole(key,d,x,y,w/2,h)
    b.box=(key,d,x,y,w,h,l)=>{
      // The wall at the far end is as wide as the opening and reaches the ceiling.
      if(h>2.5){if(w<1.2)posts.push({d,x,r:w/2});else assert.ok(d+l/2<o.from||d-l/2>o.to||Math.abs(d-o.end)<.2||Math.abs(x-mid)>w/2+1,tag+' '+key+' '+(d-st.d).toFixed(1))}
      else if(y>f+.1&&y<f+2&&w>.2)assert.ok(d+l/2<o.from+.1||d-l/2>o.to-.1||Math.abs(x-mid)>w/2+o.half-.12||Math.abs(d-o.end)<.1,tag+' '+key+' '+(d-st.d).toFixed(1))
    }
    m.platform();m.furniture()
    // Track bed, slab and paving all stop at the edges of the opening.
    for(const {key,points} of flat)for(let i=1;i<points.length;i++){
      const [p,q]=[points[i-1],points[i]]
      if(p[1]>f+.05||Math.abs(p[1]-q[1])>.3)continue
      assert.ok(Math.max(p[0],q[0])<=mid-o.half+.01||Math.min(p[0],q[0])>=mid+o.half-.01,tag+' '+key+' '+[p,q])
    }
    for(const p of posts)if(p.d>o.from-1.5&&p.d<o.to)assert.ok(Math.abs(p.x-mid)>o.half+p.r,tag+' '+(p.d-st.d).toFixed(1))
  }
})

test('the platform of Cheonho towards Amsa opens into a hall with square posts and stairs to Line 5',()=>{
  const form=platformForm('K8','811')
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K8',dir===1?0:db.K8.stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code==='811')
    const m=new Station(course,{has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{}),b=m.batch,tag='811 '+dir
    for(const part of [b,m.slideA,m.slideB,m.steps])part.add=()=>{}
    // Trains keep to the right, so the platform is beside the near track
    // for a train to Amsa and across the tracks for one to Moran.
    const h=dir===-1?hallAt(form,st.d,m.wall,1,dir):hallAt(form,st.d,m.farWall,-1,dir)
    assert.ok(h,tag);assert.equal(hallAt(form,st.d,dir===-1?m.farWall:m.wall,dir===-1?-1:1,dir),undefined)
    assert.ok(Math.abs(Math.abs(h.rear-h.edge)-15)<.01,tag)
    // It lies at the end towards Amsa, ahead of a train that goes there.
    assert.ok(dir===-1?h.from>st.d+25:h.to<st.d-25,tag)
    assert.ok(h.from>st.d-st.half&&h.to<st.d+st.half,tag)
    const inside=(d,x)=>d>h.from+.05&&d<h.to-.05&&(x-h.edge)*(h.rear-h.edge)>0&&Math.abs(x-h.rear)>1
    const posts=[],floor=[],walls=[]
    b.pole=(key,d,x,y,r,t)=>{if(t>2.5&&inside(d,x))posts.push({d,x,r,round:true})}
    b.place=(shape,key,d,x,y,w,t)=>b.pole(key,d,x,y,w/2,t)
    b.box=(key,d,x,y,w,t,l)=>{if(t>2.5&&w<2.5&&l>.5&&inside(d,x))posts.push({d,x,r:w/2})}
    b.sweep=(key,u,v,points)=>{
      if(v<h.from+.1||u>h.to-.1)return
      if(key==='paving'&&points.length>5)floor.push({u,v,lo:Math.min(...points.map(p=>p[0])),hi:Math.max(...points.map(p=>p[0]))})
      if(points.length===5&&points.every(p=>p[0]===points[0][0]))walls.push(points[0][0])
    }
    m.platform();m.furniture()
    assert.equal(posts.length,6,tag);assert.ok(posts.every(p=>!p.round&&p.r===.95),tag)
    const own=walls.filter(x=>Math.sign(x-m.platformAxis)===Math.sign(h.rear-m.platformAxis))
    assert.deepEqual(own,[h.rear],tag)
    const o=hallOpening(h),covers=(d,x)=>floor.some(p=>d>=p.u&&d<=p.v&&x>=p.lo&&x<=p.hi)
    for(let d=h.from+.3;d<h.to;d+=.7)for(let t=.3;t<14.9;t+=.6){
      const x=h.edge+Math.sign(h.rear-h.edge)*t
      if(Math.abs(d-o.from)<.05||Math.abs(d-o.to)<.05||Math.abs(Math.abs(x-o.x)-o.half)<.05)continue
      const open=d>o.from&&d<o.to&&Math.abs(x-o.x)<o.half
      assert.equal(covers(d,x),!open,tag+' '+(d-st.d).toFixed(1)+' '+t.toFixed(1))
    }
    for(const p of posts)assert.ok(p.d<o.from-p.r||p.d>o.to+p.r||Math.abs(p.x-o.x)>o.half+p.r,tag)
  }
})

test('Seongnam has leaning walls and a pair of escalators between the stairs and the doors',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K7',dir===1?0:db.K7.stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code==='761')
    const m=new Station(course,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{}),b=m.batch,f=m.floor
    for(const part of [b,m.slideA,m.slideB,m.steps])part.add=()=>{}
    const belts=new Set(),treads=[],walls=[],lanes=[]
    b.box=(key,d,x,y,w,h,l)=>{
      if(key==='rubber'&&w===.94)belts.add(+x.toFixed(3))
      if(key==='base'&&w>1.2&&l>.2&&l<.4)treads.push({x,w})
    }
    b.sweep=(key,a,z,points,color)=>{
      if(key.startsWith('wall')&&points.length>4)walls.push({a:a-st.d,z:z-st.d,points})
      if(color===0xdba44a)lanes.push({a:a-st.d,z:z-st.d,x:(points[0][0]+points[1][0])/2})
    }
    m.platform();m.furniture()
    // The platform across the tracks is a mirror image.
    const [near,far,...over]=[...belts].sort((p,q)=>p-q)
    assert.equal(belts.size,4);assert.ok(Math.abs(far-near-1.3)<.01)
    for(const [i,x] of over.entries())assert.ok(Math.abs(x+[far,near][i]-2*m.platformAxis)<.01)
    assert.ok(treads.filter(t=>t.x<m.platformAxis).every(t=>t.x+t.w/2<near-.5&&t.w>1.6))
    // Two people can still pass between the doors and the escalators.
    assert.ok(-m.edge-(far+.65)>2.4)
    const long=walls.filter(w=>w.z-w.a>30)
    assert.ok(long.length>=3)
    for(const {points} of long){
      const s=points[0][0]<m.platformAxis?1:-1,q=points.map(([x])=>x*s),deep=Math.min(...q)
      assert.ok(q[0]-deep>.6&&q.at(-1)-deep>.6)
      assert.ok(points.at(-1)[1]>f+3.2&&points.at(-1)[1]<f+3.4)
    }
    const [axis,span]=m.stairWell
    for(const l of lanes)if(l.x<m.platformAxis&&l.a<-.2&&l.z>-9.5)assert.ok(Math.abs(l.x-axis)>span/2+.15,l.a+' '+l.z)
  }
})

test('ceilings leave a hole for every flight that goes on through the slab',()=>{
  // Beside both walls, where the flights of a side platform stand.
  const spans=[[-7.27,-5.41],[8.91,10.77]],well=[-10,-1]
  for(const {route,ids} of rows.filter(r=>r.ceiling&&!['cavern','core'].includes(r.ceiling))){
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

test('Jangji has a barrel over the bay before the stairs and round columns behind them',()=>{
  const form=platformForm('K8','819'),sweeps=[],lamps=[]
  const b=new Proxy({kit:{has:()=>true},course:{line:{}},coord:()=>({}),sweep:(_k,a,z,points)=>sweeps.push({a,z,points}),pole:(k,d,x,y)=>{if(k==='lamp')lamps.push([d,x,y])}},{get:(t,k)=>t[k]??(()=>{})})
  formCeiling(b,form,{a:-60,z:60,f:1.13,y:6.05,d:0,wall:-7.45,farWall:11.3,gap:3.86,side:-1,single:false,ceiling:0xffffff,walls:[0xffffff,0xffffff],glow:1,
    aprons:[{left:-7.45,right:-1.65,fence:-1.65},{left:5.5,right:11.3,fence:5.5}],stairs:[-9.5,-6.16,2.58]})
  const flat=1.13+form.height,high=sweeps.filter(s=>Math.max(...s.points.map(p=>p[1]))>flat+.5&&s.points.length>8)
  assert.equal(high.length,1)
  assert.ok(Math.abs(high[0].z+9.8)<.01&&high[0].z-high[0].a===form.barrel)
  assert.ok(lamps.length>=10&&lamps.every(([d,x,y])=>d<-9.8&&x<-4.8&&y>flat))
  // The flat panels leave the bay open.
  for(const {a,z,points} of sweeps)if(a<-12&&z>-12&&z-a>1&&points.every(p=>Math.abs(p[1]-flat)<.01))
    assert.ok(Math.max(...points.map(p=>p[0]))<=-7.3||Math.min(...points.map(p=>p[0]))>=-4.88)
})

// Tiled columns and the slabs of the stairs, measured from the station centre.
function columns(route,id){
  const {m}=ceiling(route,id,1),posts=[],treads=[],b=m.batch,mid=m.gap/2
  b.place=(_g,key,d,x)=>{if(/^post-tile/.test(key))posts.push({flat:key.endsWith('flat'),d:d-m.st.d,x})}
  b.octagon=(_k,d,x,h,r,thick)=>{if(thick>2)posts.push({flat:false,d:d-m.st.d,x})}
  b.box=(_k,d,x,_h,w,thick,l)=>{if(Math.abs(l-.294)<.001)treads.push({d:d-m.st.d,x,w})}
  m.furniture()
  return {m,mid,posts,treads}
}

test('Madeul, Nowon and Boramae keep one row of columns in line with the island stairs',()=>{
  for(const [id,gate,lifts] of [['712',2,0],['713',0,0],['742',2,1]]){
    const {m,mid,posts,treads}=columns('K7',id),flight=platformForm('K7',id).flight
    const middle=posts.filter(p=>Math.abs(p.x-mid)<.01),square=posts.filter(p=>p.flat)
    assert.ok(middle.length>10,id);assert.equal(square.length,gate,id);assert.equal(middle.length+gate,posts.length,id)
    // Nothing stands in the way between the stairs and the first column.
    assert.ok(middle.every(p=>p.d<-14.5||p.d>0),id)
    const steps=treads.filter(t=>t.w===flight[0])
    assert.ok(steps.length>20&&steps.every(t=>Math.abs(t.x-mid)<=lifts*.65+.01),id)
    const [axis,span]=m.stairWell
    assert.ok(Math.abs(axis-mid)<.01,id)
    for(const p of square)assert.ok(Math.abs(p.x-axis)>span/2+.2&&Math.abs(p.x-mid)<mid-m.edge-1.2,id)
  }
})

test('square tiled piers line the stairs of three stations on Line 8 and round columns the rest',()=>{
  for(const id of ['818','823','826']){
    const {posts}=columns('K8',id),square=posts.filter(p=>p.flat)
    assert.ok(square.length>=2,id)
    for(const p of posts.filter(p=>p.x<0))assert.equal(p.flat,p.d>-10.5&&p.d<.5,id+' '+p.d)
  }
})

test('the platforms of five older Line 7 stations narrow past the stairs',()=>{
  for(const id of ['718','719','723','726','733']){
    const {width,jut:[from,depth]}=platformForm('K7',id)
    assert.ok(from>10&&depth>=4&&width-depth>=1.4,id)
  }
})

test('the guide path from the stairs stays on its own platform on both sides of the tracks',()=>{
  for(const code of ['718','719','726','743','749','760'])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K7',dir>0?0:db.K7.stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    const m=new Station(c,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},c.stations.find(s=>s.stop.code===code),{},null,{}),b=m.batch,paths=[]
    b.add=b.quad=()=>{}
    b.sweep=(k,a,z,points,color)=>{if(color===m.form.lane)paths.push(points.map(p=>p[0]))}
    m.platform()
    const near=paths.filter(p=>p[0]<m.gap/2),far=paths.filter(p=>p[0]>=m.gap/2)
    assert.ok(near.length&&far.length,code)
    for(const x of near.flat())assert.ok(x>m.wall&&x< -m.edge,code+' '+x)
    for(const x of far.flat())assert.ok(x>m.gap+m.edge&&x<m.farWall,code+' '+x)
  }
})

test('islands with one row of columns keep them on the centre line',()=>{
  const shafts=(route,id)=>{
    const {plan,tracks}=departure(db,route,0,1),course=new Course(plan.line,1,tracks),st=course.stations.find(p=>p.stop.code===id)
    const m=new Station(course,{has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{}),tall=[]
    for(const part of [m.batch,m.slideA,m.slideB,m.steps])part.add=()=>{}
    const b=m.batch,note=kind=>(key,d,x,y,w,h)=>{const [r,t]=kind==='pole'?[w,h]:[w/2,h];if(t>2.5&&y>m.floor)tall.push({kind,d:d-st.d,x,r})}
    b.pole=note('pole');b.place=(shape,key,d,x,y,w,h)=>{if(h>2.5&&key!=='shadow')tall.push({kind:'pole',d:d-st.d,x,r:w/2})}
    b.box=(key,d,x,y,w,h)=>{if(h>2.5&&w>.6&&w<.8)tall.push({kind:'pier',d:d-st.d,x,r:w/2})}
    m.furniture()
    return {m,tall}
  }
  for(const [route,id,islands] of [['K7','711',2],['K7','729',2],['K7','750',2],['K7','751',1],['K7','752',1],['K7','753',1],['K8','820',1]]){
    const {m,tall}=shafts(route,id),far=tall.filter(p=>p.kind==='pole'&&p.r>.5&&p.r<.8&&(p.d<-20||p.d>10))
    assert.ok(far.length>8,id)
    assert.equal(new Set(far.map(p=>p.x.toFixed(1))).size,islands,id)
    assert.ok(far.some(p=>Math.abs(p.x-m.gap/2)<.01),id)
  }
  for(const id of ['752','753']){
    const {m,tall}=shafts('K7',id),[,ahead]=m.form.mouth,piers=tall.filter(p=>p.kind==='pier'&&Math.abs(p.d+9.5+ahead)<.01)
    assert.equal(new Set(piers.map(p=>Math.sign(p.x-m.gap/2))).size,2,id)
    // They leave the stairs and the escalators clear.
    assert.ok(piers.every(p=>Math.abs(p.x-m.gap/2)-p.r>=m.stairWell[1]/2),id)
  }
})

test('one separate lamp hangs over every door at Sangok and Seongnam',()=>{
  for(const id of ['760','761']){
    const {m,lamps}=ceiling('K7',id,1),near=lamps.filter(l=>Math.abs(l.x+m.edge+.95)<.01)
    assert.equal(new Set(near.map(l=>l.d.toFixed(2))).size,m.t.count*m.t.doors.length,id)
  }
})

test('Nonhyeon carries three rows of lamps on either side of the step',()=>{
  const {m,lamps}=ceiling('K7','732',1),{jut,broadAt,narrowAt}=m.form
  const rows=(from,to)=>new Set(lamps.filter(l=>l.d>from&&l.d<to&&l.x<-m.edge-.9).map(l=>(-m.edge-l.x).toFixed(2)).filter(x=>x!=='1.10'))
  assert.deepEqual([...rows(jut[0]+3,jut[0]+20)].map(Number).sort(),narrowAt.map(q=>+(jut[1]-q).toFixed(2)).sort())
  for(const q of broadAt)assert.ok(rows(-40,-15).has(q.toFixed(2)),String(q))
})

test('the sunken bay at Samsan and Gulpocheon stays off the stairs and the narrow part',()=>{
  for(const id of ['757','758'])for(const dir of [1,-1]){
    const {m,sweeps,lamps}=ceiling('K7',id,dir),{well:[near,far],jut,height}=m.form,tag=id+' '+dir
    const deep=sweeps.filter(s=>s.points.every(p=>Math.abs(p[1]-m.floor-height-.42)<.001)&&s.z-s.a>2)
    const mid=m.gap/2,sides=[deep.filter(s=>s.points[0][0]<mid),deep.filter(s=>s.points[0][0]>mid)]
    for(const [i,side] of sides.entries()){
      assert.equal(side.length,2,tag)
      const edge=i?m.gap+m.edge:-m.edge,out=i?1:-1
      for(const {a,z,points} of side){
        assert.ok(z<-9.5||a>-.5,tag)
        assert.ok(i?a>-jut[0]:z<jut[0],tag)
        for(const [x] of points)assert.ok((x-edge)*out>near&&(x-edge)*out<far,tag)
      }
    }
    // No lamp hangs in the way of the leaning sides.
    assert.ok(lamps.every(l=>{const t=Math.max(-m.edge-l.x,l.x-m.gap-m.edge);return t<near-.6||t>far+.6||Math.abs(l.d)>jut[0]-2}),tag)
  }
})

test('the Guri stations light the screens with one row of downlights instead of tubes',()=>{
  for(const id of ['805','806','807']){
    const {m,sweeps,lamps}=ceiling('K8',id,1),near=x=>x<-m.edge&&x>-m.edge-.9
    const spots=[...new Set(lamps.filter(l=>near(l.x)).map(l=>+l.d.toFixed(2)))].sort((p,q)=>p-q)
    assert.ok(spots.length>50&&spots.slice(1).every((d,i)=>d-spots[i]<1.5),id)
    assert.ok(!sweeps.some(s=>s.key==='lamp'&&s.points.every(p=>near(p[0]))),id)
  }
  assert.equal(platformForm('K8','808').tube,false)
})

test('the luminous channel at Dasan runs inside the raised middle of the ceiling',()=>{
  for(const dir of [1,-1]){
    const {m,sweeps}=ceiling('K8','805',dir),{well:[near,far],height}=m.form,top=m.floor+height+.42
    const strips=sweeps.filter(s=>s.points.length===2&&s.points.every(p=>Math.abs(p[1]-top+.034)<.001))
    assert.ok(strips.length>=2,String(dir))
    for(const {points} of strips)for(const [x] of points){const t=Math.max(-m.edge-x,x-m.gap-m.edge);assert.ok(t>near+.35&&t<far-.35)}
  }
})

test('the narrow part of four Line 8 platforms has its lamps next to the wall',()=>{
  for(const [id,off] of [['810',.9],['816',.9],['824',.32],['825',.32]]){
    const {m,lamps}=ceiling('K8',id,1),{jut}=m.form
    const row=lamps.filter(l=>l.x<-m.edge&&l.d>jut[0]+3&&l.d<jut[0]+30).map(l=>-m.edge-l.x).filter(t=>t>1.3)
    assert.ok(row.length>4,id)
    assert.ok(row.every(t=>Math.abs(jut[1]-off-t)<.01),id)
  }
})

test('two escalators without steps climb from the platforms at Sindaebangsamgeori',()=>{
  const {m,treads}=columns('K7','741'),steps=[],b=m.batch
  assert.equal(treads.filter(t=>t.w>1.2).length,0)
  b.box=(key,d,x,y,w)=>{if(key==='rubber'&&Math.abs(w-.94)<.001)steps.push(x)}
  m.furniture()
  assert.equal(new Set(steps.map(x=>x.toFixed(2))).size,4)
  const [axis,span]=m.stairWell
  for(const x of steps.filter(x=>x<0))assert.ok(Math.abs(x-axis)<span/2-.4)
})

test('square piers line the edge of the stairs at Cheonwang',()=>{
  const {m,posts}=columns('K7','749'),near=posts.filter(p=>p.x<0)
  assert.ok(near.length>=3&&near.every(p=>p.flat))
  const [axis,span]=m.stairWell
  for(const p of near)assert.ok(p.d>-9.6&&p.x-.42>axis+span/2-.01,String(p.d))
})

test('lamps at Yongmasan turn along the platform where it narrows',()=>{
  const {plan,tracks}=departure(db,'K7',0,1),course=new Course(plan.line,1,tracks),st=course.stations.find(p=>p.stop.code==='723')
  const m=new Station(course,{has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{}),lamps=[],b=m.batch
  for(const part of [b,m.slideA,m.slideB,m.steps])part.add=()=>{}
  b.sweep=()=>{};m.platform()
  b.box=(key,d,x,y,w,h,l)=>{if(key==='lamp'&&h===.03&&x<-m.edge)lamps.push({d:d-st.d,w,l})}
  m.canopy()
  const step=m.form.jut[0],broad=lamps.filter(p=>p.d<step-3),narrow=lamps.filter(p=>p.d>step+3)
  assert.ok(broad.length>10&&narrow.length>10)
  assert.ok(broad.every(p=>p.w===m.form.lampSpan&&p.l<.3));assert.ok(narrow.every(p=>p.w<.3&&p.l>1))
})

test('the column at the step of the wall is square at Soongsil University',()=>{
  const {m,posts}=columns('K7','738')
  for(const s of [1,-1]){
    const row=posts.filter(p=>(p.x<m.gap/2)===(s>0)).sort((p,q)=>(q.d-p.d)*s),step=m.form.jut[0]
    assert.ok(row.length>3&&row[0].flat&&row[0].d*s<step&&row[0].d*s>step-6.7,String(s))
    assert.ok(row.slice(1).every(p=>!p.flat),String(s))
  }
})

test('air outlets hang in the flat ceilings of the stations photographed with them',()=>{
  for(const [route,id] of [['K2','203'],['K5','521'],['K5','554']]){
    const {plan,tracks}=departure(db,route,0,1)
    const course=new Course(plan.line,1,tracks),st=course.stations.find(p=>p.stop.code===id)
    const m=new Station(course,{has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
    for(const part of [m.batch,m.slideA,m.slideB,m.steps])part.add=()=>{}
    m.platform()
    const round=platformForm(route,id).vents==='round',found=[]
    m.batch.box=(key,d,x,y,w,h,l)=>!round&&key==='base'&&w===.62&&l===.62&&found.push([d,x])
    m.batch.place=(shape,key,d,x,y,w)=>round&&key==='base'&&w===.62&&found.push([d,x])
    m.canopy()
    assert.ok(found.length>10,id+' '+found.length)
    for(const [,x] of found)assert.ok(m.aprons.some(a=>x>a.left+.3&&x<a.right-.3),id+' '+x)
  }
})
