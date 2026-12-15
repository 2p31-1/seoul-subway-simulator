import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {spans} from '../src/scene/bridges.ts'
import {gapAt,trackSection} from '../src/scene/way.ts'
import {yeongjongBridge,yeongjongSpan} from '../src/scene/yeongjong.ts'

const kit={has:()=>true,material:key=>({name:key}),ownSign:()=>{}}
function airport(dir){
  const {plan,tracks}=departure(db,'Ke',dir>0?0:db.Ke.stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const close=(a,b)=>Math.abs(a-b)<.001
test('Yeongjong matches the sea crossing and has 49 pier and abutment positions',()=>{
  for(const dir of [1,-1]){
    const c=airport(dir),span=yeongjongSpan(c)
    const {a,b,start}=span,at=t=>start+dir*t
    assert.ok(close(b-a,4420))
    assert.ok(spans(c).some(s=>close(a,s.a)&&close(b,s.b)))
    assert.equal(c.tunnel(at(0)),false)
    assert.equal(c.tunnel(at(4420)),false)
    const batch=new Batch(c,kit),piers=new Map(),towers=new Set()
    batch.add=(_,key,m)=>{
      assert.ok(m.elements.every(Number.isFinite)&&m.determinant()>0,key)
    }
    const box=batch.box.bind(batch)
    batch.box=(key,d,x,y,w,h,l,color)=>{
      const t=Math.round((d-start)*dir)
      if(key==='red')towers.add(t)
      if((key==='column'||key==='cement')&&y-h/2<=-c.frame(d).y+.01){
        piers.set(t,(piers.get(t)??0)+1)
      }
      if(y+h/2>.25&&y-h/2<4.35){
        const clearance=Math.min(Math.abs(x),Math.abs(x-gapAt(c,d)))-w/2
        assert.ok(clearance>c.line.train.width/2,`${dir} ${t}: ${key} blocks railway`)
      }
      box(key,d,x,y,w,h,l,color)
    }
    // Stream boundaries on a tower and on the ramp crossing must not
    // duplicate columns or leave an opening in the deck.
    const cuts=[0,480,2105,2300,2405,3280,4000,4420].map(at).sort((x,y)=>x-y)
    for(let i=1;i<cuts.length;i++)yeongjongBridge(batch,cuts[i-1],cuts[i],span)
    assert.equal(piers.size,49)
    assert.deepEqual([...towers].sort(),[2105,2405])
    for(const t of [2105,2405])assert.equal(piers.get(t),1)
    assert.ok(![...piers.keys()].some(t=>t>2105&&t<2405))
    assert.ok(c.frame(at(2255)).y>=38)
  }
})

test('Lower roads flank the tracks, then the north ramp crosses above the railway on the island',()=>{
  for(const dir of [1,-1]){
    const c=airport(dir),span=yeongjongSpan(c)
    const roadsAt=t=>{
      const d=span.start+dir*t
      const section=trackSection(c,kit,d-17,d+17)
      const road=[]
      for(const mesh of section.group.children){
        if(!mesh.isInstancedMesh||mesh.material.name!=='base')continue
        const arr=mesh.instanceMatrix.array
        for(let i=0;i<mesh.count;i++){
          const m=arr.subarray(i*16,(i+1)*16)
          if(!close(Math.hypot(m[0],m[1],m[2]),10.23))continue
          const f=c.frame(d)
          const q=dir*((m[14]-f.z)*f.dx-(m[12]-f.x)*f.dz-gapAt(c,d)/2)
          road.push([q,m[13]-f.y])
        }
      }
      assert.ok(road.length>=4)
      return road
    }
    const straight=roadsAt(2255)
    for(const s of [-1,1])assert.ok(straight.some(([q,y])=>close(q*s,11.2)&&Math.abs(y)<.25))
    const crossing=roadsAt(4000)
    assert.ok(crossing.some(([q,y])=>Math.abs(q)<1&&y>8))
    assert.ok(crossing.some(([q])=>q< -60))
    assert.ok(roadsAt(4350).every(([q])=>q< -25))
  }
})
