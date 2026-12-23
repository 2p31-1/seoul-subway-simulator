import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {ulineTowers} from '../src/scene/uline-towers.ts'
import {onDepotYard,ulineDepot} from '../src/scene/uline-depot.ts'
import {gapAt} from '../src/scene/way.ts'

test('Glass offices past Uijeongbu City Hall keep their ground whichever way the train runs',()=>{
  const seen=[]
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'Kj',dir===1?0:db.Kj.stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.name==='의정부시청')
    const b=new Batch(c,{has:()=>false,material:()=>({})}),at=[]
    b.box=(key,d,x,y,w,h)=>{
      assert.ok(Math.abs(x)-w/2>12,`${x} ${w}`)
      if(h>0)at.push(b.coord(d,x,0))
    }
    // On the right of the journey towards Balgok.
    const p=c.frame(st.d-dir*224),q=()=>at.map(({x,z})=>(x-p.x)*-p.dz*-dir+(z-p.z)*p.dx*-dir)
    ulineTowers(b,st.d-dir*245-150,st.d-dir*245+150)
    assert.ok(at.length>40)
    assert.ok(Math.min(...q())>5,String(Math.min(...q())))
    seen.push([at.reduce((s,p)=>s+p.x,0)/at.length,at.reduce((s,p)=>s+p.z,0)/at.length])
  }
  // The same side of the street in both directions.
  assert.ok(Math.hypot(seen[0][0]-seen[1][0],seen[0][1]-seen[1][1])<12,JSON.stringify(seen))
})

test('The yard before Tapseok keeps clear of both tracks whichever way the train runs',()=>{
  const sides=[]
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'KjD',dir===1?0:db.KjD.stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.name==='차량기지임시승강장')
    const b=new Batch(c,{has:key=>key==='Depot mesh',material:()=>({})}),posts=[]
    b.pole=(key,d,x,y,r,h)=>{if(h>15)posts.push(b.coord(d,x,0))}
    b.box=(key,d,x,y,w,h)=>{
      const gap=gapAt(c,d)
      if(h>0)assert.ok(x<-1.9||x>gap+1.9,`${x}`)
    }
    b.sweep=()=>{}
    const mid=st.d-dir*150
    ulineDepot(b,mid-150,mid+150)
    assert.equal(posts.length,2)
    assert.ok(onDepotYard(c,mid)&&!onDepotYard(c,st.d-dir*300))
    sides.push(posts.sort((p,q)=>p.x-q.x))
  }
  for(const i of [0,1])assert.ok(sides[0][i].distanceTo(sides[1][i])<6,JSON.stringify(sides))
})
