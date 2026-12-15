import {test} from 'node:test'
import assert from 'node:assert/strict'
import {getTrainSpec} from '../src/train/fleet.ts'
import {lineFiveCar,lineFiveLead,lineFiveCollector,lineFiveBench,lineFiveSeats} from '../src/train/line5.ts'

const stops=(...names)=>names.map(name=>({name}))

test('set 501 keeps the same car identities when a Line 5 service reverses',()=>{
  for(const key of ['K5','K5M']){
    const spec=getTrainSpec(key)
    const destination=key==='K5M'?'마천':'하남검단산'
    const list=stops('방화','천호','강동',destination)
    assert.equal(spec.number,'5101')
    assert.equal(spec.series,'5000')
    assert.equal(spec.count,8)
    assert.equal(lineFiveLead(list,list,destination),'5101')
    assert.equal(lineFiveLead(list,undefined,'방화'),'5001')
    assert.equal(lineFiveLead(list,list.slice(1).reverse(),'천호'),'5001')
    const reverse=getTrainSpec(key,'5001')
    const numbers=Array.from({length:8},(_,i)=>lineFiveCar(spec.number,i))
    assert.deepEqual(numbers,['5101','5201','5301','5401','5501','5601','5701','5001'])
    numbers.forEach((car,i)=>{
      assert.equal(car,lineFiveCar(reverse.number,7-i))
      assert.equal(lineFiveCollector(spec.number,i),i===1||i===5)
      assert.equal(lineFiveCollector(reverse.number,7-i),i===1||i===5)
    })
  }
  assert.equal(getTrainSpec('K6').number,'6017')
  assert.equal(getTrainSpec('K1','311047').number,'311047')
})

test('Woojin six-seat bays stay clear of the door pockets and preserve wider end inserts',()=>{
  const spec=getTrainSpec('K5')
  const {ordinary,pregnant,accessible,priority}=lineFiveSeats
  for(let j=0;j<3;j++){
    const a=spec.doors[j]+spec.doorWidth/2+.111,b=spec.doors[j+1]-spec.doorWidth/2-.111
    const seats=lineFiveBench(a,b)
    assert.equal(seats.length,6)
    assert.ok(seats[0].from>a&&seats[5].to<b)
    seats.forEach(({from,to,color},i)=>{
      const pink=j===1&&(i===0||i===5)
      assert.ok(Math.abs((to-from)-(pink?.53:.48))<1e-8)
      assert.equal(color,pink?pregnant:j===1?accessible:ordinary)
    })
  }
  assert.deepEqual(lineFiveBench(7.85,9.62).map(s=>s.color),Array(3).fill(priority))
})
