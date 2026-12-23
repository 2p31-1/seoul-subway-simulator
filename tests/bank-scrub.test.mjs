import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt} from '../src/scene/way.ts'
import {bankScrub,cutBanks} from '../src/scene/stations/bank-scrub.ts'

for(const dir of [1,-1])test('scrub and cut slopes on the Gyeonggang Line leave both tracks clear, direction '+dir,()=>{
  const {plan,tracks}=departure(db,'Kh',dir>0?0:db.Kh.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks)
  let bushes=0,faces=0
  for(const cut of cutBanks(c)){
    assert.ok(cut.z-cut.a>60&&!c.tunnel(cut.a)&&!c.tunnel(cut.z))
    const outer=d=>cut.side<0?0:gapAt(c,d)
    const reach=(v,d0)=>{
      let d=d0
      for(let i=0;i<4;i++){const p=c.frame(d);d+=(v.x-p.x)*p.dx+(v.z-p.z)*p.dz}
      const p=c.frame(d)
      return (((v.z-p.z)*p.dx-(v.x-p.x)*p.dz)*c.layoutSign(d)-outer(d))*cut.side
    }
    const b=new Batch(c,{tile:{},has:()=>true,material:()=>new T.MeshBasicMaterial(),keep:x=>x,set(){}})
    const mid=(cut.a+cut.z)/2,quad=b.quad.bind(b),add=b.add.bind(b)
    b.quad=(key,...q)=>{faces++;for(const v of q.slice(0,4))assert.ok(reach(v,mid)>4.6);return quad(key,...q)}
    b.add=(shape,key,m,...rest)=>{
      if(key==='Seoul foliage'){
        bushes++
        const at=new T.Vector3().setFromMatrixPosition(m),e=m.elements
        assert.ok(reach(at,mid)-Math.hypot(e[0],e[2])*.52>2.1)
      }
      return add(shape,key,m,...rest)
    }
    bankScrub(b,cut.a,cut.z,cut.side,outer)
  }
  assert.ok(faces>200&&bushes>150,faces+' '+bushes)
})
test('every bush stands on the same spot in both directions',()=>{
  const spots=[1,-1].map(dir=>{
    const {plan,tracks}=departure(db,'Kh',dir>0?0:db.Kh.stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code==='K417'),out=[]
    const b=new Batch(c,{tile:{},has:()=>true,material:()=>new T.MeshBasicMaterial(),keep:x=>x,set(){}})
    b.add=(shape,key,m)=>{if(key==='Seoul foliage'){const v=new T.Vector3().setFromMatrixPosition(m);out.push([v.x,v.z])}}
    b.quad=()=>{}
    const d=st.d+dir*2700
    for(const side of [-1,1])bankScrub(b,d-150,d+150,side,q=>side<0?0:gapAt(c,q))
    return out
  })
  assert.ok(spots[0].length>60)
  // The two directions still follow separate centre lines that drift apart a little.
  let same=0
  for(const [x,z] of spots[0])if(spots[1].some(([u,v])=>Math.hypot(u-x,v-z)<3))same++
  assert.ok(same>spots[0].length*.95,same+'/'+spots[0].length+' '+spots[1].length)
})
test('other lines keep their own verge planting',()=>{
  const {plan,tracks}=departure(db,'Kd',0,1),c=new Course(plan.line,1,tracks)
  assert.equal(cutBanks(c).length,0)
})
