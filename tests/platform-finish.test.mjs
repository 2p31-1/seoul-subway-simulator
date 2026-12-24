import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import rows from '../native/metal/src/port/data/platform-finish.json' with {type:'json'}
import survey from '../native/metal/src/port/data/station-survey.json' with {type:'json'}
import details from '../native/metal/src/port/data/platform-details.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {stationPlaque} from '../src/scene/station-plaques.ts'
import {repeats} from '../src/scene/stations/line2-finish.ts'
import {doorwayMarks,finishPitch,orangePads,platformFinish,secondPhase} from '../src/scene/platform-finish.ts'

test('platform finishes name real stations once per field',()=>{
  const net=seoulNetwork(db),seen=new Set()
  for(const {route,ids,...fields} of rows)for(const id of ids){
    assert.ok(net[route]?.stops.some(s=>s.code===id),route+'/'+id)
    for(const [field,value] of Object.entries(fields)){
      const key=[route,id,field].join('/')
      assert.ok(!seen.has(key),key);seen.add(key)
      if(field==='wall')assert.ok('wall-'+value in finishPitch,key)
      else if(field==='posts'||field==='facing')assert.ok(['all','stairs','foot','none'].includes(value),key)
      else if(field==='clad')assert.ok(['tile','small','bond','brick','panel','steel','marble','stone','reed'].includes(value),key)
      else if(field==='capital')assert.equal(value,true)
      else if(field==='radius')assert.ok(value>.2&&value<.9,key)
      else if(field==='doors')assert.ok(['studs','pads','line'].includes(value),key)
      else if(field==='patch'||field==='lead'||field==='trail')assert.equal(value,true,key)
      else if(field==='floor')assert.ok(value in repeats,key)
      else if(field==='slab'||field==='drum')assert.match(value,/^#[0-9a-f]{6}$/,key)
      else if(field==='inlay')assert.match(value,/^#[0-9a-f]{6}$/,key)
      else if(field==='stripes')assert.ok(value.length>1&&value.every(c=>/^#[0-9a-f]{6}$/.test(c)),key)
      else if(field==='through')assert.ok(['rail','bars','glass','mesh','smoke'].includes(value),key)
      else if(field==='vending')assert.match(value,/^#[0-9a-f]{6}$/,key)
      else if(field==='bandHeight')assert.ok(value>.3&&value<3.3,key)
      else if(field==='hoops'||field==='collar'||field==='seams'||field==='narrow')assert.equal(value,true,key)
      else if(field==='ledge'||field==='ledgeTop')assert.match(value,/^#[0-9a-f]{6}$/)
      else if(field.startsWith('seats'))assert.ok(value.length>4&&value.every(c=>/^#[0-9a-f]{6}$/.test(c)),key)
      else if(field==='row')assert.ok(value===1||value==='centre',key)
      else assert.ok(field==='guide'&&typeof value==='boolean'||field==='stools'&&value===true,key)
      if(field!=='facing')assert.equal(platformFinish(route,id,1)[field],value)
    }
  }
  assert.equal(platformFinish('G','G09',-1),undefined)
  for(const [branch,line,id] of [['K5M','K5','512'],['K1S','K1','131'],['K9X','K9','915']])
    assert.deepEqual(platformFinish(branch,id,-1),platformFinish(line,id,-1))
})

function furnish(route,id,dir){
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
  const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code===id)
  const m=new Station(course,{has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
  const boxes=[],posts=[],b=m.batch
  for(const part of [b,m.slideA,m.slideB,m.steps])part.add=()=>{}
  b.pole=(key,d,x,y,r,h)=>posts.push({key,d:d-st.d,x,r,h})
  // Tiled posts carry their size in their own shape and skip pole().
  b.place=(shape,key,d,x,y,w,h)=>posts.push({key,d:d-st.d,x,r:w/2,h,shape})
  b.box=(key,d,x,y,w,h,l,color)=>boxes.push({key,d:d-st.d,x,y,w,h,l,color})
  m.platform();m.furniture()
  // A column under a flat ceiling of the old lines ends just above the panels.
  const low=m.form?.ceiling==='flat'?m.form.height+.06:NaN
  return {m,boxes,posts:posts.filter(p=>p.h===m.y-m.floor||Math.abs(p.h-low)<1e-9),shafts:posts}
}

test('side platforms only have columns beside the stairs and keep the door passage clear',()=>{
  for(const dir of [1,-1]){
    assert.equal(furnish('K5','524',dir).posts.length,0)
    const some=furnish('K5','513',dir),every=furnish('K5','539',dir),island=furnish('K5','537',dir)
    assert.ok(some.posts.length>=8&&some.posts.every(p=>Math.abs(p.d)<22))
    assert.ok(every.posts.length>some.posts.length*2)
    for(const {m,posts} of [some,every,island])for(const p of posts){
      assert.equal(p.key,'post-tile')
      const near=Math.min(Math.abs(p.x),Math.abs(p.x-m.gap))
      assert.ok(near-p.r-m.edge>1.6,'passage behind the doors')
      // Four tiles to a repeat, each 0.1 m wide and 0.2 m high.
      const uv=p.shape.getAttribute('uv').array
      const u=Math.max(...uv.filter((_,i)=>i%2===0))*4,v=Math.max(...uv.filter((_,i)=>i%2))*4
      assert.ok(Math.abs(2*Math.PI*p.r/u-.1)<.002&&Math.abs(p.h/v-.2)<.01,'tile size')
    }
  }
})

test('a platform with one pier has it where the stairs land',()=>{
  for(const dir of [1,-1])for(const [route,id,key] of [['K7','747','post-tile-flat'],['K7','739','post-tile-flat']]){
    const {posts}=furnish(route,id,dir)
    const piers=posts.filter(p=>p.key===key)
    assert.equal(posts.length,piers.length,'no round columns')
    assert.equal(piers.length,2,route+id);assert.ok(piers.every(p=>p.d>-15.2&&p.d<=-8.9))
  }
})

test('round columns go on past the pier, or one stands before the stairs',()=>{
  for(const dir of [1,-1])for(const [route,id,count] of [['K8','819',3],['K7','743',6]]){
    const {posts}=furnish(route,id,dir),round=posts.filter(p=>p.key==='post-tile'),flat=posts.filter(p=>p.key==='post-tile-flat')
    assert.equal(flat.length,2,id);assert.equal(round.length,count*2,id)
    assert.ok(round.every(p=>p.d>-.1&&p.d<6.2*count))
  }
  const {posts}=furnish('K8','824',1)
  assert.ok(posts.length===2&&posts.every(p=>p.key==='post-tile'&&p.d<-12&&p.d>-14))
})

test('benches and lockers of a side platform stand on the wall side',()=>{
  for(const dir of [1,-1]){
    const {m,boxes}=furnish('K7','721',dir)
    const planks=boxes.filter(b=>b.key==='paint'&&b.l===1.86),lockers=boxes.filter(b=>b.key==='paint'&&b.h===2.08),cases=boxes.filter(b=>b.key==='steel'&&b.h===1.86)
    assert.ok(planks.length&&lockers.length===4&&cases.length===4,'a blue end panel and a case at each place')
    for(const [i,b] of cases.entries())assert.ok(Math.abs(b.d-lockers[i].d)<(b.l+lockers[i].l)/2+.02,'panel beside its case')
    for(const b of [...planks,...lockers,...cases]){
      const back=b.x<m.gap/2?b.x-b.w/2-m.wall:m.farWall-b.x-b.w/2
      assert.ok(back>=0&&back<1,'fixed to the wall')
    }
  }
})

test('moulded seats face the platform from the wall ledge',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K3',dir===1?0:db.K3.stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code==='325')
    const m=new Station(course,{has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
    const shells=[],b=m.batch
    for(const part of [b,m.slideA,m.slideB,m.steps])part.add=()=>{}
    b.sweep=(key,a,z,points)=>{if(key==='paint'&&points.length===8)shells.push(points)}
    m.platform();m.furniture()
    assert.ok(shells.length>=12&&shells.length%6===0)
    for(const p of shells){
      const x=p.map(q=>q[0]),left=x[0]<m.gap/2
      const wall=left?m.wall:m.farWall
      for(const v of x)assert.ok(left?v>wall&&v<wall+.65:v<wall&&v>wall-.65,'on the ledge')
    }
  }
})

test('every second phase stop has the winged wall sign and later extensions keep theirs',()=>{
  const net=seoulNetwork(db)
  for(const route of ['K5','K5M','K6','K7','K8']){
    const {plan,tracks}=departure(db,route,0,1)
    for(const st of new Course(plan.line,1,tracks).stations){
      const plaque=stationPlaque(net[route],st)
      if(!st.outside&&secondPhase(route,st.stop.code)){
        // Bokjeong has a small framed board, two more use pill boards.
        const pill={746:3.6,820:1.1,822:2.3}[st.stop.code]
        assert.equal(plaque?.width,pill??4.32,st.stop.name)
        if(plaque&&!pill)assert.ok(plaque.bands.length)
      }else if(!st.outside)assert.equal(plaque?.width,/^K[578]$/.test(route)?1.2:undefined,st.stop.name)
    }
  }
})

test('a column colour in the survey never meets an empty platform',()=>{
  // Gangdong and Gwangmyeongsageori have columns on the island only, Gajwa
  // only on the surface island of the trains for Seoul Station.
  for(const {route,id,postColor} of [...survey,...details])if(postColor&&id!=='548'&&route+id!=='KcSK315')
    assert.notEqual(platformFinish(route,id,id==='748'?1:-1)?.posts,'none',route+'/'+id)
  assert.equal(platformFinish('K7','748',-1).posts,'none')
})

test('the Yongsan tunnel stations have open platforms, with drums only at Gongdeok',()=>{
  for(const id of ['K311','K313','K314','K315'])assert.equal(platformFinish('Kc',id,-1).posts,'none')
  assert.equal(platformFinish('Kc','K312',-1).posts,'all')
})

test('the straight platforms of the Gwacheon line have no inner columns',()=>{
  for(const id of ['438','439','440','442'])assert.equal(platformFinish('K4',id,1).posts,'none')
})

test('red studs cover each doorway and screens stay above the queue',()=>{
  const studs=[],boxes=[],arrows=[]
  const b={sweep:(key,a,z)=>studs.push([key,a,z]),box:(key,d,x,y,w,h)=>boxes.push({key,d,x,y,h}),
    coord:(d,x,y)=>({d,x,y}),quad:(key,a,p)=>arrows.push([a,p])}
  const doors=Array.from({length:16},(_,i)=>10+i*4.9)
  doorwayMarks(b,doors,-1.6,-1,1.1,1.3,5)
  assert.deepEqual(studs.map(([k,a,z])=>[k,+(a+.65).toFixed(3),+(z-.65).toFixed(3)]),doors.map(d=>['door-studs',+d.toFixed(3),+d.toFixed(3)]))
  assert.equal(arrows.length,doors.length*3)
  // Two arrows per door point to the train at x=0, the middle one away.
  assert.equal(arrows.filter(([base,tip])=>tip.x>base.x).length,doors.length*2)
  assert.equal(boxes.filter(o=>o.key==='rubber').length,8)
  assert.ok(boxes.every(o=>o.y-o.h/2>1.1+2.1&&o.y+o.h/2<=5.001&&o.x<-1.6))
})

test('platforms with door pads have no continuous stud strip',()=>{
  for(const [route,id,pads] of [['Kl','S114',true],['Kn','S405',true],['K7','721',false]]){
    const {plan,tracks}=departure(db,route,0,1),course=new Course(plan.line,1,tracks)
    const st=course.stations.find(p=>p.stop.code===id)
    const m=new Station(course,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{}),strips=[]
    m.batch.add=m.batch.quad=()=>{}
    m.batch.sweep=(key,a,z)=>{if(key==='bumps'&&z-a>10)strips.push(key)}
    m.platform()
    assert.equal(strips.length===0,pads,route+'/'+id)
  }
})

test('only lines 5 and 6 lift the surveyed ceiling colour',()=>{
  for(const [route,id] of [['K5','513'],['K5M','P550'],['K6','646']])assert.equal(platformFinish(route,id,1).ceiling,1.5)
  for(const [route,id] of [['K2','222'],['K3','325'],['K4','440'],['K7','721'],['Ka','A01']])
    assert.equal(platformFinish(route,id,1).ceiling,1)
})

test('the passing track keeps a railing with a gap at every door position',()=>{
  for(const [route,id] of [['Kc','K131'],['Kf','P126']])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code===id)
    const m=new Station(course,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{})
    const glass=[],rails=[],b=m.batch
    for(const part of [b,m.slideA,m.slideB,m.steps]){
      part.add=()=>{}
      part.box=(key,d,x)=>{if(key==='glass')glass.push(x)}
    }
    b.sweep=(key,a,z,points)=>{if(key==='steel'&&points.every(p=>p[1]>m.floor+1.1&&p[1]<m.floor+1.2))rails.push({a,z,x:points[0][0]})}
    m.platformDoors()
    assert.ok(rails.length>40)
    // Trains stand on the main tracks, so the loops outside the islands pass.
    assert.equal(st.siding,'inner')
    const loop=sidingAt(course,st.d),idle=[loop,gapAt(course,st.d)-loop]
    for(const r of rails)assert.ok(idle.some(x=>Math.abs(Math.abs(r.x-x)-m.edge-.2)<.1),'beside a passing track')
    for(const x of glass)assert.ok(idle.every(q=>Math.abs(x-q)>m.edge+1),'no screen door there')
    assert.ok(glass.length>20)
    const train=course.line.train,half=train.length*train.count/2
    for(let i=0;i<train.count;i++)for(const dz of train.doors){
      const d=st.d+half-(i+.5)*train.length-dz
      assert.ok(!rails.some(r=>r.a<d&&r.z>d),'door position stays open')
    }
  }
})

test('the stair well is tiled like the platform wall and phase two walls carry no route map',()=>{
  // Lines 7 and 8 have open flights with railings; Sinsa (337) has stone walls instead of tiles.
  for(const [route,id,maps,tiled] of [['K7','720',false,false],['K5','513',false,true],['K3','336',true,true],['K3','337',true,false]])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
    const course=new Course(plan.line,dir,tracks),st=course.stations.find(p=>p.stop.code===id)
    const m=new Station(course,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{})
    const faces=[],walls=[],b=m.batch
    for(const part of [b,m.slideA,m.slideB,m.steps])part.add=()=>{}
    b.face=key=>faces.push(key)
    // Patterns of the platform wall never reach from the floor to the ceiling in one short piece.
    b.sweep=(key,a,z,points)=>{if(key.startsWith('wall-')&&z-a<12&&points[0][1]===m.floor&&points.at(-1)[1]===m.y)walls.push(points)}
    m.platform();m.furniture()
    assert.equal(faces.includes(m.labels.map),maps,route)
    assert.equal(walls.length,tiled?2*m.hall.flights.length:0,route)
  }
})

test('the railing moves to the loop when trains stop at the inner tracks',()=>{
  const {plan,tracks}=departure(db,'Kc',0,1),course=new Course(plan.line,1,tracks)
  const st=course.stations.find(p=>p.stop.code==='K112')
  assert.equal(st.siding,'inner')
  const m=new Station(course,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{})
  m.finish={...m.finish,through:'rail'}
  const rails=[],b=m.batch
  for(const part of [b,m.slideA,m.slideB,m.steps])part.add=()=>{}
  b.sweep=(key,a,z,points)=>{if(key==='steel'&&points.every(p=>p[1]>m.floor+1.1&&p[1]<m.floor+1.2))rails.push(points[0][0])}
  m.platformDoors()
  assert.ok(rails.length>40)
  for(const x of rails)assert.ok(x<-m.edge-1||x>m.gap+m.edge+1,'behind the platform')
})

// 청평처럼 두 섬 사이 본선에 서는 역에서 타는 쪽 가장자리에 난간이 서 있었다.
test('trains between two islands never face a railing at the boarding edge',()=>{
  for(const [route,ids] of Object.entries({Kf:['K121','P132','P137'],Kc:['K112','K128','K324'],Kh:['K415','K418'],K4:['444']}))
    for(const id of ids)for(const dir of [1,-1]){
      const {m}=furnish(route,id,dir)
      assert.equal(m.st.siding,'inner',route+id)
      assert.deepEqual(m.aprons.map(p=>p.fence),[0,0],route+id)
    }
})

test('five islands of Line 2 keep one line of columns and Bongcheon paints every third',()=>{
  for(const id of ['219','228','229','230','239'])for(const dir of [1,-1]){
    const {m,posts}=furnish('K2',id,dir)
    assert.equal(m.side,1,id)
    assert.ok(posts.length>10&&posts.every(p=>Math.abs(p.x-m.gap/2)<1e-9),id)
  }
  // City Hall has a wide island with columns near both edges.
  assert.equal(platformFinish('K2','201',1).row,undefined)
  const {m,posts}=furnish('K2','201',1),drum=posts.filter(p=>p.r===.65)
  assert.equal(drum.length,1)
  assert.ok(Math.abs(drum[0].x-m.gap/2)<1e-9)
})

test('Sindorim keeps one line of columns on the loop and a side platform on the branch',()=>{
  for(const dir of [1,-1]){
    const loop=furnish('K2','234',dir),branch=furnish('K2D','234',dir)
    assert.equal(loop.m.side,1)
    assert.ok(loop.posts.length>20&&loop.posts.every(p=>p.key==='post-bond'&&Math.abs(p.x-loop.m.gap/2)<1e-9))
    assert.equal(branch.m.side,-1)
    assert.equal(branch.posts.length,0)
  }
  assert.equal(platformFinish('K2D','234',-1).inlay,'#56585a')
  assert.equal(platformFinish('K2','234',1).inlay,'#2f3033')
})

test('post tiles stay near 0.1 by 0.2 m on every post size',()=>{
  for(const [route,id] of [['K5','527'],['K7','725'],['K3','349'],['K7','729'],['K6','646']]){
    // K3 349 ends at a low ceiling.
    const {shafts}=furnish(route,id,1),post=shafts.find(p=>p.key==='post-tile')
    assert.ok(post,route)
    // Four tiles to a repeat.
    const uv=[...post.shape.getAttribute('uv').array]
    const around=Math.max(...uv.filter((_,i)=>i%2===0))*4,up=Math.max(...uv.filter((_,i)=>i%2))*4
    assert.ok(Math.abs(2*Math.PI*post.r/around-.1)<.004,route)
    assert.ok(Math.abs(post.h/up-.2)<.01,route)
  }
})

test('the columns of wide side platforms go on past the stairs, up to where the wall steps forward',()=>{
  for(const [route,id,least,step] of [['K5M','P554',11,true],['K6','641',11,true],['K5','541',11,true],['K5','523',20,false],['K5','547',20,false]])for(const dir of [1,-1]){
    const {m,posts}=furnish(route,id,dir)
    const near=posts.filter(p=>p.x<m.gap/2).map(p=>p.d).sort((a,b)=>a-b)
    assert.ok(near.length>=least,route+id+' '+near.length)
    if(step)assert.ok(near.at(-1)<16.45,id)
    else assert.ok(near.at(-1)>50,id)
  }
})

test('Korail door studs follow the photographs on every platform edge',()=>{
  // Strip with red studs, strip with yellow doors, yellow pads. Refuge
  // islands used to lose the strip on the edge next to the main track.
  for(const [route,id,strip,red,pads] of [['Kc','K112',4,4,0],['Kc','K121',4,4,0],['Kc','K114',2,0,0],['Kc','K335',0,0,4],['Kf','K121',0,0,4],['Kc','K122',2,2,4],['Kc','K116',2,2,2],['Kc','K320',4,0,4],['Kc','K322',4,0,0],['Kc','K110',0,0,4]])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:seoulNetwork(db)[route].stops.length-1,dir),course=new Course(plan.line,dir,tracks)
    const st=course.stations.find(p=>p.stop.code===id),long=new Set(),studs=new Set(),short=new Set()
    const m=new Station(course,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{})
    m.batch.add=m.batch.quad=()=>{}
    m.batch.sweep=(key,a,z,line)=>{
      const x=((line[0][0]+line.at(-1)[0])/2).toFixed(1)
      if(key==='door-studs')studs.add(x);else if(key==='bumps')(z-a>10?long:short).add(x)
    }
    m.platform();m.platformDoors()
    assert.deepEqual([long.size,studs.size,short.size],[strip,red,pads],[route,id,dir].join('/'))
  }
})

test('open Suin and Gyeonggang platforms have pads at the doors, the Line 4 stretch keeps its line',()=>{
  for(const id of ['K209','K210','K248','K250','K259','K267'])assert.ok(orangePads('Kd',id),id)
  for(const id of ['K211','K247','K251','K258','K269'])assert.ok(!orangePads('Kd',id),id)
  assert.ok(orangePads('Kh','K415'));assert.ok(orangePads('Kg','D19'));assert.ok(!orangePads('Kg','D18'))
  for(const id of ['X101','X102','X103','X105','X106'])assert.equal(platformFinish('Ko',id,1).guide,false,id)
  for(const id of ['K217','K243','K244','K245','K271'])assert.equal(platformFinish('Kd',id,1).guide,false,id)
  assert.ok(!orangePads('K4','K251'))
})

// 중랑·양원·양정·한국항공대 사진에는 승강장 안쪽을 따라가는 노란 줄이 없다.
test('no guiding line runs along the inside of platforms photographed without one',()=>{
  for(const [route,ids] of Object.entries({Kc:['K119','K122','K125','K318'],Kf:['K119']}))for(const id of ids)for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:seoulNetwork(db)[route].stops.length-1,dir),course=new Course(plan.line,dir,tracks)
    const st=course.stations.find(p=>p.stop.code===id),m=new Station(course,{material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
    let long=0
    m.batch.add=m.batch.quad=()=>{}
    m.batch.sweep=(key,a,z)=>{if(key==='ribs'&&z-a>30)long++}
    m.platform()
    assert.equal(long,0,[route,id,dir].join('/'))
  }
})

// 유도블록은 계단에 가까운 문 하나에서 시작해 계단 앞에서 끝난다.
test('ribbed slabs lead from one door of each edge to the head of the stairs',()=>{
  for(const [route,ids] of Object.entries({Kc:['K115','K120','K122','K123','K134','K318','K319','K324','K328'],Kf:['P129','P139'],Kj:['U114','U123']}))
    for(const id of ids)for(const dir of [1,-1]){
      const {plan,tracks}=departure(db,route,dir===1?0:seoulNetwork(db)[route].stops.length-1,dir),course=new Course(plan.line,dir,tracks)
      const st=course.stations.find(p=>p.stop.code===id),ribs=[],cross=[]
      const m=new Station(course,{material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
      m.batch.add=()=>{};m.batch.quad=key=>key==='ribs'&&cross.push(key)
      m.batch.sweep=(key,a,z,line)=>key==='ribs'&&z-a<9&&ribs.push({a,z,x:(line[0][0]+line.at(-1)[0])/2})
      m.platform();m.platformDoors()
      const name=[route,id,dir].join('/')
      assert.ok(cross.length>=2&&cross.length===ribs.length,name)
      for(const r of ribs){
        assert.ok(m.aprons.some(p=>r.x-.15>p.left+1&&r.x+.15<p.right-1),name)
        assert.ok(st.d-r.z>6.9&&st.d-r.z<17&&r.z>r.a,name+' '+(st.d-r.z))
      }
    }
})
