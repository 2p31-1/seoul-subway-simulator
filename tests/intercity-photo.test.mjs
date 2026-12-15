import test from 'node:test'
import assert from 'node:assert/strict'
import {makeIntercity} from '../src/train/intercity.ts'

// Compare relative positions visible in the reference photographs. The
// dimensions below identify areas of the mesh, not surveyed tolerances.
function cab(kind){
  const model=makeIntercity(kind)
  try{
    const {position:p,color:c,railFinish:f}=model.cars[0].children[0].geometry.attributes
    return Array.from({length:p.count},(_,i)=>({
      x:p.getX(i),y:p.getY(i),d:p.getZ(i)+model.lengths[0]/2,
      dark:Math.max(c.getX(i),c.getY(i),c.getZ(i))<.13,
      emission:f.getZ(i)
    }))
  }finally{model.dispose()}
}

test('8224 has paired hose loops below the coupler and one lit inner bulb on each side',()=>{
  const vertices=cab('mugunghwa')
  for(const side of [-1,1]){
    const points=vertices.filter(v=>side*v.x>.45&&v.d<.31)
    assert.ok(points.some(v=>v.y<.4&&v.dark&&v.d<.22))
    assert.ok(points.some(v=>v.y>.9&&v.y<1.1&&v.dark))
    const bulbs=vertices.filter(v=>v.emission>60&&side*v.x>.45)
    assert.ok(bulbs.length&&bulbs.every(v=>Math.abs(v.x)<.95&&v.y>1.4&&v.y<1.7))
  }
})

for(const kind of ['ktx','sancheon','itx','eum','cheongryong']){
  test(kind+' has distinct running lights and marker elements on both sides of the cab',()=>{
    const vertices=cab(kind)
    for(const side of [-1,1]){
      const lights=vertices.filter(v=>side*v.x>.2&&v.y<3.35&&v.emission>60)
      const forward=lights.filter(v=>v.emission<100),marker=lights.filter(v=>v.emission>100)
      assert.ok(forward.length&&marker.length)
      const average=(a,k)=>a.reduce((sum,v)=>sum+v[k],0)/a.length
      const dy=average(marker,'y')-average(forward,'y')
      const dx=side*(average(marker,'x')-average(forward,'x'))
      if(kind==='ktx')assert.ok(dx>.10&&Math.abs(dy)<.08)
      if(kind==='sancheon'||kind==='itx')assert.ok(dy>.1)
      if(kind==='eum'||kind==='cheongryong')assert.ok(dy<-.12)
    }
  })
}

test('ITX grille slots flank the centre seam, both EMUs have a low offset opening',()=>{
  const itx=cab('itx')
  for(const sign of [-1,1]){
    const slots=itx.filter(v=>v.dark&&v.d<.37&&v.y>.77&&v.y<1.04&&sign*v.x>.12)
    assert.ok(new Set(slots.map(v=>v.y)).size>=14)
  }
  for(const kind of ['eum','cheongryong']){
    const socket=cab(kind).filter(v=>v.d<.001&&v.dark&&v.x<-.035)
    assert.ok(socket.length&&socket.every(v=>v.y>.5&&v.y<.8))
  }
})
