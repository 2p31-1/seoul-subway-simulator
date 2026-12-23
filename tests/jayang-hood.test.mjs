import test from 'node:test'
import assert from 'node:assert/strict'
import {MeshBasicMaterial,Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt} from '../src/scene/way.ts'
import {drawJayangHood,hoodSupport,jayangHood} from '../src/scene/jayang-hood.ts'

const course=(key,name,dir)=>{
  const start=db[key].stops.findIndex(([,n])=>n===name)
  const {plan,tracks}=departure(db,key,start,dir)
  return new Course(plan.line,dir,tracks)
}
const material=new MeshBasicMaterial(),kit={has:()=>true,material:()=>material}

test('the Jayang hood joins the tunnel to the platforms, clears both trains and stays under the road',()=>{
  for(const dir of [1,-1]){
    const c=course('K7','어린이대공원',1),k=dir>0?c:course('K7','청담',-1),hood=jayangHood(k)
    const st=k.stations.find(s=>s.stop.code==='728')
    assert.ok(hood.z-hood.a>600&&hood.z-hood.a<900,String(hood.z-hood.a))
    const mouth=dir>0?hood.a:hood.z,end=dir>0?hood.z:hood.a
    assert.equal(k.tunnel(mouth-dir*20),true)
    assert.equal(k.tunnel(mouth+dir*20),false)
    assert.ok(Math.abs(Math.abs(end-st.d)-st.half)<1)
    const b=new Batch(k,kit,'hood'),d=(hood.a+hood.z)/2
    drawJayangHood(b,d-15,d+15)
    const gap=gapAt(k,d),reach=k.line.train.width/2+.4,high=k.line.train.height+1
    let count=0,panes=0
    for(const [key,buffer] of b.meshes)for(let i=0;i<buffer.p.length;i+=3){
      const p=new Vector3().fromArray(buffer.p,i)
      let best
      for(let s=d-16;s<d+16;s+=.5){
        const f=k.frame(s),q=Math.hypot(p.x-f.x,p.z-f.z)
        if(!best||q<best.q)best={q,f}
      }
      const x=((p.x-best.f.x)*-best.f.dz+(p.z-best.f.z)*best.f.dx)*k.layoutSign(d),y=p.y-best.f.y
      count++
      if(/glass/i.test(key)){panes++;assert.ok(y>2.3,`pane ${y}`)}
      assert.ok(y<7.3,`${y}`)
      if(y<high)assert.ok(x<-reach||x>gap+reach,`${dir}: ${x} ${y}`)
    }
    assert.ok(count>100&&panes>20)
    assert.equal(hoodSupport(new Batch(k,kit,'wires'),d),true)
    assert.equal(hoodSupport(new Batch(k,kit,'wires'),mouth-dir*30),false)
  }
  assert.equal(jayangHood(course('K2','합정',1)),undefined)
})
