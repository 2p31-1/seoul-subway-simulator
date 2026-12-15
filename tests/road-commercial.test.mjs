import test from 'node:test'
import assert from 'node:assert/strict'
import {Mesh,Raycaster,Vector3} from 'three'
import {commercialBody} from '../src/scene/road-commercial.ts'

const close=(actual,expected)=>assert.ok(Math.abs(actual-expected)<1e-5,`${actual} vs ${expected}`)
for(const [name,length,height,wheelbase,brakeX,brakeY] of [
  ['kia',4.905,1.445,2.85,.705,.727],
  ['truck',5.155,1.97,2.64,.63,.603],
  ['van',5.255,1.99,3.275,.876,1.105]
]){
  test(name+' keeps the same bumper extent, roof, tail lamps and atlas plate at both ranges',()=>{
    const near=commercialBody(name,false),far=commercialBody(name,true)
    assert.ok(far.index.count<near.index.count*.2)
    for(const g of [near,far]){
      g.computeBoundingBox()
      const {min,max}=g.boundingBox
      close(max.y,height)
      close(max.z,length/2)
      close(min.z,-length/2)
      assert.ok(min.y>=0&&min.y<.03)
      const {position:p,finish,normal,uv}=g.attributes
      for(const a of [finish,normal,uv])assert.equal(p.count,a.count)
      const brakes=[],plates=[],tyres=[]
      for(let i=0;i<p.count;i+=4){
        const mid=a=>(a.getX(i)+a.getX(i+2))/2
        if(finish.getY(i)===-11)plates.push(p.getZ(i))
        if(Math.abs(finish.getY(i)-.84)<.001&&p.getZ(i)<0){
          brakes.push(mid(p))
          close((p.getY(i)+p.getY(i+2))/2,brakeY)
        }
      }
      for(let i=0;i<p.count;i++)if(Math.abs(p.getY(i))<1e-5)tyres.push(p.getZ(i))
      if(g===near){
        close(Math.max(...tyres)-Math.min(...tyres),wheelbase)
        assert.ok(finish.array.includes(-1))
      }
      assert.equal(plates.length,2)
      assert.equal(brakes.length,2)
      close(Math.min(...brakes),-brakeX)
      close(Math.max(...brakes),brakeX)
      g.dispose()
    }
  })
}

test('the Porter Super Cab has an open load bed, 355 mm sides and a separate cab roof',()=>{
  for(const distant of [false,true]){
    const mesh=new Mesh(commercialBody('truck',distant))
    const top=x=>new Raycaster(new Vector3(x,3,-1.11),new Vector3(0,-1,0))
      .intersectObject(mesh)[0].point.y
    close(top(0),.78)
    close(top(.83)-top(0),.355)
    mesh.geometry.dispose()
    mesh.material.dispose()
  }
})
