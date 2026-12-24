import test from 'node:test'
import assert from 'node:assert/strict'
import {floorPattern,layFloor} from '../src/scene/stations/line-floors.ts'

const lay=(id,a,z,left=-6,right=6,wall=0)=>{
  const out=[]
  layFloor({sweep:(key,from,to,p)=>out.push({from,to,l:p[0][0],r:p[1][0]})},floorPattern(...id.split('/')),a,z,left,right,0,100.8,()=>1,wall)
  return out
}
test('floor stones mirror at both edges and stay off the safety strip',()=>{
  for(const id of ['K3/324','K3/326','K3/332','K3/333','K3/334','K4/425','K4/426','K3/323','K3/329','K3/330','K4/417','K4/419','K4/421','K4/433']){
    const out=lay(id,100,140)
    assert.ok(out.length,id)
    for(const s of out){
      assert.ok(s.l>=-6+1.1&&s.r<=6-1.1&&s.r>s.l,id)
      assert.ok(out.some(o=>o.from===s.from&&Math.abs(o.l+s.r)<1e-9&&Math.abs(o.r+s.l)<1e-9),id)
    }
  }
})
test('a pattern cut into two sections covers the same length once',()=>{
  const length=list=>list.reduce((sum,s)=>sum+s.to-s.from,0)
  for(const id of ['K3/324','K3/332','K3/334'])
    assert.ok(Math.abs(length(lay(id,100,140))-length(lay(id,100,121))-length(lay(id,121,140)))<.2,id)
})
const sides=['K3/318','K3/322','K3/339','K3/342','K3/348','K3/349','K3/350','K3/351','K4/416','K4/434','K4/435','K4/442']
test('side platforms are laid from their only edge and end at the wall',()=>{
  for(const id of sides){
    const near=lay(id,100,140,0,5.8,1),far=lay(id,100,140,0,5.8,-1)
    assert.ok(near.length,id)
    assert.equal(near.length,far.length,id)
    for(const s of near)assert.ok(s.l>=1.1&&s.r<=5.69&&s.r>s.l,id)
    for(const s of far)assert.ok(s.r<=4.7&&s.l>=.11&&s.r>s.l,id)
  }
})
test('stones never overlap, which would flicker',()=>{
  for(const [id,wall] of [...['K3/324','K3/326','K3/332','K3/333','K3/334','K3/323','K3/330','K4/417','K4/419'].map(id=>[id,0]),...sides.map(id=>[id,1])]){
    const out=lay(id,100,130,-6,wall?-.2:6,wall)
    out.forEach((s,i)=>out.slice(i+1).forEach(o=>assert.ok(
      Math.min(s.to,o.to)-Math.max(s.from,o.from)<1e-6||Math.min(s.r,o.r)-Math.max(s.l,o.l)<1e-6,id)))
  }
})
test('octagon tiles cover the walkway between the yellow studs or up to the wall',()=>{
  const out=[],b={sweep:(key,from,to,p)=>out.push([key,p[0][0],p.at(-1)[0]])}
  for(const [l,r,wall] of [[-6,6,0],[0,5.8,1],[0,5.8,-1]])layFloor(b,floorPattern('K4','448'),100,140,l,r,0,100.8,()=>1,wall)
  assert.deepEqual(out.map(([key,l,r])=>[key,+l.toFixed(2),+r.toFixed(2)]),
    [['floor-octagon',-4.92,4.92],['floor-octagon',1.08,5.68],['floor-octagon',.12,4.72]])
})
test('no pattern outside the listed stations',()=>assert.equal(floorPattern('K3','325'),undefined))

test('rings of pale stone face up and stay between the studs and the wall',()=>{
  const out=[],b={sweep(){},coord:(d,x)=>({d,x}),quad:(_k,...p)=>out.push(p.slice(0,4))}
  layFloor(b,floorPattern('K4','437'),100,140,0,8.4,0,100.8,()=>1,1)
  assert.ok(out.length>150)
  for(const p of out){
    assert.ok(p.every(({x})=>x>1.1&&x<8.3))
    // Clockwise with the platform edge on the left is seen from above.
    assert.ok(p.reduce((s,q,i)=>{const n=p[(i+1)%4];return s+q.x*n.d-n.x*q.d},0)<0)
  }
})
