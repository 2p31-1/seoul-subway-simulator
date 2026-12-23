import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {platformAccess} from '../src/scene/turnout.ts'
import {gapAt,outerAxis} from '../src/scene/way.ts'
import {postPosition} from '../src/scene/wayside.ts'
import {yeojuMapped,yeojuSide,yeojuYard} from '../src/scene/stations/yeoju-yard.ts'

const course=(code,dir)=>{
  const {plan,tracks}=departure(db,code,dir===1?0:db[code].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const stop=c=>c.stations.find(s=>s.stop.code==='K420')
const siding=(c,t)=>{
  const d=platformAccess(c,stop(c))+c.dir*t,side=-c.dir,p=c.frame(d)
  const q=((side<0?0:gapAt(c,d))+side*yeojuSide(c,d,side))*c.layoutSign(d)
  return [p.x-p.dz*q,p.z+p.dx*q]
}

test('the siding at Yeoju lies on the northern side in both directions',()=>{
  const up=course('Kh',1),down=course('Kh',-1)
  // Beyond the platform the simulator closes the two roads up sooner.
  for(const [t,room] of [[-250,9],[-150,9],[-40,3]]){
    const a=siding(up,t),b=siding(down,t)
    assert.ok(Math.hypot(a[0]-b[0],a[1]-b[1])<room,`${t}: ${a} ${b}`)
  }
  for(const c of [up,down]){
    const st=stop(c),side=-c.dir
    assert.equal(yeojuSide(c,st.d,-side),0)
    assert.ok(yeojuSide(c,st.d,side)>4)
    // The verge and the masts keep outside the extra track.
    assert.ok(Math.abs(outerAxis(c,st.d,side)-(side<0?0:gapAt(c,st.d)))>4)
    assert.equal(yeojuSide(c,st.d-c.dir*900,side),0)
  }
  const kd=course('Kd',1)
  assert.equal(yeojuSide(kd,kd.stations[3].d,-1),0)
})

test('the mapped copy of the siding is dropped, the outer track stays',()=>{
  const c=course('Kh',1),st=stop(c),p=c.frame(st.d)
  const at=q=>[p.x-p.dz*q,p.z+p.dx*q]
  assert.ok(yeojuMapped(c,...at(-3.3)))
  assert.ok(!yeojuMapped(c,...at(-14)))
  assert.ok(!yeojuMapped(c,...at(13)))
})

test('trains from Yeoju do not see a second copy of the northern roads',()=>{
  const up=course('Kh',1),down=course('Kh',-1)
  for(const t of [-180,-120,-40]){
    const d=platformAccess(up,stop(up))+t,p=up.frame(d)
    for(const [q,drop] of [[-.2,true],[-3.8,true],[-14.4,false]]){
      const x=p.x-p.dz*q,z=p.z+p.dx*q
      assert.equal(yeojuMapped(down,x,z),drop,`${t} ${q}`)
    }
  }
})

test('the siding is drawn clear of the platform road',()=>{
  const c=course('Kh',1),st=stop(c),shapes=[]
  const b=new Batch(c,{tile:{},has:()=>true,material:()=>new T.MeshBasicMaterial(),keep:x=>x,set(){}})
  const sweep=b.sweep.bind(b)
  b.sweep=(key,a,z,points,...rest)=>{
    const shift=rest[3]
    for(let d=Math.max(a,st.d-200);d<=z;d+=20)shapes.push([key,Math.max(...points.map(([x])=>x))*(rest[6]?.(d)??1)+shift(d)])
    return sweep(key,a,z,points,...rest)
  }
  yeojuYard(b,st.d-200,st.d)
  assert.ok(shapes.length>20)
  for(const [key,x] of shapes)assert.ok(x< -1.9,`${key} ${x}`)
})

test('kilometre and curve signs stand clear of the siding',()=>{
  for(const dir of [1,-1]){
    const c=course('Kh',dir),mid=platformAccess(c,stop(c))
    let placed=0
    for(let t=-400;t<=450;t+=5){
      const d=mid+dir*t,w=yeojuSide(c,d,-dir)
      if(d<0||d>c.length||w<=0)continue
      const road=dir>0?-w:gapAt(c,d)+w,x=postPosition(c,d,false,.345,2.12)
      if(x===undefined)continue
      placed++
      assert.ok(Math.abs(x-road)>1.9,`${dir} ${t}: ${x} ${road}`)
    }
    assert.ok(placed>10,`${dir}: ${placed}`)
  }
})
