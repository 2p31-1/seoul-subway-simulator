import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {platformExits} from '../src/scene/platform-access.ts'
const net=seoulNetwork(db)
function exits(route,name,dir){
  const {plan,tracks}=departure(db,route,dir===1?0:net[route].stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(p=>p.stop.name===name)
  const model=new Station(c,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{})
  for(const b of [model.batch,model.slideA,model.slideB,model.steps]){
    b.add=()=>{};b.sweep=()=>{};b.rod=()=>{};b.quad=()=>{}
  }
  model.platform()
  model.furniture()
  model.canopy()
  model.batch.registerExits(st,model.gap,model.aprons)
  const out=platformExits(c,st)
  for(const exit of out){
    assert.equal(Math.sign(exit.x),c.doorSide(st))
    assert.equal(exit.y,c.line.train.floor-.026)
    assert.ok(Math.abs(exit.x)>st.edge)
    assert.ok(exit.width>0)
  }
  return {st,out}
}
for(const dir of [-1,1]){
  test('Jayang has both lower concourses, direction '+dir,()=>{
    const {st,out}=exits('K7','자양',dir)
    assert.equal(out.length,2)
    for(const exit of out){
      assert.ok(Math.abs(exit.d-st.d)>47)
      assert.ok(exit.endY<exit.y)
      assert.equal(exit.steps,42)
      assert.equal(exit.width,2.25)
    }
  })
  test('Uncheon and Imjingang are left on the level, direction '+dir,()=>{
    const uncheon=exits('KcN','운천',dir)
    assert.equal(uncheon.out.length,1)
    // Through the gates of the building behind the platform.
    assert.ok(Math.abs(uncheon.out[0].endX)>uncheon.st.edge+uncheon.st.width)
    for(const {out} of [uncheon,exits('KcN','임진강',dir)]){
      assert.ok(out.length)
      for(const exit of out){assert.equal(exit.steps,0);assert.equal(exit.endY,exit.y)}
    }
  })
  test('Oksu upper and lower platforms have opposite access slopes, direction '+dir,()=>{
    const upper=exits('K3','옥수',dir).out
    const lower=exits('Kc','옥수',dir).out
    assert.equal(upper.length,1)
    assert.equal(upper[0].steps,38)
    assert.ok(upper[0].endY<upper[0].y)
    assert.equal(lower.length,2)
    assert.ok(lower.every(p=>p.endY>p.y&&p.steps===40))
  })
  test('Gangnam uses the first tread of the modelled staircase, direction '+dir,()=>{
    const {st,out}=exits('K2','강남',dir)
    assert.equal(out.length,1)
    assert.ok(Math.abs(out[0].d-st.d+9.647)<.002)
    assert.ok(out[0].endY>out[0].y)
  })
}
