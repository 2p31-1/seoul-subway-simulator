import {test} from 'node:test'
import {switches} from '../src/scene/turnout.ts'
import {waysidePlan} from '../src/scene/waysidePlan.ts'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {gapAt,sideRoads,sidingAt} from '../src/scene/way.ts'
import {platformExits} from '../src/scene/platform-access.ts'

const courses=new Map()
function course(route,dir){
  const key=route+dir
  if(!courses.has(key)){
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
    courses.set(key,new Course(plan.line,dir,tracks))
  }
  return courses.get(key)
}
const near=(a,b)=>assert.ok(Math.abs(a-b)<.02,a+' '+b)
function build(route,id,dir){
  const c=course(route,dir),st=c.stations.find(p=>p.stop.code===id)
  const m=new Station(c,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{})
  for(const part of [m.batch,m.slideA,m.slideB,m.steps])part.add=()=>{}
  m.platform()
  return {c,st,m}
}

test('stations with a middle road have an island on either side of it',()=>{
  for(const [route,id] of [['K5','510'],['K5M','510'],['K5','553'],['K6','642'],['K6','647'],['K7','711'],['K7','729'],['K7','750']])for(const dir of [1,-1]){
    const {c,st,m}=build(route,id,dir),mid=sidingAt(c,st.d)
    assert.equal(st.siding,'middle',route+id);assert.equal(st.side,1)
    near(gapAt(c,st.d),2*mid)
    const [p,q]=m.aprons
    // Each of the four platform edges is the same distance from its road.
    for(const x of [p.left,mid-p.right,q.left-mid,2*mid-q.right])near(x,st.edge)
    // Clear of the platforms the middle road runs into both others.
    for(const s of [-1,1]){
      const d=st.d+s*(st.half+165),[a,b]=sideRoads(c,d)
      near(a,0);near(b,gapAt(c,d));near(gapAt(c,d),3.86)
    }
  }
})

test('Gangdong, Saejeol and Suseo pair an island with a platform against the wall',()=>{
  for(const [route,id,dir,kind,side] of [
    ['K5','548',1,undefined,-1],['K5M','548',1,undefined,-1],['K5','548',-1,'behind',-1],['K5M','548',-1,'beside',1],
    ['K7','748',1,undefined,-1],['K7','748',-1,'behind',-1],['K6','616',1,'beside',1],['K6','616',-1,undefined,-1],
    ['K3','349',1,undefined,-1],['K3','349',-1,'behind',-1]]){
    const {c,st,m}=build(route,id,dir),label=route+id+dir
    assert.equal(st.siding,kind,label);assert.equal(st.side,side,label)
    if(!kind){assert.deepEqual(m.aprons.map(p=>p.fence),[-1,1],label);continue}
    assert.deepEqual(m.aprons.map(p=>p.fence),[0,1],label)
    const roads=[0,gapAt(c,st.d),...sideRoads(c,st.d)]
    assert.equal(roads.length,3)
    for(const {left,right} of m.aprons)for(const x of roads)
      assert.ok(x<left-st.edge+.02||x>right+st.edge-.02,label)
  }
})

test('Sinnae ends Line 6 with one road and one platform inside a hall',()=>{
  for(const dir of [1,-1]){
    const {c,st,m}=build('K6','648',dir),v=-dir
    assert.equal(st.layout,'stacked');assert.equal(st.platform,'1');assert.equal(st.side,-dir)
    for(const t of [-85,0,85,110])assert.ok(gapAt(c,st.d+t*v)===0)
    near(gapAt(c,st.d+250*v),3.86);near(gapAt(c,st.d+900*v),3.86)
    assert.equal(m.aprons.length,1)
    const [p]=m.aprons
    near(p.right-p.left,4.4);assert.equal(Math.sign(p.left+p.right),st.side)
    // Wall, piers and seats stay clear of the doors and of the train.
    const parts=[];m.batch.box=(key,d,x,y,w,h)=>{parts.push({key,d,x,y,w,h})}
    m.batch.face=()=>{};m.batch.sweep=()=>{};m.batch.pole=()=>{}
    m.canopy()
    assert.ok(parts.length>200)
    for(const q of parts){
      const x=q.x*st.side
      if(q.y+q.h/2<m.floor+.2||q.y-q.h/2>m.floor+2.6||Math.abs(q.d-st.d)>84.8)continue
      assert.ok(x-q.w/2>st.edge+1.5,q.key+' '+x)
    }
  }
})

test('riders at Sinnae leave on the level through the wide end of the hall',()=>{
  for(const dir of [1,-1]){
    const c=course('K6',dir),st=c.stations.find(p=>p.stop.code==='648')
    const {m}=build('K6','648',dir)
    m.canopy();m.batch.registerExits(st,m.gap,m.aprons)
    const paths=platformExits(c,st)
    assert.equal(paths.length,1)
    assert.ok(Math.abs(paths[0].endX)>st.edge+st.width+3&&paths[0].y===paths[0].endY)
  }
})

test('Uncheon has one platform on the single road between Munsan and Imjingang',()=>{
  for(const dir of [1,-1]){
    const {c,st,m}=build('KcN','K336',dir)
    assert.equal(st.layout,'stacked');assert.equal(st.platform,'1');assert.equal(st.side,dir)
    for(const t of [-900,-234,-85,0,85,234,900])assert.equal(gapAt(c,st.d+t),0)
    const [a,z]=c.track.sections[0].single
    assert.ok(c.track.sections.every(s=>s.single===c.track.sections[0].single))
    assert.ok(gapAt(c,a-130)>4&&gapAt(c,z+130)>4)
    assert.equal(m.aprons.length,1)
    const [p]=m.aprons
    near(p.right-p.left,5.8);assert.equal(Math.sign(p.left+p.right),dir);assert.equal(p.fence,dir)
    // Only the two loops have a turnout, one at each end of the road.
    const toes=[]
    switches({course:c,frame:d=>c.frame(d),coord:(...q)=>q,rod(){},pole(){},quad(){},sweep(){},
      box:(key,d,x,y,w,h,l)=>{if(key==='cement'&&l===1.38)toes.push(d)}},a-1,z+1,d=>gapAt(c,d),()=>0)
    assert.equal(toes.length,2)
    // Home signals stand before the platform in both directions.
    const homes=waysidePlan(c).filter(s=>s.kind==='signal').map(s=>s.signal).filter(s=>s.station===st.index&&Math.abs(s.d-st.d)<400)
    for(const h of homes)if(h.role!=='departure')assert.ok(Math.abs(h.d-st.d)>85,h.role+' '+(h.d-st.d))
    assert.ok(homes.some(h=>h.reverse)&&homes.some(h=>!h.reverse))
  }
})
