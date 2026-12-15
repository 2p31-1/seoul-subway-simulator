import {test} from 'node:test'
import assert from 'node:assert/strict'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh,led} from '../src/train/geometry.ts'
import {decals,face,stripe} from '../src/train/photo/K2.ts'

const routes=[['K2','2017','2917'],['K2S','2058','2358'],['K2D','2045','2545']]

test('Line 2 separates mainline circulation, branch destinations, service numbers and cab numbers',()=>{
  const draw=(line,destination,service,first,second)=>{
    const values=[]
    const c=new Proxy({fillText(s){values.push(s)}},{get:(obj,key)=>obj[key]??(()=>{})})
    decals(c,getTrainSpec(line),destination,service,line,[{code:first,name:destination},{code:second}])
    return values
  }
  for(const [route,lead,rear] of routes){
    const dest=route==='K2'?'당산':route==='K2D'?'까치산':'신설동'
    const labels=draw(route,dest,'3097','237','238')
    assert.ok(labels.includes(lead)&&labels.includes(rear)&&labels.includes('3097'))
    assert.ok(labels.includes(route==='K2'?'내선순환':dest))
  }
  const reverse=draw('K2','시청','2017','201','243')
  assert.ok(reverse.includes('외선순환'))
  assert.equal(reverse.filter(s=>s==='2017').length,1)
})

test('Line 2 front preserves driver sightlines and switches marker lamps at the rear',()=>{
  for(const [route] of routes)for(const rear of [false,true]){
    const f=getTrainSpec(route)
    const g={half:f.width/2,eave:f.height-.251,front:-f.length/2+.48}
    const mesh=new CoachMesh(true,false,rear)
    const lamps=new Set()
    const rod=mesh.rod.bind(mesh)
    mesh.rod=(mat,color,...args)=>{
      if(mat===led)lamps.add(color)
      return rod(mat,color,...args)
    }
    face(mesh,f,g,rear)
    assert.deepEqual([...lamps],rear?[0xfc1e0d]:[0xfff6dc])
    const group=mesh.build({},'k2')
    const windscreen=group.getObjectByName('k2 / glass').geometry.boundingBox
    assert.ok(windscreen.min.x<-1&&windscreen.max.x>1)
    assert.ok(windscreen.min.y<2.12&&windscreen.max.y>2.85)
    for(const part of group.children){
      const geometry=part.geometry
      assert.ok(geometry.getAttribute('position').array.every(Number.isFinite))
      assert.ok(geometry.boundingBox.max.y<=f.height+.001)
      geometry.dispose()
    }
  }
})

test('Line 2 bands stop below the window and only Shinjeong carries colour across door leaves',()=>{
  for(const [route] of routes)for(const door of [false,true]){
    const f=getTrainSpec(route),mesh=new CoachMesh()
    stripe(mesh,f,f.width/2-(door?.029:0),0,1)
    const parts=mesh.build({},'stripes').children
    assert.equal(parts.length,door&&route!=='K2D'?0:1)
    for(const {geometry} of parts){
      assert.ok(geometry.boundingBox.max.y<f.floor+.777)
      geometry.dispose()
    }
  }
})
