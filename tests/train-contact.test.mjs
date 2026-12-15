import test from 'node:test'
import assert from 'node:assert/strict'
import {BoxGeometry,Group,Mesh,MeshBasicMaterial,Scene} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {makeIntercity} from '../src/train/intercity.ts'
import {IntercityTraffic} from '../src/scene/intercity.ts'
import {trainContact} from '../src/scene/train-contact.ts'
import {gapAt} from '../src/scene/way.ts'

const metro={length:20,width:3.1,height:3.8}
function coach({length,width,height}=metro){
  const car=new Group()
  const box=new BoxGeometry(width,height,length).translate(0,height/2,0)
  car.add(new Mesh(box,new MeshBasicMaterial()))
  return car
}

function course(key,dir){
  const {plan,tracks}=departure(db,key,0,dir)
  return new Course(plan.line,dir,tracks)
}
function place(car,p){
  car.position.set(p.x,p.y,p.z)
  car.rotation.set(p.pitch,p.yaw,p.roll,'YXZ')
}

test('contact uses the current pose, local side and the struck coach in either traffic set',()=>{
  const scene=new Scene(),head=coach(),tail=coach(),other=coach()
  const player={...metro,cars:[head,tail]}
  const traffic={cars:[other]}
  scene.add(head,tail,other)
  scene.rotation.y=.47
  head.position.x=-20
  head.rotation.y=tail.rotation.y=Math.PI/2
  tail.children[0].rotation.y=Math.PI
  other.rotation.y=-Math.PI/2
  other.position.x=20
  scene.updateMatrixWorld()
  assert.equal(trainContact(player,traffic),undefined)
  other.position.set(18,0,.5)
  assert.deepEqual(trainContact(player,traffic),{car:1,side:-1})
  other.position.z=-.5
  assert.deepEqual(trainContact(player,{cars:[],passingCars:[other]}),{car:1,side:1})
  assert.equal(trainContact(player,player),undefined)
  assert.equal(trainContact(player),undefined)
})

test('separate levels, adjacent roads and gaps at couplers do not count as body overlap',()=>{
  const car=coach(),other=coach()
  const player={...metro,cars:[car]},traffic={cars:[other]}
  new Scene().add(car,other)
  for(const y of [-5,5]){
    other.position.set(0,y,0)
    other.rotation.y=Math.PI/2
    assert.equal(trainContact(player,traffic),undefined)
  }
  other.position.set(0,0,19.9)
  other.rotation.y=Math.PI
  assert.equal(trainContact(player,traffic),undefined)
  car.rotation.set(.03,.76,.09,'YXZ')
  other.rotation.copy(car.rotation)
  other.position.set(3.86,0,7).applyQuaternion(car.quaternion)
  assert.equal(trainContact(player,traffic),undefined)
  other.position.set(.1,0,7).applyQuaternion(car.quaternion)
  assert.deepEqual(trainContact(player,traffic),{car:0,side:1})
})

test('a hidden or transparent shell and its remaining fittings cannot cause a contact',()=>{
  const car=coach(),other=coach(),group=new Group()
  const player={...metro,cars:[car]},traffic={cars:[other]}
  new Scene().add(car,group)
  group.add(other)
  const body=other.children[0]
  const sign=body.clone()
  sign.material=new MeshBasicMaterial({name:'Rolling stock / atlas'})
  other.add(sign,new Mesh(new BoxGeometry(2,2,2),new MeshBasicMaterial()))
  assert.deepEqual(trainContact(player,traffic),{car:0,side:1})
  for(const item of [car,group,other,body,body.material]){
    item.visible=false
    assert.equal(trainContact(player,traffic),undefined)
    item.visible=true
  }
  body.material.transparent=true
  assert.equal(trainContact(player,traffic),undefined)
  body.material.transparent=false
  body.material.opacity=0
  assert.equal(trainContact(player,traffic),undefined)
  body.material.opacity=1
  group.removeFromParent()
  assert.equal(trainContact(player,traffic),undefined)
})

test('KTX-Eum uses the actual long end car and ignores hidden cars',()=>{
  const model=makeIntercity('eum'),car=coach(),player={...metro,cars:[car]}
  const intercity={activeTrains:[model]}
  new Scene().add(car,...model.cars)
  for(const other of model.cars)other.visible=false
  const lead=model.cars[0]
  lead.visible=true
  lead.rotation.y=Math.PI
  lead.position.z=-24
  assert.equal(trainContact(player,undefined,intercity),undefined)
  lead.position.z=-22
  assert.deepEqual(trainContact(player,undefined,intercity),{car:0,side:1})
  model.dispose()
})

test('opposing metro bodies stay clear through bends and track spacing changes',()=>{
  for(const [key,dir,d] of [['K1S',1,99020],['K7',1,34364],['K3',-1,17628],['K5',-1,16896]]){
    const c=course(key,dir),spec=c.line.train
    const car=coach(spec),other=coach(spec)
    const player={...spec,cars:[car]},traffic={cars:[other]}
    new Scene().add(car,other)
    const opposite=v=>c.place(v,gapAt(c,v)*c.layoutSign(v))
    const q=opposite(d),f=opposite(d+6),r=opposite(d-6)
    other.position.set(q.x,q.y,q.z)
    other.rotation.set(-q.pitch,Math.atan2(f.x-r.x,f.z-r.z),-q.roll,'YXZ')
    for(const fraction of [0,-.45,.45,-.94,.94]){
      place(car,c.coach(d+spec.length*fraction))
      assert.equal(trainContact(player,traffic),undefined,key+' '+fraction)
    }
  }
})

test('the scheduled 801 service passes Jungnang without hitting the metro',async()=>{
  const c=course('Kc',-1),spec=c.line.train,scene=new Scene()
  const intercity=new IntercityTraffic(scene,c)
  await intercity.open()
  const position=c.stations.find(s=>s.stop.code==='K119').d
  const player={...spec,cars:Array.from({length:spec.count},(_,i)=>{
    const car=coach(spec)
    scene.add(car)
    place(car,c.coach(position+c.halfTrain-(i+.5)*spec.length))
    return car
  })}
  assert.ok(player.cars.length)
  let seen=false
  for(let serviceTime=19894.85;serviceTime<19920;serviceTime+=.3){
    intercity.update({position,serviceTime,plan:{service:{day:0}}})
    for(const train of intercity.activeTrains)if(train.cars.filter(car=>car.visible).length===6)seen=true
    assert.equal(trainContact(player,undefined,intercity),undefined)
  }
  assert.ok(seen)
  intercity.dispose()
})
