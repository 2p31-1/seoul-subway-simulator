import assert from 'node:assert/strict'
import {test} from 'node:test'
import {Vector3} from 'three'
import {lanes,eachVehicle,lanePosition} from '../src/scene/road-traffic.ts'
import {roadBody} from '../src/scene/road-models.ts'

const east={x:0,z:0,dx:1,dz:0,length:70,a:8,b:9,width:14,forward:2,back:2,freeway:false,salt:872,offset:0,entry:0,exit:0}

test('Seoul drivers keep right and buses use the outermost lane',()=>{
  const road=lanes(east)
  assert.equal(road.length,4)
  for(const lane of road){
    const p=lanePosition(lane,.5,new Vector3())
    assert.ok(p.z*lane.sign>0&&Math.abs(p.z)<7)
    assert.equal(p.y,8.5)
    assert.equal(lane.bus,Math.abs(p.z)>3.5)
  }
  const freeway=lanes({...east,forward:4,back:0,freeway:true})
  assert.ok(freeway.every(l=>l.sign===1&&!l.bus))
  assert.equal(new Set(freeway.map(l=>l.q)).size,4)
  assert.ok(freeway.some(l=>l.q<0))
})

test('a mapped corner has no lateral gap or height jump in either direction',()=>{
  for(const angle of [.56,-.71]){
    const first=lanes({...east,exit:angle})
    const last=lanes({...east,x:70,dx:Math.cos(angle),dz:Math.sin(angle),a:9,b:12,entry:angle,offset:70})
    first.forEach((lane,i)=>{
      const tip=lanePosition(lane,1,new Vector3())
      assert.ok(tip.distanceTo(lanePosition(last[i],0,new Vector3()))<1e-8)
    })
  }
})

test('splitting a road at a tile edge preserves vehicle identifiers and positions',()=>{
  const before=lanes({...east,length:42})
  const after=lanes({...east,length:28,offset:42})
  const positions=(segments,time)=>{
    const result=[]
    for(const segment of segments)eachVehicle(segment,time,(id,t)=>result.push([id,Math.round((segment.offset+t*segment.length)*100)]))
    return result
  }
  lanes(east).forEach((lane,i)=>{
    for(const t of [0,4,570.91,1826.3])assert.deepEqual(positions([before[i],after[i]],t),positions([lane],t))
  })
})

test('distant vehicles keep wheel contact with fewer triangles',()=>{
  for(const kind of ['sedan','suv','taxi','blue','green']){
    const near=roadBody(kind),far=roadBody(kind,true)
    for(const model of [near,far]){
      model.computeBoundingBox()
      assert.ok(Math.abs(model.boundingBox.min.y)<.03)
      assert.ok(model.boundingBox.max.y>1.35)
      assert.ok(model.boundingBox.max.x<1.5)
      assert.equal(model.attributes.position.count,model.attributes.finish.count)
    }
    assert.ok(far.index.count<near.index.count*.6)
    near.dispose();far.dispose()
  }
})
