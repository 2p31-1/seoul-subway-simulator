import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import rows from '../src/seoul/concourse.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {Passages} from '../src/scene/passages.ts'
import {Batch} from '../src/scene/geometry.ts'
import {barrel,coffers,crownOval,crowns,inOval} from '../src/scene/stations/hall-crown.ts'
import {alongHall,buildHall,buried,exitNumbers,hallCeiling,hallCourse,hallHoles,mouthRun,mouthWidth,stationHall,trackD,withinHall} from '../src/scene/concourse.ts'
import {lineHall,lineHallKeys} from '../src/scene/stations/line34-halls.ts'
import * as T from 'three'
import {hallGarden} from '../src/scene/stations/hall-garden.ts'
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
  for(const [route,name] of [['K7','사가정'],['K7','고속터미널'],['K8','암사'],['K7','석남'],['K7','부천종합운동장']])for(const dir of [1,-1]){
    const {hall,st,m,course}=visit(route,name,dir),{batch:b}=m
    b.add=b.quad=()=>{}
    m.platform();m.furniture();b.registerExits(st,m.gap,m.aprons)
    const [way,...more]=platformExits(course,st),[f,g]=hall.flights
    assert.equal(more.length,0,name);assert.ok(Math.abs(way.endY-hall.y)<.01)
    assert.ok(Math.abs(Math.abs(way.x)-Math.abs(f.x))+way.width/2<=f.width/2+.01)
    for(const [l,r] of hallHoles(hall))assert.ok(l>=hall.left&&r<=hall.right&&r-l>2,name)
    if(g)assert.ok(Math.abs(f.x+g.x-m.wall-m.farWall)<1e-6&&g.width===f.width)
  }
})
test('a pair of islands shares one hall with stairs from each, and the Eungam loop has one flight',()=>{
  for(const [route,name,flights] of [['K5','방화',2],['K5','상일동',2],['K6','상월곡',2],['K6','봉화산',2],['K7','수락산',2],['K7','청담',2],['K7','온수',2],
    ['K6','새절',1],['K6','역촌',1],['K6','불광',1],['K6','독바위',1],['K6','연신내',1],['K6','구산',1]])for(const dir of route==='K6'&&flights===1?[1]:[1,-1]){
    const {hall,st,m,course}=visit(route,name,dir),{batch:b}=m,posts=[],treads=[],box=b.box.bind(b)
    b.add=b.quad=()=>{}
    b.box=(...v)=>{if(v[0]==='base'&&Math.abs(v[6]-.294)<1e-6)treads.push(v[2]);box(...v)}
    b.pole=(key,d,x,y,r,h)=>{if(h>2&&r>.25)posts.push([d,x,r])}
    b.place=(g,key,d,x,y,w,h)=>{if(key.startsWith('post')&&h>2)posts.push([d,x,w/2])}
    m.platform();m.furniture();b.registerExits(st,m.gap,m.aprons)
    assert.ok(hall,name);assert.equal(hall.flights.length,flights,name)
    const ways=platformExits(course,st)
    // Passengers only use the stairs of their own platform.
    assert.equal(ways.length,1,name)
    for(const way of ways)assert.ok(Math.abs(way.endY-hall.y)<.01,name)
    for(const f of hall.flights){
      assert.ok(m.aprons.some(a=>f.x-f.width/2>a.left-.05&&f.x+f.width/2<a.right+.05),name+' stairs on a platform')
      assert.equal(treads.filter(x=>Math.abs(x-f.x)<.6).length,f.count,name+' steps')
      for(const [d,x,r] of posts)if(d>f.d&&d<f.d+f.count*.292)assert.ok(Math.abs(x-f.x)>f.width/2+r-.3,`${name} post ${(d-f.d).toFixed(1)} ${(x-f.x).toFixed(2)}`)
    }
  }
})
test('every station of the Sillim line has a hall clear of its lower tunnel roof',()=>{
  for(const dir of [1,-1])for(const {name} of net.Kn.stops){
    const {hall,st,m,course,ground}=visit('Kn',name,dir),{batch:b}=m
    b.add=b.quad=()=>{}
    m.platform();m.furniture();b.registerExits(st,m.gap,m.aprons)
    assert.ok(hall,name);assert.equal(hall.flights.length,m.aprons.length,name)
    assert.ok(hall.y>4.9&&buried(course,hall,ground),name)
    const [way]=platformExits(course,st);assert.ok(Math.abs(way.endY-hall.y)<.01,name)
    // The bored tunnels go on under the open area with 4.53 m of headroom.
    assert.ok(hall.y-.3>4.53)
    // The street lies above the hall at every station.
    assert.ok(st.platformDepth-hall.y>3.5,name)
  }
})
test('the bank of stairs ahead of the middle leads into a hall on the Suin-Bundang, Shinbundang, Gyeonggang and GTX-A lines',()=>{
  for(const [route,name] of [['Kd','한티'],['Kd','도곡'],['Kd','모란'],['Kd','수원시청'],['Kg','논현'],['Kg','양재'],['Kg','광교중앙'],['Kh','판교'],['Kh','성남'],['Kh','이매'],
    ['Kd','오리'],['Kd','고색'],['Ko','운정중앙'],['Ko','서울역'],['KoS','수서'],['KoS','동탄']])for(const dir of [1,-1]){
    const {m,st,course}=visit(route,name,dir),{batch:b}=m,flat=[]
    b.add=b.quad=()=>{}
    b.sweep=(key,a,z,p)=>{if(p.length===2&&Math.abs(p[0][1]-p[1][1])<1e-6&&p[0][1]>m.y-.2)flat.push({a,z,l:Math.min(p[0][0],p[1][0]),r:Math.max(p[0][0],p[1][0])})}
    m.platform();m.furniture();b.registerExits(st,m.gap,m.aprons)
    const hall=stationHall(st),ways=platformExits(course,st),up=ways.find(e=>Math.abs(e.endY-hall.y)<.01)
    assert.ok(up&&up.steps===32&&Math.abs(up.endD-hall.well[1])<.02,name)
    assert.equal(ways.length,2);assert.equal(hall.flights.length,m.aprons.length)
    // Past the end of the platform the hall lies over the tunnels, 5.86 m high.
    assert.ok(hall.y>m.y+.25&&(hall.z<st.d+st.half||hall.y-.3>5.86&&hall.z<st.d+st.half+8),name)
    for(const f of hall.flights)for(const s of flat)
      assert.ok(s.z<=hall.well[0]+.01||s.a>=hall.well[1]-.01||s.r<=f.x-f.width/2-.05||s.l>=f.x+f.width/2+.05,name)
  }
  assert.equal(visit('Kh','초월',1).hall,undefined);
})
test('the Incheon lines and the Seohae Line lead up their own stairs into the hall',()=>{
  for(const dir of [1,-1])for(const [route,name,flights] of [['Ka','경인교대입구',2],['Ka','신연수',1],['Ka','박촌',2],['Ka','국제업무지구',2],['Ka','검단호수공원',2],['Ki','신현',2],['Ki','원종',2],['Kb','가정',2],['Kb','모래내시장',2]]){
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
test('the Byeollae extension has ovals, a disc and hoops over the open area',()=>{
  for(const dir of [1,-1])for(const [name,kind] of [['별내','louver'],['다산','halo'],['동구릉','drop'],['암사역사공원','rings']]){
    const {hall,m}=visit('K8',name,dir),o=crownOval(kind,hall.gate,hall.z,hall.left,hall.right),top=hall.y+2.95
    assert.ok(o.x-o.rx>hall.left+1&&o.d-o.rd>hall.gate+2&&o.d+o.rd<hall.z-1.8,name)
    const kit={material:()=>({}),has:()=>true,ownSign(){},sign(){}},b=new Batch(m.c,kit),posts=[],lid=[],low=[]
    const pole=b.pole.bind(b),sweep=b.sweep.bind(b)
    b.pole=(k,d,x,y,r,h,c)=>{if(h>2.5)posts.push([d,x,y+h/2]);if(k==='lamp')low.push(y);pole(k,d,x,y,r,h,c)}
    b.sweep=(k,u,v,p,...rest)=>{if(k==='ceiling-panel'&&p.every(q=>Math.abs(q[1]-top)<.001))lid.push([u,v,...p.map(q=>q[0])]);sweep(k,u,v,p,...rest)}
    buildHall(b,m.st,hall,m.dress(),m.labels)
    const inside=posts.filter(([d,x])=>inOval(o,d,x)),open=kind==='louver'||kind==='halo'
    if(kind!=='rings')assert.equal(inside.length,kind==='louver'?0:1,name)
    // Columns end at the ceiling above them, and no panel hides the oval.
    for(const [,,h] of inside)assert.ok(Math.abs(h-top-(kind==='halo'?.28:0))<.001,name)
    const over=lid.some(([u,v,l,r])=>[0,.3,.6,.9].some(t=>[-1,1].some(s=>{const d=o.d,x=o.x+s*t*o.rx;return d>u&&d<v&&x>l&&x<r})))
    assert.equal(over,!open,name)
    assert.ok(low.every(h=>h>hall.y+2.4),name)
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
test('Gangnam leads its wide middle stairs into a hall',()=>{
  for(const dir of [1,-1]){
    const {hall,m,st,course}=visit('K2','강남',dir),{batch:b}=m
    b.add=b.quad=()=>{};b.sweep=()=>{}
    m.platform();m.furniture();b.registerExits(st,m.gap,m.aprons)
    assert.equal(hall.flights.length,2)
    assert.ok(platformExits(course,st).some(e=>Math.abs(e.endY-hall.y)<.01))
  }
})
test('open, stacked, separately built and bespoke stations keep their own stairs',()=>{
  for(const [route,name] of [['K2','성수'],['K9','가양'],['K2','건대입구']])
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
test('a second storey is left out where the street is too close',()=>{
  const {plan,tracks}=departure(db,'K3',0,1),course=new Course(plan.line,1,tracks),st=course.stations.find(s=>s.stop.name==='도곡')
  const kit={material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}}
  for(const [cover,tall] of [[20,3.2],[5,undefined]]){
    const {hall}=new Station(course,kit,st,{},null,{});assert.equal(hall.tall,3.2)
    assert.ok(buried(course,hall,(x,z)=>course.place(st.d,0,hall.y).y+cover));assert.equal(hall.tall,tall)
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
      if(k==='gates'){assert.ok(['arms','steel','blue'].includes(v));continue}
      if(k==='column'){assert.ok(['round','square','none'].includes(v));continue}
      if(k==='lanes'){assert.ok(Number.isInteger(v)&&v>1&&v<10);continue}
      if(k==='shell'){assert.ok(['tile','slat','panel','steel'].includes(v));continue}
      if(k==='crown'){assert.ok(crowns.includes(v));continue}
      if(k==='pattern'){assert.ok(['cross','grid','check','patch','dash','strips','scatter','rungs','curve','slabs','line','strew','plain'].includes(v));continue}
      if(k==='lights'){assert.ok(['panel','along','line','strip','spot'].includes(v));continue}
      if(['bench','tiled','clean','coffer'].includes(k)){assert.equal(v,true);continue}
      if(k==='turn'||k==='eight'||k==='polish'){assert.equal(v,true);continue}
      if(k==='arch'){assert.ok(v>.6&&v<2.5);continue}
      if(k==='pad'){assert.ok(['square','round'].includes(v));continue}
      if(k==='dadoTop'){assert.ok(v>.3&&v<1.6&&paint.dado);continue}
      if(k==='girth'){assert.ok(v>=.3&&v<=.9);continue}
      if(k==='garden'){assert.ok(['curb','basin'].includes(v));continue}
      if(k==='spot'){assert.ok(v>.05&&v<.6);continue}
      if(k==='globe'){assert.equal(v,true);continue}
      if(k==='atrium'){assert.ok(v>4&&v<6);continue}
      if(k==='stout'){assert.ok(v>.5&&v<=1);continue}
      if(k==='rise'){assert.ok(v>1&&v<4);continue}
      if(k==='bars'){assert.ok(paint.screen&&v>0&&v<9);continue}
      if(k==='reach'){assert.ok(paint.cap&&v[0]>.2&&v[1]>v[0]&&v[1]<=2.95);continue}
      if(k==='band'){assert.equal(v,'none');continue}
      if(k==='tall'){assert.ok(v>2&&v<5);continue}
      if(k==='cladding'){assert.ok(['panel','brick','upright','course'].includes(v));continue}
      // Hoops follow each other up the column without touching.
      if(k==='hoops'){v.forEach(([at,deep,c],i)=>{assert.match(c,/^#[0-9a-f]{6}$/);assert.ok(at-deep/2>=.14&&(!i||at-deep/2>=v[i-1][0]+v[i-1][1]/2-1e-6),id)});continue}
      if(k==='gallery'){assert.ok(['glass','bars'].includes(v)&&paint.tall);continue}
      assert.ok(['wall','floor','inlay','post','mate','stripe','ceiling','booth','door','dado','crownColor','guide','counter','lattice','frame','tree','board','way','lid','foot','cap','screen','over','rail','machine','wave','far'].includes(k));if(k!=='booth'||v!=='none')assert.match(v,/^#[0-9a-f]{6}$/)
    }
  }
})
test('the arrival display over the gates hides none of the words on its board',()=>{
  for(const [route,name] of [['K5','송정'],['K5','청구'],['K7','사가정'],['Kg','양재'],['K3','도곡'],['K9','여의도']])for(const dir of [1,-1]){
    const {m,st}=visit(route,name,dir)
    m.platform();m.canopy()
    const kit={material:()=>({}),has:()=>true,ownSign(){},sign(){}},b=new Batch(m.c,kit),faces=[]
    const draw=b.face.bind(b)
    b.face=(key,d,x,y,w,h,...rest)=>{faces.push({key,d,x,y,w,h});draw(key,d,x,y,w,h,...rest)}
    buildHall(b,st,stationHall(st),m.dress(),{...m.labels,led:'led'})
    const led=faces.find(f=>f.key==='led'),board=faces.find(f=>f.key.endsWith(' gates'))
    assert.ok(led&&board,name)
    assert.ok(Math.abs(led.x-board.x)<1e-6&&Math.abs(led.y-board.y)<.05,name)
    // Close to the board, and narrower than the gap between the two arrows.
    assert.ok(led.d>board.d&&led.d-board.d<.2,name)
    assert.ok((led.w/2+.05)/board.w*1536<250,name+' '+led.w/board.w)
  }
})
test('an upper floor stands behind its railing over the gates, and ceiling bands pass over the columns',()=>{
  for(const [route,name] of [['K3','도곡'],['K3','대청'],['K4','인덕원']])for(const dir of [1,-1]){
    const {m,st,course,ground}=visit(route,name,dir,24)
    m.platform();m.canopy()
    const hall=stationHall(st);assert.ok(buried(course,hall,ground),name)
    const kit={material:()=>({}),has:()=>true,ownSign(){},sign(){}},b=new Batch(m.c,kit),paint=[],rails=[],posts=[]
    const {box,pole,sweep}=b
    b.sweep=function(k,u,v,p,...r){if(k==='paint'&&p.length===2)paint.push({u,v,l:p[0][0],r:p[1][0],h:p[0][1]});return sweep.call(this,k,u,v,p,...r)}
    b.box=function(k,d,x,y,w,h,l,...r){if(k==='steel'&&w>hall.right-hall.left-.1)rails.push({d,y});return box.call(this,k,d,x,y,w,h,l,...r)}
    b.pole=function(k,d,x,y,r,...q){if(k!=='steel'&&r>.3)posts.push([d,x]);return pole.call(this,k,d,x,y,r,...q)}
    buildHall(b,st,hall,m.dress(),m.labels)
    const top=hall.y+2.95
    if(name!=='인덕원'){
      assert.ok(hall.tall&&rails.length,name)
      // Hand height over the floor of the storey above, under its ceiling.
      const hand=Math.max(...rails.map(r=>r.y))
      assert.ok(hand>top+1.8&&hand<top+hall.tall-.8&&rails.every(r=>r.d>hall.gate&&r.d<hall.z-8),name)
    }else{
      const bands=paint.filter(p=>Math.abs(p.h-top)<.01)
      assert.ok(bands.length>=5,name)
      for(const [d,x] of posts)if(Math.abs(d-hall.gate)<20&&bands.some(p=>Math.abs(p.l-x)<2))
        assert.ok(bands.some(p=>p.l<x&&p.r>x),name+' '+x)
    }
  }
})
test('the halls of the Goldline and the airport railway stand over the end with the stairs',()=>{
  for(const dir of [1,-1])for(const [route,name,flights] of [['Km','마산',2],['Km','걸포북변',2],['Km','김포공항',2],['Ke','서울역',1],['Ke','디지털미디어시티',2],['Ke','마곡나루',2],['Ke','인천공항2터미널',1]]){
    const {hall,st,m,course}=visit(route,name,dir),{batch:b}=m,flat=[]
    b.add=b.quad=()=>{}
    b.sweep=(key,a,z,p)=>{if(p.length===2&&Math.abs(p[0][1]-p[1][1])<1e-6&&p[0][1]>m.y-.2)flat.push({a,z,l:Math.min(p[0][0],p[1][0]),r:Math.max(p[0][0],p[1][0])})}
    m.platform();m.furniture();b.registerExits(st,m.gap,m.aprons)
    const own=stationHall(st),up=platformExits(course,st).find(e=>Math.abs(e.endY-own.y)<.01),side=own.left+own.right
    assert.equal(hall,undefined);assert.ok(up&&up.steps===32,name)
    assert.equal(own.flights.length,flights,name)
    // Gimpo's stairs stand at one end only, so the hall changes sides.
    const back=own.turn!==undefined
    assert.equal(back,route==='Km'&&(name==='걸포북변'?-dir:dir)>0,name+dir)
    assert.ok(Math.abs(trackD(own,own.flights[0].d)-up.d)<.6&&Math.abs(trackD(own,own.well[1])-up.endD)<.05,name)
    for(const f of own.flights)for(const s of flat){
      const x=back?side-f.x:f.x,[u,v]=own.well.map(d=>trackD(own,d)).sort((p,q)=>p-q)
      assert.ok(s.z<=u+.01||s.a>=v-.01||s.r<=x-f.width/2-.05||s.l>=x+f.width/2+.05,name)
    }
    // The turned line meets the real one at the same places.
    const p=hallCourse(course,own).place(own.gate,1,own.y),q=course.place(trackD(own,own.gate),back?side-1:1,own.y)
    if(course.layoutSign(own.gate)>0)assert.ok(Math.hypot(p.x-q.x,p.y-q.y,p.z-q.z)<1e-6,name)
    // Columns stand clear of the stairs and of the tactile path.
    const kit={material:()=>({}),has:()=>true,ownSign(){},sign(){}},h=new Batch(hallCourse(course,own),kit,''),columns=[],ribs=[]
    for(const key of ['box','pole']){const draw=h[key].bind(h);h[key]=(k,d,x,y,...rest)=>{if((k==='base'||k==='steel')&&Math.abs(y-own.y-2.95/2)<.001)columns.push([d,x]);draw(k,d,x,y,...rest)}}
    const sweep=h.sweep.bind(h);h.sweep=(k,a,z,p,...rest)=>{if(k==='ribs')ribs.push([a,z,p[0][0],p[1][0]]);sweep(k,a,z,p,...rest)}
    buildHall(h,st,own,m.dress(),m.labels)
    assert.ok(columns.length>=6,name+columns.length)
    for(const [d,x] of columns){
      for(const f of own.flights)assert.ok(d<own.well[0]-.5||d>own.well[1]+1||Math.abs(x-f.x)>f.width/2+.5,name)
      for(const [a,z,l,r] of ribs)if(z-a>3)assert.ok(d<a||d>z||x<l-.6||x>r+.6,name+' '+[d,x,l,r])
    }
  }
  assert.equal(visit('Km','구래',1).hall,undefined)
})
test('features of single halls on Lines 3 and 4 stay clear of the walk, the stairs and the way out',()=>{
  for(const key of lineHallKeys)for(const dir of [1,-1]){
    const [route,id]=key.split('/'),name=net[route].stops.find(q=>q.code===id).name
    const {hall,m}=visit(route,name,dir),{left,right,a,z,gate,y,well:[,w1]}=hall,top=y+2.95
    const kit={material:()=>({}),has:()=>true,ownSign(){},sign(){}},b=new Batch(m.c,kit)
    const parts=[],add=(k,d,x,y0,y1,x0,x1,d0=d,d1=d)=>parts.push({k,d,x,y0,y1,x0,x1,d0,d1})
    b.box=(k,d,x,h,w,t,l)=>add(k,d,x,h-t/2,h+t/2,x-w/2,x+w/2,d-l/2,d+l/2)
    b.pole=(k,d,x,h,r,t)=>add(k,d,x,h-t/2,h+t/2,x-r,x+r,d-r,d+r)
    b.pipe=(k,u,v,x,h,r)=>add(k,(u+v)/2,x,h-r,h+r,x-r,x+r,u,v)
    b.sweep=(k,u,v,p)=>add(k,(u+v)/2,p[0][0],Math.min(...p.map(q=>q[1])),Math.max(...p.map(q=>q[1])),Math.min(...p.map(q=>q[0])),Math.max(...p.map(q=>q[0])),u,v)
    b.face=(k,d,x,h,w,t,yaw,_c,rx)=>rx?add(k,d,x,h,h,x-w/2,x+w/2,d-t/2,d+t/2):Math.abs(Math.sin(yaw))>.9?add(k,d,x,h-t/2,h+t/2,x,x,d-w/2,d+w/2):add(k,d,x,h-t/2,h+t/2,x-w/2,x+w/2)
    // The posts as buildHall sets them, and the flights to the street.
    const off=(right-left)*.34,posts=[-3.9,3.9,10.9].flatMap(d=>[left+off,right-off].map(x=>[gate+d,x,.42,2.95]))
    lineHall(b,key,{left,right,a,z,gate,y,top,posts})
    assert.ok(parts.length||key==='K4/440'||key==='K4/421',key)
    for(const p of parts){
      assert.ok(p.x0>=left-.001&&p.x1<=right+.001&&p.y0>=y-.001&&p.y1<=top+.001&&p.d0>=a-.001&&p.d1<=z+.001,key+' '+JSON.stringify(p))
      // Overhead, flat against a wall, or the drum in the open area.
      const wall=p.x1<left+.1||p.x0>right-.1
      assert.ok(wall||p.y0>y+2.15||key==='K4/413'&&p.d0>gate+5&&p.d1<z-3&&p.d0>w1+1
        // In the floor, on a column or on the booth.
        ||p.y1<y+.02||(p.k==='hall-bars'||key==='K3/323')&&posts.some(q=>Math.abs(p.d-q[0])<.4&&Math.abs(p.x-q[1])<.4)
        ||Math.hypot(p.d-gate,p.x-right+2.15)<1.5,key+' '+JSON.stringify(p))
    }
  }
})

test('refitted halls of Line 1 have slats across the ceiling, and steel that caps the columns',()=>{
  for(const [name,capped] of [['신설동',false],['동대문',true],['종로5가',true]])for(const dir of [1,-1]){
    const {m,st,course,ground}=visit('K1',name,dir,24)
    m.platform();m.canopy()
    const hall=stationHall(st);assert.ok(buried(course,hall,ground),name)
    const kit={material:()=>({}),has:()=>true,ownSign(){},sign(){}},b=new Batch(m.c,kit),slats=[],tubes=[],heads=[]
    const {box,sweep}=b,top=hall.y+2.95
    b.sweep=function(k,u,v,p,...r){
      if(k==='paint'&&v-u<.2&&Math.abs(p[0][1]-top)<.001)slats.push([u,v])
      if(k==='lamp'&&v-u>30)tubes.push((p[0][0]+p[1][0])/2)
      return sweep.call(this,k,u,v,p,...r)
    }
    b.box=function(k,d,x,y,w,h,l,...r){if(k==='steel'&&h>.8&&h<.9&&w>.5)heads.push({x,w,y0:y-h/2,y1:y+h/2});return box.call(this,k,d,x,y,w,h,l,...r)}
    buildHall(b,st,hall,m.dress(),m.labels)
    assert.ok(slats.length>150&&slats.every(([u,v])=>u>=hall.a&&v<=hall.z),name)
    assert.equal(tubes.length,4,name);assert.ok(tubes.every(x=>x>hall.left&&x<hall.right),name)
    assert.equal(heads.length>0,capped,name)
    for(const h of heads){
      assert.ok(h.y0>hall.y+2&&h.y1<top+.01,name)
      // No tube runs through a column.
      assert.ok(tubes.every(x=>Math.abs(x-h.x)>h.w/2+.13),name)
    }
  }
})
test('halls of lines 5 to 7 do not take on the coloured panels over their platforms',()=>{
  for(const c of [0x8ba949,0x55786d,0xa9b36a,0x78734d,0xc4a242])assert.equal(hallCeiling('K7',c),0xcfcabb)
  for(const c of [0xcead94,0xdbc3b3,0xbfa28b])assert.equal(hallCeiling('K5',c),c)
  assert.equal(hallCeiling('K1',0x424242),0x424242)
})
test('the sunken ceiling of Godeok closes over the hall between its walls',()=>{
  const {m,st,course}=visit('K5','고덕',1);m.platform();m.canopy()
  const hall=stationHall(st),top=hall.y+2.95,area={flat:0,deep:0},b=new Batch(course,{material:()=>({}),has:()=>true})
  const quad=b.quad.bind(b);b.quad=(key,...r)=>{
    if(key==='base'){
      const p=r.slice(0,4),h=p.map(v=>v.y),[u,v]=[p[1].clone().sub(p[0]),p[3].clone().sub(p[0])]
      // Every face looks down into the hall.
      assert.ok(u.cross(v).y<0);area[Math.max(...h)-Math.min(...h)<.01?'flat':'deep']++
    }
    quad(key,...r)
  }
  let plain=0
  coffers(b,hall.a,hall.z,hall.gate,hall.left,hall.right,top,new T.Color(0xcfcdbd),(u,v,l,r)=>{assert.ok(v>=u);plain+=(v-u)*(r-l)})
  const n=area.deep/4;assert.ok(n>30);assert.equal(area.flat,n*5)
  assert.ok(plain<(hall.z-hall.a)*(hall.right-hall.left)*.25)
})
test('the lamps of a hall reach its far end where the platform below is short',()=>{
  const {m,st,course:c}=visit('Km','장기',1);m.platform();m.furniture();m.canopy()
  const hall=stationHall(st),x=(hall.left+hall.right)/2
  let past=0
  for(let d=hall.a+3;d<hall.z-3;d+=2){
    const at=trackD(hall,d),eye=c.place(at,x*c.layoutSign(at),hall.y+1.6)
    assert.ok(alongHall(st,at));assert.ok(withinHall(c,st,eye,at)>.95)
    if(Math.abs(at-st.d)>st.half+19)past++
  }
  assert.ok(past);assert.ok(!alongHall(st,trackD(hall,hall.z+1)))
})
test('Misa and Hanam City Hall have a round recess over the open area and dark stone round their columns',()=>{
  for(const dir of [1,-1])for(const [name,kind] of [['미사','halo'],['하남시청','well']]){
    const {m,st}=visit('K5',name,dir);m.platform();m.canopy()
    const hall=stationHall(st),tall=hall.tall??0,edge=tall?hall.gate+3.4:hall.gate,top=hall.y+2.95+tall
    const o=crownOval(kind,edge,hall.z,hall.left,hall.right),kit={material:()=>({}),has:()=>true,ownSign(){},sign(){}},b=new Batch(m.c,kit)
    assert.ok(o.d-o.rd>edge+1.5&&o.d+o.rd<hall.z-1.5&&o.x-o.rx>hall.left+.9,name)
    const lid=[],pads=[],sweep=b.sweep.bind(b),pole=b.pole.bind(b)
    b.sweep=(k,u,v,p,...r)=>{if(k==='ceiling-panel'&&p.every(q=>Math.abs(q[1]-top)<.001))lid.push([u,v,p[0][0],p[1][0]]);if(k==='paving-gloss'&&v-u<3)pads.push(p);sweep(k,u,v,p,...r)}
    b.pole=(k,d,x,y,r,h,...q)=>{if(h<.02&&r>.9)pads.push([d,x]);pole(k,d,x,y,r,h,...q)}
    buildHall(b,st,hall,m.dress(),m.labels)
    // The flat ceiling leaves the recess open.
    assert.ok(lid.length>8&&!lid.some(([u,v,l,r])=>u<o.d&&v>o.d&&l<o.x&&r>o.x),name)
    assert.ok(pads.length>=6,name)
  }
})

test('the barrel of a hall closes against its beams and faces down',()=>{
  for(const sign of [1,-1]){
    const sweeps=[],quads=[]
    const b={course:{layoutSign:()=>sign},coord:(d,x,y)=>new T.Vector3(d,y,x*sign),
      sweep:(key,u,v,line)=>sweeps.push([key,u,v,line]),quad:(key,...p)=>quads.push(p.slice(0,4))}
    barrel(b,10,20,-5,5,3,1.5,new T.Color(0xffffff))
    const panels=sweeps.filter(s=>s[0]==='ceiling-panel').map(s=>s[3])
    assert.equal(panels[0][0][0],-5);assert.ok(Math.abs(panels.at(-1)[1][0]-5)<1e-9)
    assert.ok(Math.max(...panels.flat().map(p=>p[1]))<=4.5+1e-9)
    // The end walls look into the hall from both ends.
    for(const [p,q,r] of quads){
      const n=q.clone().sub(p).cross(r.clone().sub(p)).x
      if(Math.abs(n)>1e-9)assert.equal(Math.sign(n),p.x===10?1:-1)
    }
  }
})
