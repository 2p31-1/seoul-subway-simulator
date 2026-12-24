import test from 'node:test'
import assert from 'node:assert/strict'
import {flightWallKeys,flightWalls,span} from '../src/scene/stations/line34-flights.ts'

const way={l:2,r:4.8,z:100,end:104.7,top:-1+10*.163+2.48},y=-1
const draw=(id,ways=[way])=>{
  const out=[],push=(...p)=>out.push(p)
  const b={
    coord:(d,x,h)=>({d,x,h}),
    sweep(_k,u,v,p,_c,_t,_s,_a,_l,_b,_e,_o,at){for(const d of [u,(u+v)/2,v])push(...p.map(([x,k])=>({d,x,h:at(d,x,k)})))},
    quad:(_k,...p)=>push(...p.slice(0,4)),
    rod:(_k,p,q)=>push(p,q),
    face:(_k,d,x,h,w,t)=>push({d:d-w/2,x,h:h-t/2},{d:d+w/2,x,h:h+t/2})
  }
  flightWalls(b,id,{y,ways});return out
}
test('patterns stay on the wall between the treads and the ceiling',()=>{
  const w=span(way,y)
  for(const id of flightWallKeys){
    const out=draw(id)
    assert.ok(out.length,id);assert.ok(out.length<900,`${id} ${out.length}`)
    for(const p of out.flat()){
      assert.ok(p.d>=way.z-1e-6&&p.d<=way.end+1e-6,id)
      assert.ok(Math.abs(p.x-way.l)<.1||Math.abs(p.x-way.r)<.1,id)
      assert.ok(p.h>w.tread(p.d)-.35&&p.h<w.lid(p.d)+.35,`${id} ${p.d} ${p.h}`)
    }
  }
})
test('nothing is drawn where the way out has no flight',()=>{
  for(const id of flightWallKeys){assert.equal(draw(id,[]).length,0)}
  assert.equal(draw('K4/426').length,0)
})
