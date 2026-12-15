import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {gapAt} from '../src/scene/way.ts'
import {spacing} from '../src/seoul/track-spacing.ts'

const height=(c,d)=>(c.line.train.gauge+.067)*Math.sin(c.frame(d).roll)

for(const dir of [1,-1]){
  const {plan,tracks}=departure(db,'K1',0,dir)
  const c=new Course(plan.line,dir,tracks)
  const at=name=>c.stations.find(s=>s.stop.name===name).d
  test('Line 1 raises the outer rail through successive bends '+dir,()=>{
    for(let d=14;d<c.length-14;d+=2){
      const turn=c.frame(d+14).yaw-c.frame(d-14).yaw
      assert.ok(turn*height(c,d)>=-1e-9,'cant at '+d)
    }
  })
  test('Gwanghwamun approaches the published R140 and raises the outside rail '+dir,()=>{
    const a=at('종각'),b=at('시청')
    let peak=0,d=0
    for(let x=Math.min(a,b);x<Math.max(a,b);x+=2){
      const curvature=c.curvature(x)*dir
      if(curvature>peak){peak=curvature;d=x}
    }
    assert.ok(1/peak>=134&&1/peak<=146)
    assert.ok(height(c,d)*dir>.1)
  })
  test('Gyeongin local roads include the two express offsets just once '+dir,()=>{
    // Median of both directions sampled from the bundled OSM alignments.
    for(const [from,to,metres] of [['오류동','온수',12.84],['부천','중동',12.96]]){
      const d=(at(from)+at(to))/2
      assert.ok(Math.abs(gapAt(c,d)-metres)<.03)
      assert.ok(Math.abs(gapAt(c,d)-spacing(c,d)-8.3)<1e-6)
    }
  })
}

// An asymmetric reverse curve crosses the ±π yaw seam. Reverse the exact
// same centreline so any direction bias is independent of map discrepancies.
function reverseCurve(){
  const length=1400,path=[[0,0,0]]
  let angle=3
  for(let d=2;d<=length;d+=2){
    const [x,z]=path.at(-1)
    angle+=d<350||d>960?0:d<660?2/260:-2/155
    path.push([x-2*Math.sin(angle),z-2*Math.cos(angle),d])
  }
  const line={code:'K5',max:80,train:{length:20,count:6,width:3.1,gauge:1.435},stops:[{name:'A'},{name:'B'}]}
  const tracks={K5:[1,-1].map(dir=>({
    path:dir===1?path:path.toReversed().map(([x,z,d])=>[x,z,length-d]),
    stops:(dir===1?[0,1]:[1,0]).map((i,j)=>({i,d:j*length,side:-1,span:i?152:130})),
    profile:[[0,0,80],[length,0,80]],zones:[[0,1,80]],sections:[{metres:4.9}]
  }))}
  return [new Course(line,1,tracks),new Course(line,-1,tracks)]
}

test('Cant transitions and unequal platform approaches are reversible',()=>{
  const [f,r]=reverseCurve()
  let previous=0
  for(let d=0;d<=f.length;d+=2){
    const h=height(f,d),back=f.length-d
    assert.ok(Math.abs(h+height(r,back))<1e-6,'cant at '+d)
    assert.ok(h*f.curvature(d)>=-1e-10,'outside at '+d)
    assert.ok(Math.abs(previous-h)<=.002501,'runoff at '+d)
    assert.ok(Math.abs(spacing(f,d)-spacing(r,back))<1e-6,'spacing at '+d)
    previous=h
  }
  assert.ok(height(f,530)>.1&&height(f,820)<-.1)
})
