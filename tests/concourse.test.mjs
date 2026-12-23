import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import rows from '../src/seoul/concourse.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {Passages} from '../src/scene/passages.ts'
import {Batch} from '../src/scene/geometry.ts'
import * as T from 'three'
import {hallGarden} from '../src/scene/stations/hall-garden.ts'
import {buildHall,buried,exitNumbers,mouthRun,mouthWidth,stationHall} from '../src/scene/concourse.ts'
import {platformExits} from '../src/scene/platform-access.ts'

const net=seoulNetwork(db)
function visit(route,name,dir,cover=20){
  const {plan,tracks}=departure(db,route,dir===1?0:net[route].stops.length-1,dir)
  const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.name===name)
  const kit={material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}}
  const m=new Station(course,kit,st,{},null,{}),hall=stationHall(st)
  const ground=()=>course.frame(st.d).y+(hall?.y??0)+cover
  return {m,course,st,hall,ground}
}

test('side platforms get two flights into the hall and islands one, both ways',()=>{
  for(const dir of [1,-1])for(const [route,name,flights] of [['K5','송정',2],['K3','일원',2],['K5','청구',1],['K4','수유',2]]){
    const {hall,m,st}=visit(route,name,dir)
    assert.ok(hall,name);assert.equal(hall.flights.length,flights,name)
    const {flights:[f],well:[from,to]}=hall
    assert.ok(Math.abs(hall.y-m.floor-f.count*.157)<1e-9)
    assert.ok(hall.y>m.y+.3,'over the slab')
    // Two metres above each tread that is still under the ceiling.
    const covered=Math.max(0,Math.ceil((from-f.d)/.292))
    assert.ok(m.y-m.floor-covered*.157>2.1,name)
    assert.ok(to>from&&to<hall.gate-5&&hall.gate<hall.z-10&&hall.a<from)
    for(const x of hall.mouths)assert.ok(x-mouthWidth/2>hall.left+.3&&x+mouthWidth/2<hall.right-.3)
    assert.ok(hall.mouths[1]-hall.mouths[0]>mouthWidth+.3)
    assert.ok(Math.abs(hall.z-st.d)<st.half+30)
  }
})
test('the open stairs of lines 7 and 8 lead into the hall beside their escalators',()=>{
  for(const [route,name] of [['K7','사가정'],['K7','고속터미널'],['K8','암사'],['K7','부천종합운동장']])for(const dir of [1,-1]){
    const {hall,st,m,course}=visit(route,name,dir),{batch:b}=m
    b.add=b.quad=()=>{}
    m.platform();m.furniture();b.registerExits(st,m.gap,m.aprons)
    const [way,...more]=platformExits(course,st),[f,g]=hall.flights
    assert.equal(more.length,0,name);assert.ok(Math.abs(way.endY-hall.y)<.01)
    assert.ok(Math.abs(Math.abs(way.x)-Math.abs(f.x))+way.width/2<=f.width/2+.01)
    if(g)assert.ok(Math.abs(f.x+g.x-m.wall-m.farWall)<1e-6&&g.width===f.width)
  }
})
test('the bank of stairs ahead of the middle leads into a hall on the Suin-Bundang Line',()=>{
  for(const name of ['한티','도곡','모란','수원시청'])for(const dir of [1,-1]){
    const {m,st,course}=visit('Kd',name,dir),{batch:b}=m,flat=[]
    b.add=b.quad=()=>{}
    b.sweep=(key,a,z,p)=>{if(p.length===2&&Math.abs(p[0][1]-p[1][1])<1e-6&&p[0][1]>m.y-.2)flat.push({a,z,l:Math.min(p[0][0],p[1][0]),r:Math.max(p[0][0],p[1][0])})}
    m.platform();m.furniture();b.registerExits(st,m.gap,m.aprons)
    const hall=stationHall(st),ways=platformExits(course,st),up=ways.find(e=>Math.abs(e.endY-hall.y)<.01)
    assert.ok(up&&up.steps===32&&Math.abs(up.endD-hall.well[1])<.02,name)
    assert.equal(ways.length,2);assert.equal(hall.flights.length,m.aprons.length)
    assert.ok(hall.y>m.y+.25&&hall.z<st.d+st.half)
    for(const f of hall.flights)for(const s of flat)
      assert.ok(s.z<=hall.well[0]+.01||s.a>=hall.well[1]-.01||s.r<=f.x-f.width/2-.05||s.l>=f.x+f.width/2+.05,name)
  }
  assert.equal(visit('Kd','오리',1).hall,undefined)
})
test('the Incheon lines and the Seohae Line lead up their own stairs into the hall',()=>{
  for(const dir of [1,-1])for(const [route,name,flights] of [['Ka','경인교대입구',2],['Ka','신연수',1],['Ka','검단호수공원',2],['Ki','신현',2],['Kb','가정',2],['Kb','모래내시장',2]]){
    const {hall,st,m,course}=visit(route,name,dir),{batch:b}=m,flat=[]
    b.add=b.quad=()=>{}
    b.sweep=(key,a,z,p)=>{if(p.length===2&&Math.abs(p[0][1]-p[1][1])<1e-6&&p[0][1]>m.floor+3.8)flat.push({key,a,z,l:Math.min(p[0][0],p[1][0]),r:Math.max(p[0][0],p[1][0]),h:p[0][1]})}
    m.platform();m.furniture();m.canopy();b.registerExits(st,m.gap,m.aprons)
    const own=platformExits(course,st)
    assert.equal(hall.flights.length,flights,name)
    const {well:[from,to],moving:[back,end]}=hall
    // Only the platform next to the train counts its ways out.
    for(const f of hall.flights.slice(0,1)){
      // The last tread of the platform stairs is the edge of the hall.
      // Beside an escalator the stairs take the open side of the well.
      const x=f.x*course.layoutSign(f.d),way=own.find(e=>Math.abs(e.x-x)<(route==='Ki'?f.width/2:.1)&&e.endD>e.d&&Math.abs(e.endD-to)<.05)
      assert.ok(way,name+' '+dir+' '+own.map(e=>[e.x,e.d-st.d,e.endD-st.d].map(v=>v.toFixed(2))))
      assert.ok(Math.abs(way.endY-hall.y)<.12,name+' '+(way.endY-hall.y))
    }
    assert.ok(from<to&&to<back-1.5&&back<end&&end<hall.gate-5)
    // Nothing of the platform closes the openings below the hall.
    for(const f of hall.flights)for(const s of flat)
      assert.ok(s.z<=from+.01||s.a>=end-.01||s.r<=f.x-f.width/2+.05||s.l>=f.x+f.width/2-.05||s.key==='granite',name+' '+s.key+' '+s.h)
    // The other bank, if there is one, still leads to the street.
    if(route!=='Kb')assert.ok(own.some(e=>e.endD<hall.a),name)
  }
})
test('one pair of flights at a Line 9 station leads on to a hall, both ways',()=>{
  for(const dir of [1,-1])for(const name of ['마곡나루','당산','여의도','신논현','언주','송파나루','중앙보훈병원']){
    // Its platforms are laid out with the model.
    const {m,st}=visit('K9',name,dir)
    m.platform();m.canopy()
    const hall=stationHall(st)
    assert.equal(hall.flights.length,m.aprons.length,name)
    const {well:[from,to],flights}=hall
    assert.ok(flights.every(f=>m.aprons.some(p=>f.x-f.width/2>p.left-.1&&f.x+f.width/2<p.right+.1)),name)
    assert.ok(flights.every(f=>Math.abs(hall.y-m.floor-f.count*.157)<1e-9&&f.d>st.d))
    // Headroom under the lid in front of the opening.
    assert.ok(m.y-m.floor-Math.ceil((from-flights[0].d)/.292)*.157>2.1,name)
    assert.ok(to<hall.gate-5&&hall.z<st.d+st.half,name)
    // Columns stand clear of the stairs.
    const kit={material:()=>({}),has:()=>true,ownSign(){},sign(){}},b=new Batch(m.c,kit),columns=[]
    for(const key of ['box','pole']){
      const draw=b[key].bind(b)
      b[key]=(k,d,x,y,...rest)=>{if(k==='base'&&Math.abs(y-hall.y-2.95/2)<.001)columns.push([d,x]);draw(k,d,x,y,...rest)}
    }
    buildHall(b,st,hall,m.dress(),m.labels)
    assert.ok(columns.length>=6,name+' '+columns.length)
    for(const [d,x] of columns)for(const f of flights)
      assert.ok(d<from-.5||d>to+1||Math.abs(x-f.x)>f.width/2+.5,name+' '+x+' '+f.x)
  }
})
test('open, stacked, separately built and bespoke stations keep their own stairs',()=>{
  for(const [route,name] of [['K2','성수'],['K9','가양'],['K2','건대입구'],['K2','강남']])
    assert.equal(visit(route,name,1).hall,undefined,name)
})
test('a hall that would break through the street is left out',()=>{
  for(const [cover,built,climb] of [[2,false,-1],[3.6,true,4],[20,true,13]]){
    const {course,hall,ground}=visit('K3','일원',1,cover)
    // The line falls a little along the hall.
    const level=(x,z)=>Math.max(ground(),-Infinity)
    assert.equal(buried(course,hall,level),built)
    if(!built)assert.equal(hall.climb,climb)
    else assert.ok(Math.abs(hall.climb-climb)<=9&&hall.climb<=13&&mouthRun(hall)>=1.7)
  }
})
test('the way from an exit leads to the hall, and back to the same exit',()=>{
  for(const dir of [1,-1]){
    const {course,st,ground,hall}=visit('K3','일원',dir)
    const land={ground,onTrack:()=>false}
    const p=new Passages(course,()=>land),numbers=exitNumbers(course,st)
    assert.ok(numbers.length>1&&numbers.every((n,i)=>!i||parseFloat(n)>=parseFloat(numbers[i-1])))
    const to=p.inside(st),[foot,end]=to.way
    assert.ok(Math.abs(to.y-(course.frame(hall.z).y+hall.y+hall.climb*.157))<1)
    // Facing the hall.
    assert.ok(-Math.sin(to.yaw)*(foot.x-end.x)-Math.cos(to.yaw)*(foot.z-end.z)>0)
    const n=Math.hypot(end.x-foot.x,end.z-foot.z),wish={x:(end.x-foot.x)/n*4,z:(end.z-foot.z)/n*4}
    const who={eye:end,feet:end.y,wish,stuck:0,footing:()=>undefined,brink:()=>false}
    const out=p.through(who,()=>true)
    assert.ok(out,'out');assert.ok(Math.hypot(out.x-end.x,out.z-end.z)>1)
    assert.equal(p.through({...who,wish:{x:-wish.x,z:-wish.z}},()=>true),undefined)
  }
})
test('the vault of 석남 rises over the paid side only, and no column stands under it',()=>{
  for(const dir of [1,-1])for(const name of ['석남','서부여성회관']){
    const {m,st,hall}=visit('Kb',name,dir),high=[],flat=[],posts=[]
    const b=new Batch(m.batch.course,m.batch.kit,'hall')
    b.sweep=(key,a,z,p)=>{if(key==='ceiling-panel')flat.push([a,z]);if(p.length>10)high.push([a,z,Math.max(...p.map(q=>q[1]))])}
    b.pole=(key,d,x,y,r)=>{if(key==='steel'&&r>.2)posts.push(d)}
    b.rod=b.quad=b.box=b.face=b.place=b.hoop=()=>{}
    buildHall(b,st,hall,m.dress(),{ads:[]})
    const [[edge,z]]=flat,[a,end,crown]=high[0]
    assert.ok(a===hall.a&&end===edge&&z===hall.z&&edge>hall.gate+1.2,name)
    assert.ok(Math.abs(crown-hall.y-2.95-3.2)<1e-6)
    assert.ok(posts.length&&posts.every(d=>d>edge),name)
  }
})
test('a bed of plants keeps to the wall between the gates and the way out',()=>{
  for(const dir of [1,-1])for(const [name,kind] of [['시민공원','curb'],['가정중앙시장','basin']]){
    const {m,hall}=visit('Kb',name,dir),b=new Batch(m.batch.course,m.batch.kit,'hall'),seen=[]
    b.coord=(d,x,y)=>{seen.push([d,x,y]);return new T.Vector3(x,y,d)}
    b.quad=b.box=b.face=b.add=()=>{}
    hallGarden(b,hall,kind,1)
    assert.ok(seen.length>8,name)
    for(const [d,x,y] of seen){
      assert.ok(d>hall.gate+5&&d<hall.z-2.5,name+' '+d)
      assert.ok(x>=hall.left&&x<hall.left+1.3,name+' '+x)
      assert.ok(y>=hall.y&&y<hall.y+.6)
    }
  }
})
test('colours of halls name real stations once',()=>{
  const seen=new Set(),lines=Object.entries(net)
  for(const {route,ids,...paint} of rows)for(const id of ids){
    assert.ok(lines.some(([k,l])=>k.startsWith(route)&&l.stops.some(s=>s.code===id)),route+'/'+id)
    assert.ok(!seen.has(route+id));seen.add(route+id)
    for(const [k,v] of Object.entries(paint)){
      if(k==='pattern'){assert.ok(['cross','grid','check','dash','curve','line','strew'].includes(v));continue}
      if(k==='garden'){assert.ok(['curb','basin'].includes(v));continue}
      if(k==='clad'){assert.ok(['tile','slat'].includes(v));continue}
      if(k==='spot'){assert.ok(v>.05&&v<.6);continue}
      if(k==='lights'){assert.ok(['panel','strip'].includes(v));continue}
      if(k==='atrium'){assert.ok(v>4&&v<6);continue}
      if(k==='stout'){assert.ok(v>.5&&v<=1);continue}
      if(k==='rise'){assert.ok(v>1&&v<4);continue}
      if(k==='lanes'){assert.ok(Number.isInteger(v)&&v>2&&v<9);continue}
      if(k==='bars'){assert.ok(paint.screen&&v>0&&v<9);continue}
      if(k==='reach'){assert.ok(paint.crown&&v[0]>.2&&v[1]>v[0]&&v[1]<=2.95);continue}
      if(k==='polish'||k==='turn'||k==='eight'||k==='globe'){assert.equal(v,true);continue}
      if(k==='band'){assert.equal(v,'none');continue}
      assert.ok(['wall','floor','inlay','post','mate','stripe','ceiling','booth','door','dado','guide','counter','board','way','lid','foot','crown','screen','over','rail','machine','wave','far'].includes(k));if(k!=='booth'||v!=='none')assert.match(v,/^#[0-9a-f]{6}$/)
    }
  }
})
