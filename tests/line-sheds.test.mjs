import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {belowConcourse} from '../src/scene/openStation.ts'
import {archRoof,arched,butterfly,latticed,lineShed,shedHeight,shedInset,vaulted} from '../src/scene/stations/line-sheds.ts'

const courses={}
const course=(route,dir)=>courses[route+dir]??=(()=>{
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
})()
const find=(route,id,dir)=>course(route,dir).stations.find(s=>s.stop.code===id)
const sheds={K3:['314','316'],K4:['409','410','411','412','431','444','445','448','450','451','452','455']}

// Record the model calls. Nothing is mounted or rendered.
function observe(route,id,dir){
  const st=find(route,id,dir)
  const m=new Station(course(route,dir),{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{})
  const log={box:[],sweep:[],pole:[]}
  m.batch.add=m.batch.quad=()=>{}
  for(const b of [m.slideA,m.slideB,m.steps])b.add=b.quad=b.sweep=()=>{}
  for(const method of Object.keys(log))m.batch[method]=(...args)=>log[method].push(args)
  m.platform();m.canopy()
  return {...log,st,aprons:m.aprons,f:m.floor}
}

for(const [route,ids] of Object.entries(sheds))for(const id of ids){
  test(route+' '+id+' train shed falls from the tracks to the outer walls',()=>{
    const c=course(route,1),shed=lineShed(c,find(route,id,1)),{aprons}=observe(route,id,1)
    const lo=Math.min(...aprons.map(p=>p.left)),hi=Math.max(...aprons.map(p=>p.right)),r=(hi-lo)/2
    assert.equal(shedHeight(shed,r,0),shed.ridge)
    // Room for the overhead line above both tracks, and for people and
    // signs above the platform.
    assert.ok(shedHeight(shed,r,2.2)>6.9)
    // The Gojan arch comes down to a low parapet behind its columns.
    for(let u=0;u<=r-(id==='451'?1:id==='450'?.2:0);u+=.1)assert.ok(shedHeight(shed,r,u)>4.8,`${id} at ${u}`)
    assert.ok(shed.hang<shedHeight(shed,r,r-1.1))
    const inset=shedInset(shed,r,6.2)
    assert.ok(inset>=0&&inset<r-2)
    assert.ok(shedHeight(shed,r,r-inset)>=6.2)
  })
}

for(const dir of [1,-1])test('surveyed walls and columns on both platforms, direction '+dir,()=>{
  // Dongjak has white drums on the Ichon side only.
  const dongjak=observe('K4','431',dir),drums=dongjak.pole.filter(([mat,,,,r,h])=>mat==='paint'&&r===.44&&h===2.06)
  assert.ok(drums.length>10)
  const axis=(Math.min(...dongjak.aprons.map(p=>p.left))+Math.max(...dongjak.aprons.map(p=>p.right)))/2
  assert.ok(drums.every(([,,x])=>Math.sign(x-axis)===Math.sign(drums[0][2]-axis)))
  // The clad columns of Buramsan reach the flat ceiling.
  const {pole,f}=observe('K4','409',dir)
  const clad=pole.filter(([mat,,,,r])=>mat==='paint'&&r===.43)
  assert.ok(clad.length>20)
  assert.ok(clad.every(([,,,y,,h])=>y+h/2>4.85&&Math.abs(y-h/2-f)<.01))
})

test('outer walls stand proud of the platform slab',()=>{
  for(const [route,id] of [['K3','314'],['K4','431']]){
    const {sweep,aprons}=observe(route,id,1),lo=Math.min(...aprons.map(p=>p.left)),hi=Math.max(...aprons.map(p=>p.right))
    const walls=sweep.filter(([mat,,,profile])=>mat==='base'&&profile[0][1]===-1.42)
    assert.equal(walls.length,2)
    for(const [,,,[[x]]] of walls)assert.ok(x<lo-.04||x>hi+.04)
  }
})

test('roofs over single platforms belong to the surveyed stations',()=>{
  const list=(route,match)=>course(route,1).stations.filter(s=>match(course(route,1),s)).map(s=>s.stop.code)
  assert.deepEqual(list('K3',butterfly),['319'])
  assert.deepEqual(list('K4',vaulted),['447'])
  assert.deepEqual(list('K4',arched),['454','456'])
  assert.deepEqual(list('K4',latticed),['449','453'])
  // The same station numbers on other lines keep their own roofs.
  for(const route of ['K1','K2'])assert.equal(course(route,1).stations.some(s=>lineShed(course(route,1),s)),false)
})

test('stairs of the elevated stations lead down from the platform',()=>{
  for(const id of ['314','316','319'])assert.ok(belowConcourse(find('K3',id,1)))
  for(const id of ['409','410','411','412','431','444','446','447'])assert.ok(belowConcourse(find('K4',id,1)))
  assert.equal(belowConcourse(find('K4','445',1)),false)
})

test('arched roof keeps its lowest rib above the lamps',()=>{
  const low=[],b={sweep:(_,a,z,p)=>low.push(...p.map(q=>q[1])),rod(){},coord:(...p)=>p}
  archRoof(b,0,37,0,8,4.62,1,2,3)
  assert.ok(Math.min(...low)>4.5)
})

for(const dir of [1,-1])test('Nowon has a glass room at the wall of each platform, direction '+dir,()=>{
  const {box,sweep,aprons,st,f}=observe('K4','411',dir),shed=lineShed(course('K4',dir),st)
  const roofs=box.filter(([,,,y,w,,,color])=>color===shed.booth[0]&&w>1.9&&y>f+2)
  assert.equal(roofs.length,2)
  for(const [,d,x,,w,,l] of roofs){
    const p=aprons.find(p=>x>p.left&&x<p.right),edge=p.fence>0?p.left:p.right
    assert.ok(Math.abs(d-st.d)+l/2<st.half)
    // People still pass between the room and the doors.
    assert.ok(Math.abs(x-edge)-w/2>1.8,Math.abs(x-edge)-w/2)
  }
  // One row of tactile paving, beside the doors.
  assert.equal(sweep.filter(([mat,,,,color])=>mat==='ribs'&&color===0xfbd484).length,0)
})

for(const dir of [1,-1])test('Gojan legs bow towards the wall and keep the walkway clear, direction '+dir,()=>{
  const {box,aprons,f}=observe('K4','451',dir)
  const lo=Math.min(...aprons.map(p=>p.left)),hi=Math.max(...aprons.map(p=>p.right)),c=(lo+hi)/2
  const legs=box.filter(([mat,,,,w,,,,,,rz])=>mat==='paint'&&w===.26&&rz!==undefined)
  const first=legs.filter(p=>p[1]===legs[0][1]&&p[2]>c).sort((p,q)=>p[3]-q[3])
  assert.equal(first.length,5)
  const wall=first.map(p=>hi-p[2])
  assert.ok(wall[1]<wall[0]&&wall[2]<wall[3]&&wall[3]<wall[4],wall.join())
  assert.ok(wall[0]<1.4&&first[0][3]>f)
  // Each slab follows the line between its ends.
  assert.ok(first[0][10]<0&&first[4][10]>0)
  // No straight column is left in front of them.
  assert.equal(box.filter(([,,x,y,w,h])=>w<.5&&h>3&&Math.abs(x-c)<hi-c-1.6&&Math.abs(x-c)>(hi-c)/2&&y>f).length,0)
})
