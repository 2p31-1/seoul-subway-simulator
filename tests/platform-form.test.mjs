import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import rows from '../src/seoul/platform-form.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {formFloor,platformForm} from '../src/scene/stations/platform-form.ts'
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
  const m=new Station(course,{material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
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
      const f=m.floor,low=sweeps.filter(s=>s.key==='base'&&Math.max(...s.points.map(p=>p[1]))<m.y+.15)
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
  for(const {route,ids,pier,skirt,outer,between} of rows)if(pier||skirt||outer||between)for(const id of ids)for(const dir of [1,-1]){
    const line=id.startsWith('P')?route+'M':route
    const {plan,tracks}=departure(db,line,dir===1?0:db[line].stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code===id)
    const m=new Station(course,{material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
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
    const m=new Station(course,{material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{}),b=m.batch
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

test('the wall of Songpa steps forward past the stairs, with its boards, seats and columns',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K8',dir===1?0:db.K8.stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code==='816')
    const m=new Station(course,{material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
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
    const m=new Station(course,{material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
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
    const m=new Station(course,{material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{}),b=m.batch,tag=id+' '+dir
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
    const m=new Station(course,{material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{}),b=m.batch,tag=route+'/'+id+' '+dir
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
    const m=new Station(course,{material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{}),b=m.batch,f=m.floor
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
    const [near,far]=[...belts].sort((p,q)=>p-q)
    assert.equal(belts.size,2);assert.ok(Math.abs(far-near-1.3)<.01)
    assert.ok(treads.every(t=>t.x+t.w/2<near-.5&&t.w>1.6))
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
