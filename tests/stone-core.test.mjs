import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {idleEdge,idleOuter,middlePair} from '../src/scene/stations/idle-edge.ts'
import {coreCeiling,coreSpans,stoneCore} from '../src/scene/stations/stone-core.ts'

const course=(route,dir)=>{
  const {plan,tracks}=departure(db,route,dir>0?0:db[route].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const stop=(c,name)=>c.stations.find(s=>s.stop.name===name)

test('the granite block at Chungmuro leaves both aisles and the passages free',()=>{
  for(const dir of [1,-1]){
    const c=course('K3',dir),st=stop(c,'충무로'),gap=gapAt(c,st.d),b=new Batch(c,{has:()=>true})
    const a=st.d-st.half,z=st.d+st.half,f=1.1,stairs=st.d-9.5,solid=[]
    b.face=()=>{}
    b.box=(key,d,x,y,w,h,l)=>{if(y-h/2<f+2)solid.push({lo:x-w/2,hi:x+w/2,a:d-l/2,z:d+l/2})}
    b.sweep=(key,u,v,points)=>{
      const low=points.filter(p=>p[1]<f+2)
      if(low.length)solid.push({lo:Math.min(...low.map(p=>p[0])),hi:Math.max(...low.map(p=>p[0])),a:u,z:v})
      for(const [,y] of points)assert.ok(y<5.21)
    }
    stoneCore(b,{a,z,d:st.d,f,y:5,edge:st.edge,gap,ceiling:0xcccac7,stairs,labels:{map:'map',nameFor:()=>'name'}})
    const spans=coreSpans(a,z,st.d,stairs)
    assert.ok(spans.length===4&&solid.length>50)
    for(const s of solid){
      // At least 3.4 m of clear floor beside each row of doors.
      assert.ok(s.lo-st.edge>3.4&&gap-st.edge-s.hi>3.4,dir+' aisle '+s.lo)
      assert.ok(spans.some(([u,v])=>s.a>u-.2&&s.z<v+.2),dir+' passage '+s.a)
    }
    assert.ok(coreCeiling>3)
  }
})

test('Line 4 trains keep to platforms 2 and 3 of five double islands',()=>{
  for(const dir of [1,-1]){
    const c=course('K4',dir),inner=c.stations.filter(s=>middlePair('K4',s)).map(s=>s.stop.code).sort()
    assert.deepEqual(inner,['444','448','449','453','454'])
    assert.equal(idleOuter('K4',stop(c,'한대앞')),false)
    assert.equal(stop(c,'오이도').siding,'outer')
  }
})

test('trains stop at the inner roads of three stations with an open railing outside',()=>{
  for(const [route,names] of [['K4',['산본','상록수','신길온천']]])for(const dir of [1,-1]){
    const c=course(route,dir)
    for(const name of names){
      const st=stop(c,name),side=sidingAt(c,st.d)
      assert.ok(idleOuter(route,st),route+name)
      assert.equal(st.side,-1)
      assert.ok(side<-10&&gapAt(c,st.d)<5)
      const b=new Batch(c,{has:()=>true}),bars=[]
      b.sweep=b.rod=()=>{}
      b.box=(key,d,x,y,w,h,l)=>bars.push([d-l/2,d+l/2])
      const doors=[-20,-15,-10,-5,0,5,10,15,20].map(d=>st.d+d)
      idleEdge(b,doors,side+st.edge,1,1.1,1.3,st.d-24,st.d+24)
      assert.ok(bars.length>50)
      for(const d of doors)assert.ok(bars.every(([u,v])=>v<=d-.65||u>=d+.65))
    }
  }
})
