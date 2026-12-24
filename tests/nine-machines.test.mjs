import test from 'node:test'
import assert from 'node:assert/strict'
import {machines,nineMachines,safetyZone} from '../src/scene/stations/nine-machines.ts'

function draw(run){
  const boxes=[],b={box:(_,d,x,y,w,h,l)=>boxes.push([d-l/2,d+l/2,x-w/2,x+w/2,y-h/2,y+h/2]),
    pole:(_,d,x,y,r,h)=>boxes.push([d-r,d+r,x-r,x+r,y-h/2,y+h/2])}
  run(b)
  return boxes
}

test('machines of Line 9 stand between the wall and one metre out, clear of the next column',()=>{
  for(const code of Object.keys(nineMachines))for(const s of [1,-1])for(const dir of [1,-1]){
    const boxes=draw(b=>machines(b,code,100,5,s,1,dir))
    assert.ok(boxes.length>8,code)
    for(const [p,q,l,r,low,high] of boxes){
      assert.ok(p>97.9&&q<102.1,`${code} ${p} ${q}`)
      const near=s>0?l-5:5-r,far=s>0?r-5:5-l
      assert.ok(near>-.02&&far<1,`${code} ${near} ${far}`)
      assert.ok(low>.95&&high<3.1,`${code} ${low} ${high}`)
    }
  }
  assert.equal(draw(b=>machines(b,'930',100,5,1,1)).length,0)
})

test('the safety zone keeps to the wall and its post leaves the path free',()=>{
  for(const s of [1,-1])for(const post of [true,false])for(const [p,q,l,r] of draw(b=>safetyZone(b,100,5,s,1,post))){
    assert.ok(p>97.4&&q<102.6)
    assert.ok((s>0?r-5:5-l)<.85)
  }
})
