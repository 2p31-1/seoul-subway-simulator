import {test} from 'node:test'
import assert from 'node:assert/strict'
import {getTrainSpec} from '../src/train/fleet.ts'
import {cabIndicators,cabLamps,digitalRepeater,metroDesk,runCard} from '../src/train/metro-display.ts'
import {trainMonitor} from '../src/train/tgis.ts'

test('Line 2 simulated panel lights track doors, actual speed and controller',()=>{
  const lit=(...state)=>cabLamps.filter((_,i)=>cabIndicators(...state)[i])
  assert.deepEqual(lit(0,80,0,true,true),['정차'])
  assert.deepEqual(lit(26,80,4,false,false),['출입문 닫힘','역행'])
  assert.deepEqual(lit(81,80,-9,false,false),['비상제동','출입문 닫힘','속도 초과','제동'])
  assert.deepEqual(lit(44,0,-2,false,false),['출입문 닫힘','제동'])
  for(const code of ['K1','K9','Kj','Kn','Kk'])assert.equal(metroDesk(code),false)
})

test('three digital speed digits are zero padded and repeat the rounded LCD speed',()=>{
  function segments(speed){
    const lit=[]
    const p={beginPath(){},lineTo(){},stroke(){lit.push(this.strokeStyle==='#ff3063')}}
    digitalRepeater(p,speed)
    return [0,7,14].map(i=>lit.slice(i,i+7).filter(Boolean).length)
  }
  assert.deepEqual(segments(0),[6,6,6])
  assert.deepEqual(segments(17.7),[6,2,7])
  assert.deepEqual(segments(100),[2,6,6])
})

test('Line 2 branches show one status per actual vehicle and match the selected service',()=>{
  for(const [key,count] of [['K2',10],['K2D',6],['K2S',4]]){
    const words=[]
    const p=new Proxy({fillText(s){words.push(s)}},{get(o,k){return o[k]??(()=>{})}})
    const calls=Array.from({length:8},(_,i)=>({name:'역'+i,arrival:1000+i*100,departure:1020+i*100}))
    const display={calls,number:'S2049',now:1704,ato:true}
    const train=getTrainSpec(key)
    trainMonitor(p,{train,next:'역7',destination:'역7',number:'S2049',speed:0,limit:0,notch:-3,left:1,right:0,stopped:true,now:1704,ato:true})
    assert.equal(words.filter(s=>/^2\d{3}$/.test(s)).length,count)
    assert.equal(words.filter(s=>s==='25').length,count)
    assert.ok(words.includes('S2049'))
    assert.ok(words.includes('ATO'))
    words.length=0
    runCard(p,display,'역7',key)
    for(const c of calls)assert.ok(words.includes(c.name))
    assert.ok(words.includes('00:28:40'))
  }
})
