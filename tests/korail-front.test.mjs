import {test} from 'node:test'
import assert from 'node:assert/strict'
import {getTrainSpec,lineOneCars,lineOneTail} from '../src/train/fleet.ts'

test('Line 1 keeps distinct cab numbers with the same set ID on both ends',()=>{
  const pairs={312025:'312925',312014:'312914',311047:'311947',5111:'5011'}
  for(const id of lineOneCars){
    for(const route of ['K1','K1X']){
      const train=getTrainSpec(route,id)
      assert.equal(train.number,id)
      assert.equal(lineOneTail(train.number),pairs[id])
      assert.equal(train.series,id==='5111'?'5000':id.slice(0,3)+'000')
    }
  }
})
