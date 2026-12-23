import test from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {nineBeds,nineCeiling,nineVault} from '../src/scene/stations/nine-ceiling.ts'

const room={left:-8,right:18,a:12,z:50,gate:32,y:7,top:10.2,lane:8.4}
function draw(id,beds,vault){
  const points=[],b={
    coord:(d,x,y)=>new T.Vector3(x,y,d),
    quad:(_,...p)=>points.push(...p.slice(0,4)),rod:(_,p,q)=>points.push(p,q),
    box:(_,d,x,y,w,h,l,c,yaw=0)=>{
      for(const s of [-1,1])points.push(new T.Vector3(x+s*Math.cos(yaw)*w/2,y,d+s*Math.abs(Math.sin(yaw))*w/2))
    },
    pole:(_,d,x,y,r,h)=>{for(const s of [-1,1])points.push(new T.Vector3(x+s*r,y+s*h/2,d+s*r))},
    sweep:(_,a,z,p)=>{for(const [x,y] of p)points.push(new T.Vector3(x,y,a),new T.Vector3(x,y,z))}
  }
  if(vault)return nineVault(b,room.left,room.right,room.gate+3.4,room.z,room.top,room.top+3.9),{points}
  return {points,skip:beds?nineBeds(b,id,room,2):nineCeiling(b,id,room)}
}

test('special ceilings of Line 9 stay inside the hall and above the heads',()=>{
  for(const id of ['911','915','926','928','930','932','934','936','937']){
    const {points}=draw(id)
    assert.ok(points.length>20)
    for(const p of points){
      assert.ok(p.x>=room.left&&p.x<=room.right&&p.z>=room.a-.01&&p.z<=room.z+.2,`${id} ${p.x} ${p.z}`)
      assert.ok(p.y<=room.y+.02||p.y>room.y+2.6&&p.y<=room.top+.001,`${id} ${p.y}`)
    }
  }
  assert.equal(draw('917').points.length,0)
})

test('ordinary lamps give way to the ring and the crossing bars only',()=>{
  const mid=(room.left+room.right)/2
  assert.ok(draw('928').skip(20,mid)&&!draw('928').skip(20,room.left+1))
  assert.ok(draw('929').skip(41,mid)&&!draw('929').skip(20,mid))
  assert.equal(draw('937').skip,undefined)
})

test('planted beds keep off the tactile path and the way out',()=>{
  for(const id of ['904','911','912','915','916','919','926','930','931','932','933','937','938']){
    const {points}=draw(id,true)
    assert.ok(points.length>(['904','911','912'].includes(id)?20:200),id)
    for(const p of points){
      assert.ok(p.x>=room.left-.01&&p.x<=room.right&&p.z>=room.gate+4&&p.z<=room.z+.1&&p.y<=room.top,`${id} ${p.x} ${p.y} ${p.z}`)
      assert.ok(p.x<8.2&&(p.z<room.z-3||p.x<1),`${id} blocks the way at ${p.x} ${p.z}`)
    }
  }
  assert.equal(draw('917',true).points.length,0)
})

test('the vault of Express Bus Terminal springs from the walls and stays under its lid',()=>{
  const {points}=draw('923',false,true)
  assert.ok(points.length>500)
  for(const p of points)assert.ok(p.x>=room.left-.01&&p.x<=room.right+.01&&p.y>=room.top-.01&&p.y<room.top+3.9&&p.z>=room.gate+3.3&&p.z<=room.z+.01,`${p.x} ${p.y} ${p.z}`)
  assert.ok(Math.max(...points.map(p=>p.y))>room.top+3.7)
})

test('the figure at Bongeunsa stands inside the ring and clear of the middle',()=>{
  const {points}=draw('929'),mid=(room.left+room.right)/2,body=points.filter(p=>p.y>room.y+.02&&p.y<room.y+2.6)
  assert.ok(body.length>400)
  for(const p of body)assert.ok(p.x<mid-1.2&&p.x>mid-2.6&&Math.abs(p.z-41.4)<.5,`${p.x} ${p.z}`)
  for(const p of points.filter(p=>p.y>=room.y+2.6))assert.ok(p.y<=room.top+.001&&p.x>=room.left&&p.x<=room.right)
})
