import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import rows from '../src/seoul/concourse.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {Passages} from '../src/scene/passages.ts'
import {Batch} from '../src/scene/geometry.ts'
import {crownOval,crowns,inOval} from '../src/scene/stations/hall-crown.ts'
import {buildHall,buried,exitNumbers,mouthRun,mouthWidth,stationHall} from '../src/scene/concourse.ts'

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
test('halls of Lines 7 and 8 open over the stairs and escalators of the near platform',()=>{
  for(const dir of [1,-1])for(const [route,name] of [['K7','보라매'],['K7','신중동'],['K7','석남'],['K7','신풍'],['K8','잠실'],['K8','암사']]){
    const {hall,m}=visit(route,name,dir)
    assert.ok(hall,name);assert.equal(hall.flights.length,1,name)
    const [{x,width,count}]=hall.flights,[axis,span]=m.stairWell
    assert.ok(Math.abs(hall.y-m.floor-count*.157)<1e-9)
    // The hole stays inside the hall and leaves out no step or belt.
    assert.ok(x-width/2-.11>hall.left,name)
    assert.ok(x-width/2-.11<=Math.max(axis-span/2,m.wall+.02)&&x+width/2>=axis+span/2-1e-9,name)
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
test('colours of halls name real stations once',()=>{
  const seen=new Set(),lines=Object.entries(net)
  for(const {route,ids,...paint} of rows)for(const id of ids){
    assert.ok(lines.some(([k,l])=>k.startsWith(route)&&l.stops.some(s=>s.code===id)),route+'/'+id)
    assert.ok(!seen.has(route+id));seen.add(route+id)
    for(const [k,v] of Object.entries(paint)){
      if(k==='column'){assert.ok(['round','square'].includes(v));continue}
      if(k==='shell'){assert.ok(['tile','panel'].includes(v));continue}
      if(k==='crown'){assert.ok(crowns.includes(v));continue}
      if(k==='pattern'){assert.ok(['cross','grid','check','dash'].includes(v));continue}
      assert.ok(['wall','floor','inlay','post','stripe','ceiling','booth','door','dado','crownColor'].includes(k));if(k!=='booth'||v!=='none')assert.match(v,/^#[0-9a-f]{6}$/)
    }
  }
})
