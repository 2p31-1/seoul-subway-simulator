import test from 'node:test'
import assert from 'node:assert/strict'
import {BoxGeometry,Group,Mesh,MeshBasicMaterial,Scene,Vector3} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import rows from '../native/metal/src/port/data/intercity-data.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {IntercityTraffic,intercityAxis,intercityPosition} from '../src/scene/intercity.ts'
import {yongsanPassages,yongsanTraffic,yongsanCars} from '../src/scene/yongsan-traffic.ts'
import {intercityLengths} from '../src/train/intercity.ts'
import {trainContact} from '../src/scene/train-contact.ts'
import {gapAt} from '../src/scene/way.ts'

function course(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const lengths=intercityLengths('eum')
const half=lengths.reduce((total,length)=>total+length,0)/2
const passages=yongsanPassages(rows)
function timeAt(path,d){
  let start=path.calls[0].time,end=path.calls[1].time
  for(let i=0;i<32;i++){
    const mid=(start+end)/2
    if((intercityPosition(path,mid)-d)*path.forward<0)start=mid
    else end=mid
  }
  return (start+end)/2
}

test('only Seoul–Cheongnyangni through calls use the Yongsan link, with shared numbers counted once',()=>{
  const calls=rows.filter(row=>row.stops.some(([name])=>name==='서울역')&&row.stops.some(([name])=>name==='청량리'))
  assert.equal(calls.length,48)
  assert.equal(passages.length,36)
  assert.equal(passages.filter(p=>p.forward===1).length,18)
  assert.equal(passages.filter(p=>p.forward===-1).length,18)
  assert.deepEqual(passages.find(p=>p.number==='801').calls.map(q=>q.time),[18360,19620])
  assert.deepEqual(passages.find(p=>p.number==='802').calls.map(q=>q.time),[25410,26580])
  assert.equal(yongsanPassages(rows.filter(row=>['807','705'].includes(row.number))).length,1)
  assert.deepEqual(yongsanPassages(rows.filter(row=>!calls.includes(row))),[])
  for(const key of ['K1G','Kh','Kf'])assert.equal(yongsanTraffic(course(key,1),rows),undefined)
})

test('the single track is clear between passages and never clips the six-car formation',()=>{
  const {rail}=yongsanTraffic(course('K1',1),rows)
  const intervals=[]
  for(const path of passages){
    const times=[timeAt(path,rail.start-half),timeAt(path,rail.end+half)].sort((a,b)=>a-b)
    intervals.push(times)
    assert.equal(yongsanCars(rail,path,rail.start+half-1,lengths),undefined)
    assert.equal(yongsanCars(rail,path,rail.end-half+1,lengths),undefined)
    const poses=yongsanCars(rail,path,-590,lengths)
    assert.equal(poses.length,6)
    for(const {p,q} of poses)assert.ok([p.x,p.y,p.z,q.x,q.y,q.z].every(Number.isFinite))
  }
  intervals.sort((a,b)=>a[0]-b[0])
  for(let i=1;i<intervals.length;i++)assert.ok(intervals[i-1][1]<intervals[i][0])
})

for(const key of ['K1','K1D','K1S','Kc'])for(const dir of [1,-1]){
  test(key+' '+dir+' separates the crossover from both local and mainline tracks',()=>{
    const c=course(key,dir),{rail}=yongsanTraffic(c,rows)
    const grid=new Map()
    // Compare absolute rail heads in 3D. A crossing in plan view alone
    // cannot establish a collision or the vertical clearance.
    for(let d=rail.from;d<=rail.to;d++){
      const roads=[0,gapAt(c,d)]
      if(c.track.han)for(const forward of [1,-1]){
        const x=intercityAxis(c,{forward},d)
        if(x!==undefined)roads.push(x)
      }
      for(const x of roads){
        const p=c.place(d,x*c.layoutSign(d)),bucket=Math.floor(p.z/5)
        if(!grid.has(bucket))grid.set(bucket,[])
        grid.get(bucket).push(p)
      }
    }
    for(let s=rail.start;s<=rail.end;s++){
      const p=rail.point(s),k=Math.floor(p.z/5)
      for(let i=k-1;i<=k+1;i++)for(const q of grid.get(i)??[]){
        if(Math.abs(p.y-q.y)<5.6)
          assert.ok(Math.hypot(p.x-q.x,p.z-q.z)>3.5,'insufficient clearance at '+s)
      }
    }
  })
}

test('both directions use the game clock across midnight and leave no duplicate or stale train',async()=>{
  const scene=new Scene(),c=course('K1',1)
  const {rail}=yongsanTraffic(c,rows),traffic=new IntercityTraffic(scene,c)
  const car=new Group(),body=new Mesh(new BoxGeometry(3,4,20),new MeshBasicMaterial())
  body.position.y=2
  car.add(body)
  scene.add(car)
  try{
    await traffic.open()
    const sim={plan:{service:{day:0}},position:rail.yongsan-559,serviceTime:0}
    const ground=c.coach(sim.position)
    const deck=rail.point(-567)
    assert.ok(Math.hypot(deck.x-ground.x,deck.z-ground.z)<1)
    assert.ok(deck.y-ground.y>5.6)
    car.position.set(ground.x,ground.y,ground.z)
    car.rotation.set(ground.pitch,ground.yaw,ground.roll,'YXZ')
    for(const path of passages){
      sim.serviceTime=timeAt(path,-567)
      traffic.update(sim)
      const active=[...traffic.models].filter(([p])=>p.kind==='eum')
      assert.equal(active.length,1,path.number)
      const [[run,model]]=active
      assert.equal(run.number,path.number)
      assert.equal(model.cars.filter(o=>o.visible).length,6)
      assert.equal(trainContact({cars:[car],height:4,width:3,length:20},undefined,traffic),undefined)
      const lead=model.cars[0],before=lead.position.clone()
      const ahead=new Vector3(0,0,-1).applyQuaternion(lead.quaternion)
      sim.serviceTime+=.25
      traffic.update(sim)
      assert.equal(traffic.models.get(run).cars[0],lead)
      assert.ok(lead.position.clone().sub(before).dot(ahead)>1)
    }
    // Entering the flyover area does not yet load the distant span.
    sim.position=rail.from+1
    traffic.update(sim)
    assert.ok(![...traffic.models.keys()].some(p=>p.kind==='eum'))
    sim.position=rail.to+1
    traffic.update(sim)
    assert.ok(![...traffic.models.keys()].some(p=>p.kind==='eum'))
  }finally{
    traffic.dispose()
    car.removeFromParent()
    body.geometry.dispose()
    body.material.dispose()
  }
  assert.equal(scene.children.length,0)
})
