import assert from 'node:assert/strict'
import {test} from 'node:test'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {spans,cheongdamRoofEnd,coveredCheongdam} from '../src/scene/bridges.ts'
import {cheongdamRoad} from '../src/scene/cheongdam.ts'
import {seoulBridge} from '../src/scene/seoul-bridges.ts'
import {Batch} from '../src/scene/geometry.ts'
import {bridgeRoads} from '../src/scene/seoul-land.ts'

const courses=[1,-1].map(dir=>{
  const {plan,tracks}=departure(db,'K7',0,dir)
  return new Course(plan.line,dir,tracks)
})

for(const c of courses){
  const {dir}=c
  const [span]=spans(c)
  const north=dir===1?span.a:span.b,south=dir===1?span.b:span.a
  const roof=cheongdamRoofEnd(c,span)
  test('Cheongdam lower level opens before the south tunnel, direction '+dir,()=>{
    const station=c.stations.find(s=>s.stop.name==='자양')
    assert.equal(north,station.d+dir*(station.half+3))
    assert.equal(coveredCheongdam(c,station.d),false)
    assert.equal(coveredCheongdam(c,north+dir),true)
    assert.equal(coveredCheongdam(c,roof-dir),true)
    assert.equal(coveredCheongdam(c,roof+dir),false)
    assert.equal(c.tunnel(roof),false)
    assert.equal(c.tunnel(south+dir*4),true)
    assert.ok(Math.abs(south-roof)>90)
    assert.ok(c.frame(roof).z>4730&&c.frame(roof).z<4770)
  })

  test('Cheongdam piers reach the lower girder and share the same V spans, direction '+dir,()=>{
    const material=new T.MeshBasicMaterial()
    const b=new Batch(c,{has:()=>true,material:()=>material})
    const piers=[],feet=[],heads=[]
    const original=b.box.bind(b)
    b.box=(key,d,x,y,w,h,...rest)=>{
      if(key==='column'&&w>10)piers.push({d,top:y+h/2,bottom:y-h/2+c.frame(d).y})
      if(key==='cement'&&w>10&&y> -4)feet.push({d,top:y+h/2,bottom:y-h/2})
      if(key==='paint'&&w>=12&&y>6)heads.push(d)
      original(key,d,x,y,w,h,...rest)
    }
    seoulBridge(b,span.a,span.b)
    assert.equal(piers.length,9)
    assert.equal(Math.abs(piers.at(-1).d-piers[0].d),660)
    for(const [i,p] of piers.entries()){
      const cap=feet.find(f=>f.d===p.d)
      assert.ok(p.top>=cap.bottom&&cap.top>=-2)
      assert.ok(p.bottom<=5.7+1)
      if(i)assert.ok(Math.abs(p.d-piers[i-1].d)<=90)
    }
    assert.ok(heads.length>100&&heads.every(d=>(d-roof)*dir<=.001))
    for(const mesh of b.group.children)assert.ok(Number.isFinite(mesh.boundingSphere?.radius??mesh.geometry.boundingSphere?.radius))
    b.dispose();material.dispose()
  })
}

test('mapped upper roads and traffic stay above the rail soffit in both directions',()=>{
  const rows=[
    [7732,4103,7716,4147,10,1,3,0,1],
    [7584,4548,7600,4504,10,1,3,0,1],
    [7516,4693,7511,4712,10,1,3,0,1]
  ]
  const street={'30,16':rows}
  for(const c of courses){
    assert.equal(bridgeRoads(c,street)['30,16'].length,rows.length)
    const [span]=spans(c)
    for(const row of rows){
      const [x,z]=row,y=cheongdamRoad(c,row,x,z,10)
      let d=span.mid
      for(let i=0;i<4;i++){
        const p=c.frame(d)
        d+=(x-p.x)*p.dx+(z-p.z)*p.dz
      }
      assert.ok(y-c.frame(d).y>8.7&&y-c.frame(d).y<9)
      assert.equal(cheongdamRoad(c,row,x,z,24),y)
    }
    assert.equal(cheongdamRoad(c,[0,0,0,0,10,0,3,0,1],7732,4103,10),undefined)
  }
})
