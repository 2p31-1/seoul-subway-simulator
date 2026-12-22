import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {gapAt,sideRoads,sidingAt} from '../src/scene/way.ts'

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
  const m=new Station(c,{material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{})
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

test('Gangdong and Saejeol pair an island with a platform against the wall',()=>{
  for(const [route,id,dir,kind,side] of [
    ['K5','548',1,undefined,-1],['K5M','548',1,undefined,-1],['K5','548',-1,'behind',-1],['K5M','548',-1,'beside',1],
    ['K7','748',1,undefined,-1],['K7','748',-1,'behind',-1],['K6','616',1,'beside',1],['K6','616',-1,undefined,-1]]){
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
