import test from 'node:test'
import assert from 'node:assert/strict'
import {MeshBasicMaterial,Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {outerAxis} from '../src/scene/way.ts'
import {banked,bankReach,drawSindapBank,sindapBank} from '../src/scene/sindap-bank.ts'

const course=(key,dir)=>{
  const {plan,tracks}=departure(db,key,dir>0?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const material=new MeshBasicMaterial(),kit={has:()=>true,material:()=>material}

test('the Sindap bank rises on the right of trains to Yongdu, outside the loading gauge and inside the opening of the ground',()=>{
  for(const dir of [1,-1]){
    const c=course('K2S',dir),bank=sindapBank(c),mid=(bank.a+bank.z)/2
    assert.equal(bank.side*c.layoutSign(mid),dir)
    assert.ok(banked(c,mid,bank.side)&&!banked(c,mid,-bank.side)&&!banked(c,bank.a-1,bank.side))
    assert.equal(bankReach(c,mid,-bank.side),0)
    // Nothing is left of the wider opening where the tunnel starts.
    for(let d=bank.a-64;d<=bank.z+64;d+=4)if(c.tunnel(d))assert.equal(bankReach(c,d,bank.side),0)
    const b=new Batch(c,kit,'bank');drawSindapBank(b,mid-15,mid+15)
    let count=0
    for(const buffer of b.meshes.values())for(let i=0;i<buffer.p.length;i+=3){
      const p=new Vector3().fromArray(buffer.p,i)
      let best
      for(let s=mid-17;s<mid+17;s+=.5){
        const f=c.frame(s),q=Math.hypot(p.x-f.x,p.z-f.z)
        if(!best||q<best.q)best={q,f}
      }
      const x=((p.x-best.f.x)*-best.f.dz+(p.z-best.f.z)*best.f.dx)*c.layoutSign(mid)
      count++;assert.ok((x-outerAxis(c,mid,bank.side))*bank.side>2.3,`${dir}: ${x}`)
    }
    assert.ok(count>200)
    for(const m of [-80,-68,-20,0,20])for(const f of [bank.a-60,bank.z+30])drawSindapBank(b,f+m,f+m+12)
    for(const buffer of b.meshes.values())assert.ok(buffer.p.every(Number.isFinite))
  }
  assert.equal(sindapBank(course('K2',1)),undefined)
})
