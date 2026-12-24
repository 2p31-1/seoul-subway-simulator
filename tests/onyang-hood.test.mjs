import test from 'node:test'
import assert from 'node:assert/strict'
import {MeshBasicMaterial,Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt} from '../src/scene/way.ts'
import {drawOnyangHood,onyangHood,onyangSupport} from '../src/scene/onyang-hood.ts'

const course=(key,name,dir)=>{
  const {plan,tracks}=departure(db,key,db[key].stops.findIndex(([,n])=>n===name),dir)
  return new Course(plan.line,dir,tracks)
}
const material=new MeshBasicMaterial(),kit={has:()=>true,material:()=>material}

test('the roof before Onyangoncheon is closed on one side of the world, open on the other and clear of both trains',()=>{
  const walls=[]
  for(const dir of [1,-1]){
    const c=course('K1S',dir>0?'천안':'신창',dir),hood=onyangHood(c),d=(hood.a+hood.z)/2
    assert.ok(hood.z-hood.a>250&&hood.z-hood.a<400,String(hood.z-hood.a))
    assert.equal(c.tunnel(d),false)
    const b=new Batch(c,kit,'hood')
    drawOnyangHood(b,d-20,d+20)
    const gap=gapAt(c,d),reach=c.line.train.width/2+.4,high=c.line.train.height+1
    let count=0
    for(const [,buffer] of b.meshes)for(let i=0;i<buffer.p.length;i+=3){
      const p=new Vector3().fromArray(buffer.p,i)
      let best
      for(let s=d-21;s<d+21;s+=.5){
        const f=c.frame(s),q=Math.hypot(p.x-f.x,p.z-f.z)
        if(!best||q<best.q)best={q,f}
      }
      const x=((p.x-best.f.x)*-best.f.dz+(p.z-best.f.z)*best.f.dx)*c.layoutSign(d),y=p.y-best.f.y
      count++
      if(y<high&&y>.3)assert.ok(x<Math.min(0,gap)-reach||x>Math.max(0,gap)+reach,`${dir}: ${x} ${y}`)
    }
    assert.ok(count>100)
    walls.push(b.coord(d,gap/2+hood.closed*(gap/2+2.95),0))
    assert.equal(onyangSupport(new Batch(c,kit,'wires'),d),true)
    assert.equal(onyangSupport(new Batch(c,kit,'wires'),hood.a-5),false)
  }
  const apart=Math.hypot(walls[0].x-walls[1].x,walls[0].z-walls[1].z)
  assert.ok(apart<3,`closed sides ${apart} m apart`)
  assert.equal(onyangHood(course('K1','인천',1)),undefined)
})
