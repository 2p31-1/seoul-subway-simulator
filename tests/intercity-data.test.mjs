import test from 'node:test'
import assert from 'node:assert/strict'
import runs from '../native/metal/src/port/data/intercity-data.json' with {type:'json'}

const byNumber=new Map(runs.map(run=>[run.number,run]))

test('KORAIL 2026-11-03 keeps one service calendar per passenger train number',()=>{
  assert.equal(runs.length,733)
  assert.equal(byNumber.size,runs.length)
  const types={}
  for(const {number,type,days,stops} of runs){
    types[type]=(types[type]??0)+1
    assert.match(number,/^\d+$/)
    assert.match(days,/^[1-7]+$/)
    assert.equal([...new Set(days)].sort().join(''),days)
    assert.ok(stops.length>=2)
    let previous=0
    for(const [name,t] of stops){
      assert.ok(name&&name!=='서울'&&name!=='판교(경기)')
      assert.ok(Number.isInteger(t)&&t%15===0&&t>previous&&t<27*3600,number+' '+name)
      previous=t
    }
  }
  assert.deepEqual(types,{'무궁화호':68,'ITX-새마을':46,KTX:199,'KTX-산천':314,'KTX-이음':96,'KTX-청룡':10})
  assert.equal(byNumber.get('1172').days,'12345')
  assert.equal(byNumber.get('315').days,'1567')
  assert.equal(byNumber.get('9021').days,'67')
  assert.equal(byNumber.get('21').days,'1234567')
})

test('Conventional services retain exact stops and roll past midnight',()=>{
  const itx=byNumber.get('1001')
  assert.equal(itx.type,'ITX-새마을')
  assert.deepEqual(itx.stops.slice(0,3),[['서울역',21240],['영등포',22050],['수원',23460]])
  assert.deepEqual(byNumber.get('1024').stops.slice(-2),[['영등포',85920],['서울역',86520]])
  assert.equal(byNumber.get('1181').type,'무궁화호')
  assert.deepEqual(byNumber.get('1181').stops[3],['오산',67395])
  assert.deepEqual(byNumber.get('1271').stops.slice(0,2),[['용산',19920],['영등포',20550]])
  assert.ok(!byNumber.has('1202')) // Janghang Saemaeul, not ITX-Saemaeul
})

test('KTX stop patterns distinguish Gwangmyeong, Suwon and nonstop sections',()=>{
  assert.deepEqual(byNumber.get('1').stops,[['서울역',18780],['광명',19920],['대전',22440]])
  assert.deepEqual(byNumber.get('121').stops,[['서울역',29520],['영등포',30180],['수원',31590],['대전',35820]])
  assert.equal(byNumber.get('21').type,'KTX-청룡')
  assert.deepEqual(byNumber.get('21').stops,[['행신',30600],['서울역',32280],['대전',35520]])
  assert.equal(byNumber.get('201').type,'KTX-산천')
  assert.deepEqual(byNumber.get('201').stops,byNumber.get('251').stops)
  assert.notEqual(byNumber.get('201').line,byNumber.get('251').line)
  assert.equal(byNumber.get('731').type,'KTX-이음')
  assert.deepEqual(byNumber.get('731').stops.slice(0,2),[['판교',30120],['부발',32010]])
  assert.deepEqual(byNumber.get('801').stops.slice(0,3),[['서울역',18360],['청량리',19620],['상봉',20010]])
})
