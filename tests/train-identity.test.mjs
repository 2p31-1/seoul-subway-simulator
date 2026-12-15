import {test} from 'node:test'
import assert from 'node:assert/strict'
import {getTrainSpec,metroCar,rearNumber} from '../src/train/fleet.ts'
import {placard,printing} from '../src/train/printing.ts'

const cabs={
  K1:['312025','312925'],K2:['2017','2917'],K2D:['2045','2545'],K2S:['2058','2358'],
  K3:['3016','3916'],K4:['4058','4958'],K5:['5101','5001'],K6:['6017','6117'],
  K7:['7062','7162'],K8:['8017','8117'],K9:['9017','9517'],K9X:['9017','9517'],
  Ka:['1017','1117'],Kb:['2017','2117'],Kc:['321017','321917'],Kd:['351017','351917'],
  Ke:['2823','2123'],KeX:['1101','1801'],Kf:['361004','361904'],Kg:['D017','D117'],
  Kh:['371012','371912'],Ki:['391017','391917'],Kj:['A10','B10'],Kk:['105','105'],
  Kl:['UL114','UL214'],Km:['1117','1217'],Kn:['SL308','SL108'],Ko:['A017','A717'],Kp:['1001A','1001B']
}

test('cab identities match the chosen sets, including both branch lengths and both AREX services',()=>{
  for(const [code,ids] of Object.entries(cabs)){
    const f=getTrainSpec(code)
    assert.deepEqual([f.number,rearNumber(f)],ids,code)
  }
  for(const [lead,rear] of [['5111','5011'],['311047','311947'],['312014','312914']]){
    assert.equal(rearNumber(getTrainSpec('K1S',lead)),rear)
  }
  assert.equal(rearNumber(getTrainSpec('K5','5001')),'5101')
  assert.equal(rearNumber({...getTrainSpec('Ke'),number:'2123'}),'2823')
  assert.equal(getTrainSpec('K2D').body,0xeeeeef)
  assert.equal(getTrainSpec('K2').body,0xc5c1b8)
  const f=getTrainSpec('K8')
  assert.deepEqual(Array.from({length:f.count},(_,i)=>metroCar(f,i)),['8017','8717','8617','8417','8217','8117'])
})

test('rear plate survives the advertising, cab and side label passes',()=>{
  const [x,y,w,h]=placard.tailNumber
  assert.ok(x>=0&&y>=0&&w>0&&h>0&&x+w<=1&&y+h<=1)
  for(const [key,[u,v,s,t]] of Object.entries(placard)){
    if(key!=='tailNumber')assert.ok(x+w<=u||u+s<=x||y+h<=v||v+t<=y,key)
  }
})

// Record labels in the real atlas drawing path, with no browser dependency.
function labels(code,service,run={},destination='서울역',stops=[]){
  const saved=globalThis.document
  const marks=[]
  const ctx=new Proxy({
    fillText(value){marks.push([value,this.fillStyle])},
    measureText(){return {width:30}}
  },{get:(obj,key)=>obj[key]??(()=>{})})
  globalThis.document={documentElement:{lang:'ko'},createElement:()=>({getContext:()=>ctx})}
  try{
    const p=printing(getTrainSpec(code),destination,service,stops,{lowDetail:true,...run},code)
    if(code==='K6')for(let i=0;i<8;i++)p.setCar(i)
    p.atlas.dispose()
    p.display.dispose()
    return marks
  }finally{
    if(saved===undefined)delete globalThis.document
    else globalThis.document=saved
  }
}

test('distant trains retain both cab labels and the correct LED colour and service',()=>{
  for(const [code,ids] of Object.entries(cabs)){
    const texts=labels(code,'K0341',{},'인천공항2터미널').map(([s])=>s)
    for(const id of ids)assert.ok(texts.includes(id),code+' '+id)
  }
  for(const [code,destination,service] of [
    ['K6','#ff9a30','#ff9a30'],['Kd','#ff4936','#c5ee8e'],
    ['Ko','#ff4936','#ffdf48'],['Kp','#ff9a30','#ff4936']
  ]){
    const marks=labels(code,'K0341')
    assert.ok(marks.some(([s,c])=>s==='서울역'&&c===destination),code)
    assert.ok(marks.some(([s,c])=>s==='0341'&&c===service),code)
  }
  const six=labels('K6','6017').map(([s])=>s)
  assert.deepEqual(six.filter(s=>/^6.17$/.test(s)).slice(-8),['6017','6717','6617','6517','6417','6317','6217','6117'])
  for(const [code,type,expected] of [['K9X',undefined,'급행'],['K9','급행','급행'],['K9',undefined,'일반']]){
    assert.ok(labels(code,'9034',{type}).some(([s])=>s===expected))
  }
})

test('Line 2 reads the actual traversal direction even when the route is stored clockwise',()=>{
  const stops=[{code:'201',name:'시청'},{code:'202',name:'을지로입구'},{code:'243',name:'충정로'}]
  const calls=[stops[0],stops[2]]
  assert.ok(labels('K2','2017',{calls},'시청',stops).some(([s])=>s==='외선순환'))
})

test('both cab plates swap on the outer loop and the return trips on both Line 2 branches',()=>{
  for(const [key,first,second] of [['K2','243','201'],['K2D','234-1','234-2'],['K2S','211','211-1']]){
    const stops=[{code:first,name:'A'},{code:second,name:'B'}]
    const [head,tail]=cabs[key]
    for(const reverse of [false,true]){
      const calls=reverse?stops.slice().reverse():stops
      const entries=labels(key,head,{calls},calls[1].name,stops).map(([s])=>s)
      assert.deepEqual(entries.filter(s=>s===head||s===tail).slice(0,2),
        reverse?[tail,head]:[head,tail],key)
    }
  }
})
