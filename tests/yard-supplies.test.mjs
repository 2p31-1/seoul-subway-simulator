import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {concreteTie} from '../src/scene/ballast.ts'
import {origin,span} from '../src/scene/catenary.ts'
import {hanLayout,hanSiding,onHan} from '../src/scene/han.ts'
import {yardSupplies} from '../src/scene/yard-supplies.ts'

const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))

function collect(course,step){
  const n=course.track.han.noryangjin
  const b=new Batch(course,{has:()=>false,set:()=>{}})
  const sections=[],stock=[]
  b.place=(shape,key,d,x,y,w,h,l)=>{
    const kind=shape===concreteTie?'ties':shape.type==='ExtrudeGeometry'?'rails':key
    sections.push({kind,d,x,w,l})
  }
  b.add=(shape,key,matrix)=>stock.push(matrix.elements.slice())
  for(let d=n-650;d<n+650;d+=step)yardSupplies(b,d,Math.min(n+650,d+step))
  return {sections,stock}
}

const routes=[]
for(const [line,type] of [['K1','일반'],['K1','급행'],['K1S','서울 급행']])for(const dir of [1,-1]){
  const run=runs.find(r=>r[2]===line&&r[1]===type&&r[3]===dir&&r[4].some(x=>x[0]===38))
  const {tracks,plan}=departure(db,line,run[4][0][0],dir,{run,at:0,runs:[],day:0})
  routes.push({type,dir,c:new Course(plan.line,dir,tracks)})
}

// The layout approximation is not identical to the six independently
// mapped paths. Intersect each one with this train's normal section.
function mappedOffsets(c,d){
  const p=c.frame(d)
  return routes.map(({c:other})=>{
    let s=other.track.han.noryangjin+other.dir*(d-c.track.han.noryangjin)*c.dir
    for(let j=0;j<4;j++){
      const q=other.frame(s)
      s-=((q.x-p.x)*p.dx+(q.z-p.z)*p.dz)/(p.dx*q.dx+p.dz*q.dz)
    }
    const q=other.frame(s)
    return (q.z-p.z)*p.dx-(q.x-p.x)*p.dz
  })
}

for(const {type,dir,c} of routes){
  test(type+' '+dir+' has one owner per stack and clear space around rails and portals',()=>{
    const {sections,stock}=collect(c,1300)
    const streamed=collect(c,60)
    assert.deepEqual(streamed.stock,stock)
    assert.deepEqual(streamed.sections.sort((a,b)=>a.d-b.d),sections.sort((a,b)=>a.d-b.d))
    for(const kind of ['rails','ties','blade'])assert.ok(sections.some(s=>s.kind===kind))
    for(const {d,x,w,l} of sections){
      assert.ok(Math.abs(d-origin-span*Math.round((d-origin)/span))>l/2+.6)
      for(const u of [d-l/2,d,d+l/2]){
        assert.ok(!onHan(c,u)&&(u-c.track.han.noryangjin)*dir< -150)
        for(const p of [...hanLayout(c,u).positions,...hanSiding(c,u),...mappedOffsets(c,u)])
          assert.ok(Math.abs(p-x)>w/2+2.7)
      }
    }
    assert.ok(stock.length>0)
    for(const m of stock){
      const dx=m[12]+3233,dz=m[14]-5751
      const n=-.99145*dx+.13045*dz,w=-.13045*dx-.99145*dz
      const halfWidth=Math.abs(.13045*m[0]+.99145*m[2])/2+Math.abs(.13045*m[8]+.99145*m[10])/2
      assert.ok(n> -230&&n< -120&&w-halfWidth>39&&w+halfWidth<55)
    }
  })
}

test('no replacement stock on other lines or across the Han truss',()=>{
  const b={course:{dir:1,track:{}}}
  yardSupplies(b,0,60)
  b.course.track.han={noryangjin:2200}
  yardSupplies(b,1100,1160)
})
