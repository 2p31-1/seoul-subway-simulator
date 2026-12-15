import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {BrakeBlend} from '../src/seoul/brake-blend.ts'
import {changeoverSections} from '../src/seoul/changeover.ts'
import {getTrainSpec} from '../src/train/fleet.ts'
import {Simulation} from '../src/simulation.ts'
import {Course} from '../src/course.ts'

const near=(a,b)=>assert.ok(Math.abs(a-b)<1e-8,a+' vs '+b)
function start(key,station,mode='drive'){
  const index=db[key].stops.findIndex(row=>row[1]===station)
  const {plan,tracks}=departure(db,key,index,1)
  return new Simulation(new Course(plan.line,1,tracks),plan,mode)
}

test('Motor car and trailer pressures account for the full requested service brake',()=>{
  for(const key of [...Object.keys(db),'K9X']){
    const train=getTrainSpec(key),blend=new BrakeBlend(train)
    assert.equal(blend.cars.length,train.count,key)
    const motors=blend.cars.filter(c=>c.motor)
    assert.ok(motors.length>0)
    if(train.count>3)assert.ok(motors.length<train.count)
    for(const demand of [.125,.5,1,0])for(const kmh of [42,11,7,4,0]){
      blend.update(.2,demand,kmh,false,true)
      near(blend.regen+blend.air,demand)
      near(blend.cars.reduce((n,c)=>n+c.regen,0)/train.count,blend.regen)
      near(blend.cars.reduce((n,c)=>n+c.bc,0)/train.count/360,blend.air)
      for(const car of blend.cars){
        if(!car.motor||kmh<=4)assert.equal(car.regen,0)
        if(car.motor&&kmh>=11&&demand>0)assert.ok(car.regen>0)
        assert.ok(car.mr>=810&&car.mr<=900)
      }
    }
  }
})

test('Cutting regeneration out shifts effort to air and persists until explicitly restored',()=>{
  const s=start('K2','시청'),b=s.brakes
  s.useDoor();s.step(4.5);s.setNotch(5);s.step(13);s.setNotch(-4)
  assert.ok(b.regen>0&&b.air>0)
  assert.ok(b.cars[1].motor&&!b.cars[0].motor)
  assert.ok(b.cars[1].bc<b.cars[0].bc)
  s.toggleRegen()
  assert.equal(b.regen,0)
  assert.equal(b.air,.5)
  assert.ok(b.cars.every(c=>c.bc===180&&c.regen===0))
  s.setNotch(0);s.step(.3);s.setNotch(-5)
  assert.ok(b.cutOut&&b.regen===0)
  s.switchMode();s.toggleRegen();s.switchMode()
  assert.ok(b.cutOut)
  s.setNotch(-4);s.toggleRegen()
  assert.ok(!b.cutOut&&b.regen>0)
  s.setNotch(-9)
  assert.ok(b.air===1&&b.regen===0)
  assert.ok(b.cars.every(c=>c.bc===440&&c.regen===0))
  s.step(1);s.setNotch(0)
  assert.ok(b.cars.every(c=>c.bc===0))
})

test('A neutral section temporarily suppresses regeneration independently of cut-out',()=>{
  const s=start('K4','남태령'),b=s.brakes
  const cut=changeoverSections(s.course).find(c=>c.power)
  s.useDoor();s.step(4.5);s.setNotch(5)
  s.position=cut.start-3;s.speed=18;s.step(.05)
  s.switchPower();s.setNotch(-2)
  assert.ok(b.regen>0)
  s.step(1)
  assert.ok(s.changeover.neutral&&!b.cutOut)
  assert.equal(b.regen,0)
  assert.equal(b.air,.25)
  s.step(4)
  assert.ok(!s.changeover.neutral&&b.regen>0&&!b.cutOut)
})

test('Automatic braking keeps the same stop with regeneration available or cut out',()=>{
  const runs=[false,true].map(cut=>{
    const s=start('K5','방화')
    if(cut)s.toggleRegen()
    s.useDoor();s.step(4.5);s.operateATO()
    let peak=0
    while(s.phase!=='stopped'&&s.elapsed<300){
      s.step(.2)
      peak=Math.max(peak,s.brakes.regen)
    }
    assert.equal(s.phase,'stopped')
    assert.equal(s.brakes.cutOut,cut)
    assert.equal(peak>0,!cut)
    assert.ok(s.brakes.air>0&&s.brakes.regen===0)
    assert.ok(!s.results[0].corrected)
    return s.results[0]
  })
  assert.deepEqual(runs[0],runs[1])
})
