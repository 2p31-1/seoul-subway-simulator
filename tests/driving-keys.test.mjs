import {test} from 'node:test'
import assert from 'node:assert/strict'
import {nextNotch,NotchHold} from '../src/seoul/driving-keys.ts'

test('center advances one detent from either side without crossing coast',()=>{
  for(const layout of ['single','twin'])for(let n=-9;n<=5;n++){
    assert.equal(nextNotch(n,'center',layout),n-Math.sign(n))
    let current=n
    for(let i=0;i<11;i++)current=nextNotch(current,'center',layout)
    assert.equal(current,0)
  }
})
test('separate master and brake handles interlock and full service never becomes EB',()=>{
  assert.equal(nextNotch(-2,'masterUp','twin'),-2)
  assert.equal(nextNotch(-2,'masterUp','single'),-1)
  assert.equal(nextNotch(0,'masterDown','twin'),0)
  assert.equal(nextNotch(0,'masterDown','single'),-1)
  for(const layout of ['single','twin']){
    assert.equal(nextNotch(3,'applyBrake',layout),-1)
    assert.equal(nextNotch(-1,'releaseBrake',layout),0)
    assert.equal(nextNotch(0,'releaseBrake',layout),0)
    for(const k of ['applyBrake','brake','masterDown']){
      assert.equal(nextNotch(-8,k,layout),-8)
      assert.equal(nextNotch(-9,k,layout),-9)
    }
  }
})
test('quick taps, OS repeats, competing holds, blur and end stops',t=>{
  t.mock.timers.enable({apis:['setTimeout']})
  const hold=new NotchHold()
  const step=ms=>t.mock.timers.tick(ms)
  let n=0
  const down=(key,k)=>hold.press(key,()=>n=nextNotch(n,k,'single'))
  down('z','masterUp')
  step(90)
  down('z','masterUp')
  hold.release('z')
  step(700)
  assert.equal(n,1)
  down('z','masterUp')
  step(309)
  assert.equal(n,2)
  step(1)
  assert.equal(n,3)
  step(135)
  assert.equal(n,4)
  down('a','center')
  hold.release('z')
  assert.equal(n,3)
  step(310)
  step(135)
  step(135)
  step(135)
  assert.equal(n,0)
  down('pointer3','brake')
  hold.release()
  step(1000)
  assert.equal(n,-1)
})
