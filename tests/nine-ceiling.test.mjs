import test from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {nineCeiling} from '../src/scene/stations/nine-ceiling.ts'

const room={left:-8,right:18,a:12,z:50,gate:32,y:7,top:10.2}
function draw(id){
  const points=[],b={
    coord:(d,x,y)=>new T.Vector3(x,y,d),
    quad:(_,...p)=>points.push(...p.slice(0,4)),rod:(_,p,q)=>points.push(p,q),
    box:(_,d,x,y,w,h,l,c,yaw=0)=>{
      for(const s of [-1,1])points.push(new T.Vector3(x+s*Math.cos(yaw)*w/2,y,d+s*Math.abs(Math.sin(yaw))*w/2))
    },
    sweep:(_,a,z,p)=>{for(const [x,y] of p)points.push(new T.Vector3(x,y,a),new T.Vector3(x,y,z))}
  }
  return {points,skip:nineCeiling(b,id,room)}
}

test('special ceilings of Line 9 stay inside the hall and above the heads',()=>{
  for(const id of ['928','929','934','937']){
    const {points}=draw(id)
    assert.ok(points.length>20)
    for(const p of points){
      assert.ok(p.x>=room.left&&p.x<=room.right&&p.z>=room.a-.01&&p.z<=room.z+.2,`${id} ${p.x} ${p.z}`)
      assert.ok(p.y<=room.y+.02||p.y>room.y+2.6&&p.y<=room.top+.001,`${id} ${p.y}`)
    }
  }
  assert.equal(draw('930').points.length,0)
})

test('ordinary lamps give way to the ring and the crossing bars only',()=>{
  const mid=(room.left+room.right)/2
  assert.ok(draw('928').skip(20,mid)&&!draw('928').skip(20,room.left+1))
  assert.ok(draw('929').skip(41,mid)&&!draw('929').skip(20,mid))
  assert.equal(draw('937').skip,undefined)
})
