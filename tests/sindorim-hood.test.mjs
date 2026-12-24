import test from 'node:test'
import assert from 'node:assert/strict'
import {MeshBasicMaterial,Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt} from '../src/scene/way.ts'
import {drawSindorimHood,sindorimHood} from '../src/scene/sindorim-hood.ts'

const course=(key,name,dir)=>{
  const start=db[key].stops.findIndex(([,n])=>n===name)
  const {plan,tracks}=departure(db,key,start,dir)
  return new Course(plan.line,dir,tracks)
}
const material=new MeshBasicMaterial(),kit={has:()=>true,material:()=>material}

test('the Sindorim lattice covers only the Daerim-bound track, outside the portal, and clears both trains',()=>{
  for(const dir of [1,-1]){
    const c=course('K2',dir>0?'대림':'신도림',dir),hood=sindorimHood(c)
    assert.ok(hood.z-hood.a>200&&hood.z-hood.a<270)
    const inner=dir>0?hood.z:hood.a
    assert.equal(c.tunnel(inner+dir*15),true)
    assert.equal(c.tunnel(inner-dir*15),false)
    const b=new Batch(c,kit,'hood'),d=hood.a+22.5
    drawSindorimHood(b,d-15,d+15)
    const gap=gapAt(c,d),reach=c.line.train.width/2+.4,high=c.line.train.height+1
    let count=0,far=0
    for(const buffer of b.meshes.values())for(let i=0;i<buffer.p.length;i+=3){
      const p=new Vector3().fromArray(buffer.p,i)
      let best
      for(let s=d-16;s<d+16;s+=.5){
        const f=c.frame(s),q=Math.hypot(p.x-f.x,p.z-f.z)
        if(!best||q<best.q)best={q,f}
      }
      const x=((p.x-best.f.x)*-best.f.dz+(p.z-best.f.z)*best.f.dx)*c.layoutSign(d),y=p.y-best.f.y
      count++;if((x-gap/2)*hood.side<0)far++
      if(y<high)assert.ok(x<-reach||x>gap+reach,`${dir}: ${x} ${y}`)
    }
    assert.ok(count>100&&far<count*.3)
  }
  assert.equal(sindorimHood(course('K3','고속터미널',1)),undefined)
})
