import assert from 'node:assert/strict'
import {test} from 'node:test'
import {Vector3} from 'three'
import {Person} from '../src/scene/person.ts'
import {Solids} from '../src/scene/solids.ts'

const cube=[],order=[]
for(const y of [-.5,.5])for(const z of [-.5,.5])for(const x of [-.5,.5])cube.push(x,y,z)
for(const [a,b,c,d] of [[0,1,3,2],[4,5,7,6],[0,1,5,4],[2,3,7,6],[0,2,6,4],[1,3,7,5]])order.push(a,b,c,a,c,d)
/** Boxes given by their limits: x, y and z from and to. */
function place(eye,boxes=[],{ground=()=>0,open=()=>false,yaw=0,flying=false}={}){
  const matrices=boxes.flatMap(([a,b,c,d,e,f])=>[b-a,0,0,0, 0,d-c,0,0, 0,0,f-e,0, (a+b)/2,(c+d)/2,(e+f)/2,1])
  const at=new Vector3(...eye);at.y+=1.62
  const person=new Person(at,{ground,open,solids:new Solids(),ready:()=>true,stamp:()=>0,
    shells:()=>[{position:cube,index:order,matrices,count:boxes.length,sphere:[0,0,0,Math.sqrt(.75)]}]})
  person.place(yaw,0,flying)
  const run=(seconds,...keys)=>{for(let t=0;t<seconds-1e-9;t+=1/60)person.move(1/60,k=>keys.includes(k))}
  return {person,at,run,feet:()=>person.feet}
}
const near=(a,b,by=.02)=>assert.ok(Math.abs(a-b)<=by,a+' vs '+b)

test('walking, running and creeping keep their paces',()=>{
  for(const [keys,pace] of [[['forward'],4.3],[['forward','fast'],5.6],[['forward','down'],1.3],[['forward','right'],4.3]]){
    const {run,at,person}=place([0,0,0])
    run(1,...keys)
    const {x,z}=at
    run(1,...keys)
    near(Math.hypot(at.x-x,at.z-z),pace,.05)
    assert.ok(person.grounded)
  }
})
test('a second press of forward soon after the first starts a run, until it is let go',()=>{
  const {run,person}=place([0,0,0])
  run(.1,'forward');run(.1);run(1,'forward')
  near(person.speed,5.6,.05)
  run(.5);run(1,'forward')
  near(person.speed,4.3,.05)
})
test('a jump clears 1.25 m and lands again',()=>{
  const {run,person,feet}=place([0,0,0])
  run(.2)
  let top=0
  run(1/60,'up')
  for(let i=0;i<60;i++){run(1/60);top=Math.max(top,feet())}
  near(top,1.25,.06);near(feet(),0);assert.ok(person.grounded)
})
test('two quick presses take off, two more or the ground end the flight',()=>{
  const {run,person,feet}=place([0,0,0])
  const twice=()=>{run(.08,'up');run(.08);run(.08,'up');run(.05)}
  run(.2);run(.1,'up');run(1);run(.1,'up');run(1)
  assert.equal(person.flying,false)
  twice()
  assert.ok(person.flying)
  run(2,'up')
  const high=feet()
  assert.ok(high>13)
  run(2)
  near(feet(),high,1)
  twice()
  assert.equal(person.flying,false)
  run(3);near(feet(),0)
  run(.5);twice();run(1,'up');run(4,'down')
  assert.ok(!person.flying&&person.grounded);near(feet(),0)
})
test('flying is faster, and twice as fast when running',()=>{
  const {run,person}=place([0,20,0],[],{flying:true})
  run(1.5,'forward');near(person.speed,10.9,.05)
  run(1.5,'forward','fast');near(person.speed,21.6,.05)
})
test('the switch of the touch pad holds a creep or a descent',()=>{
  const {run,person,feet}=place([0,20,0],[],{flying:true})
  run(.1,'crouch');run(1)
  assert.ok(feet()<15)
  run(5)
  assert.ok(!person.flying&&!person.crouched)
  run(.1,'crouch');run(1,'forward');near(person.speed,1.3,.05)
  run(.1,'crouch');run(1,'forward');near(person.speed,4.3,.05)
})
test('stairs are climbed and descended without leaving the ground',()=>{
  const stairs=Array.from({length:30},(_,i)=>[-1,1,-1,.17*(i+1),-2-.3*(i+1),-2-.3*i])
  const {run,person,feet,at}=place([0,0,0],[...stairs,[-1,1,-1,5.1,-30,-11]])
  run(3.2,'forward')
  near(feet(),5.1);assert.ok(at.z<-12)
  person.yaw=Math.PI
  for(let i=0;i<200;i++){run(1/60,'forward');assert.ok(person.grounded)}
  near(feet(),0)
})
test('a wall stops, a slanting approach slides along it, and a doorway lets through',()=>{
  const wall=[[-9,-.6,0,3,-3.2,-3],[.6,9,0,3,-3.2,-3],[-.6,.6,2.1,3,-3.2,-3]]
  const straight=place([2,0,0],wall)
  straight.run(3,'forward')
  near(straight.at.z,-2.78,.01);near(straight.at.x,2,.01)
  const slant=place([2,0,0],wall,{yaw:-.6})
  slant.run(2,'forward')
  near(slant.at.z,-2.78,.01);assert.ok(slant.at.x>5)
  const door=place([0,0,0],wall)
  door.run(2,'forward')
  assert.ok(door.at.z<-5)
  // Nor at the pace of a flight, or over a railing by stepping.
  const dash=place([2,0,30],wall,{flying:true})
  dash.run(4,'forward','fast');near(dash.at.z,-2.78,.02)
  const rail=place([0,0,0],[[-9,9,0,1.1,-3.1,-3]])
  rail.run(2,'forward');near(rail.at.z,-2.78,.01)
})
test('creeping stops at an edge that walking falls from',()=>{
  const deck=[[-3,3,3,4,-5,5]]
  const slow=place([0,4,0],deck)
  slow.run(8,'forward','down');near(slow.feet(),4);assert.ok(slow.at.z<-4.5&&slow.at.z>-5.3)
  const fast=place([0,4,0],deck)
  fast.run(3,'forward');near(fast.feet(),0)
})
test('a ceiling ends a jump and a climb',()=>{
  const hall=[[-9,9,2.3,2.6,-9,9]]
  const a=place([0,0,0],hall)
  a.run(.2)
  let top=0
  for(let i=0;i<40;i++){a.run(1/60,'up');top=Math.max(top,a.feet())}
  assert.ok(top>.3&&top<.5)
  const b=place([0,0,0],hall,{flying:true})
  b.run(3,'up');assert.ok(b.feet()<.5)
})
test('land is entered through a covered way or the mouth of a tunnel, never through its face',()=>{
  // A bank five metres high beyond z = -5.
  const ground=(x,z)=>z<-5?5:0
  const bank=place([0,0,0],[],{ground})
  bank.run(4,'forward');assert.ok(bank.at.z>-5.1)
  const roof=[[-2,2,2.6,3,-30,-4],[-2,2,-.5,0,-30,-4]]
  const hall=place([0,0,0],roof,{ground})
  hall.run(4,'forward');assert.ok(hall.at.z<-12);near(hall.feet(),0)
  const mouth=place([0,0,0],[[-2,2,-.5,0,-30,5]],{ground,open:(x,z)=>z<0&&z>-12})
  mouth.run(2,'forward');assert.ok(mouth.at.z<-6);near(mouth.feet(),0)
})
test('nothing moves until the surroundings are there',()=>{
  const {person,at}=place([0,9,0])
  person.world.ready=()=>false
  person.move(1/60,()=>true)
  near(at.y,10.62,1e-9)
})
