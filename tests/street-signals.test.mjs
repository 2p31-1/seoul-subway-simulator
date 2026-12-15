import assert from 'node:assert/strict'
import {test} from 'node:test'
import * as T from 'three'
import {fixtures,RoadCrossings} from '../src/scene/road-crossing.ts'
import {aspect,cycle,walkStart,walkEnd} from '../src/scene/road-flow.ts'
import {signalLayout,headHeight,lensPitch} from '../src/scene/street-signals.ts'

const site={x:6,y:10,z:11,dx:.6,dz:.8,grade:.043,axis:0,forward:5,back:0,width:17,
  turns:4754,divided:true,control:'signal',visible:{visible:true}}
const point=(mesh,i)=>{
  const m=new T.Matrix4()
  mesh.getMatrixAt(i,m)
  return new T.Vector3().setFromMatrixPosition(m)
}

test('Seobinggo-ro has one paired set of four-lens signals for repeated references to the same crossing',()=>{
  const lenses=[]
  const batch={block(){},rod(){},add(shape,key,matrix){
    if(key==='rubber'&&!shape.parameters.openEnded)lenses.push(new T.Vector3().setFromMatrixPosition(matrix))
  }}
  fixtures(batch,site)
  fixtures(batch,{...site})
  assert.equal(lenses.length,8)
  const scene=new T.Scene(),controller=new RoadCrossings(scene)
  controller.index([[{crossing:site},{crossing:site}],[{crossing:{...site}}]])
  const lights=scene.getObjectByName('Road signals'),leds=scene.getObjectByName('Pedestrian signals')
  for(const time of [0,24,25,27,28,walkStart,walkEnd,cycle]){
    controller.update(0,0,time)
    assert.equal(lights.count,2)
    const state=aspect(time,site.axis)
    const index=state==='green'?3:state==='amber'?1:0
    for(const i of [0,1]){
      const p=point(lights,i)
      assert.ok(p.distanceTo(lenses[4*i+index])<.045)
      const color=new T.Color()
      lights.getColorAt(i,color)
      assert.equal(color.g>color.r?'green':color.g>.5?'amber':'red',state)
    }
    let arrows=0
    for(let i=0;i<leds.count;i++)if(point(leds,i).y>site.y+5)arrows++
    assert.equal(arrows,state==='green'?6:0)
  }
  controller.dispose()
  assert.equal(scene.children.length,0)
})

test('A two-way approach mirrors red and green and only the marked direction gets a left arrow',()=>{
  const crossing={...site,axis:1,dx:0,dz:1,grade:0,forward:2,back:2,width:14,turns:8,divided:false}
  const layout=signalLayout(crossing)
  assert.deepEqual(layout.map(arm=>arm.arrow),[true,false])
  const scene=new T.Scene(),controller=new RoadCrossings(scene)
  controller.index([[{crossing}]])
  const lights=scene.getObjectByName('Road signals')
  controller.update(0,0,5)
  const red=[point(lights,0),point(lights,1)]
  controller.update(0,0,32)
  assert.equal(lights.count,2)
  for(const i of [0,1]){
    const green=point(lights,i)
    assert.ok(Math.abs(green.y-site.y-headHeight)<.001)
    assert.ok(Math.abs((red[i].x-green.x)*layout[i].sign-(3-i)*lensPitch)<.001)
  }
  controller.index([[{crossing:{...site,control:'uncontrolled'}}]])
  controller.update(0,0,33)
  assert.equal(lights.count,0)
  controller.dispose()
})

test('Kerb LEDs follow the pedestrian clock and leave the divided median clear',()=>{
  const scene=new T.Scene(),controller=new RoadCrossings(scene)
  const crossing={...site,visible:{visible:true}}
  controller.index([[{crossing}]])
  for(const t of [walkStart-1,walkStart,walkEnd]){
    controller.update(0,0,t)
    const leds=scene.getObjectByName('Pedestrian signals')
    let count=0
    for(let i=0;i<leds.count;i++){
      const p=point(leds,i)
      if(p.y>site.y+1)continue
      const q=(p.z-site.z)*site.dx-(p.x-site.x)*site.dz
      assert.ok(q>site.width*.5&&q<site.width*.5+.36)
      const color=new T.Color()
      leds.getColorAt(i,color)
      assert.equal(color.g>color.r,t===walkStart)
      count++
    }
    assert.equal(count,4)
  }
  crossing.visible.visible=false
  controller.update(0,0,walkEnd)
  assert.equal(scene.getObjectByName('Road signals').count,0)
  controller.dispose()
})
