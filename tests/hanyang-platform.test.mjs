import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {openStation,belowConcourse} from '../src/scene/openStation.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {vergeLand} from '../src/scene/verge.ts'

for(const key of ['K4','Kd'])for(const dir of [1,-1]){
  test(key+' HanDaeAp '+dir+' connects both islands overhead on a continuous bank',()=>{
    const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks)
    const st=c.stations.find(s=>s.stop.name==='한대앞')
    assert.equal(belowConcourse(st),false)
    const {d,edge}=st,gap=gapAt(c,d),inner=sidingAt(c,d)
    // Line 4 uses the middle pair, so the outer roads lie beyond its own.
    const base=Math.min(0,inner),near=Math.max(0,inner)
    assert.equal(base<0,key==='K4')
    const aprons=[{left:base+edge,right:near-edge,fence:0},{left:gap-near+edge,right:gap-base-edge,fence:0}]
    const b=new Batch(c,{has:()=>true}),boxes=[],banks=[]
    vergeLand.set(c,{ground:()=>c.frame(d).y-13})
    b.add=()=>{}
    b.box=(key,d,x,y,w,h,l)=>boxes.push({key,d,x,y,w,h,l})
    b.sweep=(key,a,z,points,color,tile,step,axis,light,banked,width,roll,foot)=>{
      if(key==='rail-bank')banks.push({a,z,axis,points,foot})
    }
    openStation(b,st,aprons,{korail:true,ads:[],nameFor:()=>''},c.line.train.floor-.026,inner,()=>{})
    assert.equal(banks.length,2)
    for(const {a,z,axis,points,foot} of banks){
      assert.equal(a,d-st.half)
      assert.equal(z,d+st.half)
      assert.ok(axis(d)<base-6.4||axis(d)>gap-base+6.4)
      const [x,y]=points.reduce((p,q)=>p[1]<q[1]?p:q)
      assert.ok(foot(d,x,y)<-13)
    }
    const crossing=boxes.find(b=>b.key==='cement'&&b.d===d&&b.w>gap&&b.y>6)
    assert.ok(crossing)
    assert.ok(crossing.y-crossing.h/2>=6.6)
    for(const apron of aprons){
      const center=(apron.left+apron.right)/2
      assert.ok(boxes.some(b=>b.key==='cement'&&Math.abs(b.x-center)<.01&&
        b.w>2&&b.l<.5&&Math.abs(b.y+b.h/2-7.62)<.001))
    }
    const posts=boxes.filter(b=>b.key==='cement'&&b.y-b.h/2<-12&&b.h>10)
    assert.ok(posts.length>=6)
    for(const p of posts){
      assert.ok(p.y-p.h/2<-13)
      for(const rail of [base-4.05,base,near,gap-near,gap-base,gap-base+4.05])assert.ok(Math.abs(p.x-rail)-p.w/2>1.65)
    }
    const bridge=boxes.find(b=>b.key==='cement'&&b.w>30&&b.h===.72)
    assert.ok(bridge)
    const end=b.coord(bridge.d,bridge.x+dir*bridge.w/2,0)
    const east=(end.x+10994.8)*.787-(end.z-28443.85)*.617
    assert.ok(Math.abs(east-71.6)<.25)
  })
}
