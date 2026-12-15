import {test} from 'node:test'
import assert from 'node:assert/strict'
import {Mesh,Raycaster,Vector3} from 'three'
import {roadBody} from '../src/scene/road-models.ts'
import {busTerminals} from '../src/scene/bus-routes.ts'

test('each vehicle uses one indexed geometry with a valid shared atlas at both ranges',()=>{
  for(const kind of ['sedan','suv','taxi','blue','green','kia','truck','van']){
    for(const distant of [false,true]){
      const g=roadBody(kind,distant,'5012')
      assert.equal(g.groups.length,0)
      const {position:p,normal:n,uv,finish}=g.attributes
      assert.equal(uv.count,p.count)
      assert.equal(finish.count,p.count)
      assert.ok(g.index.count/3<(distant?240:1600),kind)
      for(let i=0;i<p.count;i++){
        assert.ok(Math.abs(Math.hypot(n.getX(i),n.getY(i),n.getZ(i))-1)<.001,kind)
        assert.ok(uv.getX(i)>=0&&uv.getX(i)<=1&&uv.getY(i)>=0&&uv.getY(i)<=1)
      }
      g.dispose()
    }
  }
})

test('the outer face of every wheel is visible from its side of the street',()=>{
  for(const kind of ['sedan','suv','taxi','blue','green']){
    const mesh=new Mesh(roadBody(kind))
    const bus=kind==='blue'||kind==='green'
    const r=bus?.53:kind==='suv'?.38:.334
    for(const z of bus?[-3.28,2.47]:[-1.46,1.44])for(const sign of [-1,1]){
      const hub=new Raycaster(new Vector3(2*sign,r+.01,z),new Vector3(-sign,0,0)).intersectObject(mesh)[0]
      assert.ok(hub.point.x*sign>(bus?1.27:.951),kind+' wheel face '+sign)
      const tread=new Raycaster(new Vector3(sign*(bus?1.176:.84),-.1,z),new Vector3(0,1,0)).intersectObject(mesh)[0]
      assert.ok(Math.abs(tread.point.y)<.001,kind+' tyre '+sign)
    }
    mesh.material.dispose()
    mesh.geometry.dispose()
  }
})

test('local bus signs preserve leading zeroes on all four faces and show the TOPIS termini on the front',()=>{
  for(const [kind,number] of [['blue','040'],['green','0017'],['blue','605'],['green','5012']]){
    const g=roadBody(kind,false,number)
    const {position:p,uv,finish}=g.attributes
    const digits=['','','','']
    let terminals=0
    for(let i=0;i<p.count;i+=4){
      const side=p.getX(i)>1.2?0:p.getX(i)<-1.2?1:p.getZ(i)>0?2:3
      if(Math.abs(finish.getY(i)-1.34)<.001)digits[side]+=Math.floor(10*uv.getX(i))
      if(Math.abs(finish.getY(i)-.93)<.001){
        assert.equal(side,2)
        assert.ok(uv.getY(i)<.5)
        terminals++
      }
    }
    assert.deepEqual(digits,Array(4).fill(number))
    assert.equal(terminals,busTerminals[number]?1:0)
    g.dispose()
  }
})

test('distant buses share the same numberless geometry and unknown routes use the generic sign',()=>{
  for(const [far,a,b] of [[true,'605','5012'],[false,undefined,'invalid']]){
    const first=roadBody('blue',far,a),other=roadBody('blue',far,b)
    for(const attr of ['position','uv','finish'])assert.deepEqual(first.attributes[attr].array,other.attributes[attr].array)
    first.dispose();other.dispose()
  }
})
