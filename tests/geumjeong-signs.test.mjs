import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {signs} from '../src/scene/signs.ts'
import {makeCanvas,pathClass} from '../native/metal/js/host/canvas.js'

globalThis.document={documentElement:{lang:'ko'},createElement:()=>makeCanvas()}
globalThis.Path2D=pathClass()
const net=seoulNetwork(db)
function panels(code,dir,name,layout){
  const {plan,tracks}=departure(db,code,dir===1?0:db[code].stops.length-1,dir)
  const course=new Course(plan.line,dir,tracks)
  const st=course.stations.find(s=>s.stop.name===name)
  if(layout)st.layout=layout
  const images=new Map(),jobs=[]
  const labels=signs({
    sign(key,map){images.set(key,map.image)},
    material:key=>images.get(key),has:key=>images.has(key)
  },course,st,net,jobs)
  for(const f of jobs)f()
  const ops=key=>images.get(key).recorder.log
  const words=key=>ops(key).filter(op=>op[0]==='fillText').map(op=>op[1])
  return {words,ops,labels,next:course.stations[st.index+1].stop.name}
}

for(const code of ['K1S','K1D','K4'])for(const dir of [1,-1]){
  test('Geumjeong platform numbers, paired destinations and door strips '+code+' '+dir,()=>{
    const {words,ops,labels,next}=panels(code,dir,'금정')
    const near=code==='K4'?(dir===1?4:1):(dir===1?3:2)
    assert.equal(next,['범계','명학','군포','산본'][near-1])
    assert.equal(labels.geumjeong.length,4)
    assert.deepEqual(words(labels.geumjeongSos),['SOS','비상통화'])
    const unique=new Set()
    for(const [i,{left,right,name,header}] of labels.geumjeong.entries()){
      const id=(i===0||i===3)?'443':'P149'
      for(const key of [name,header]){
        unique.add(key)
        assert.ok(words(key).includes(id))
        const stations=words(key).filter(w=>['범계','명학','군포','산본'].includes(w))
        const order=[['산본','군포','명학','범계'][i],['범계','명학','군포','산본'][i]]
        assert.deepEqual(stations,id==='443'?order:order.reverse())
        const arrow=ops(key).find(op=>op[0]==='lineTo')
        assert.equal(arrow[1],id==='443'?927:33)
      }
      for(const [key,side] of [[left,-1],[right,1]]){
        unique.add(key)
        assert.ok(words(key).includes(String(i+1)))
        assert.ok(words(key).includes(['불암산','청량리(급행)','신창','오이도'][i]))
        assert.equal(ops(key).some(op=>op[0]==='roundRect'),i!==1)
        const start=ops(key).find(op=>op[0]==='moveTo')[1]
        const end=ops(key).find(op=>op[0]==='lineTo')[1]
        assert.equal(Math.sign(end-start),side)
      }
    }
    assert.equal(unique.size,16)
  })
}
test('Only the interchange uses the four sets of signs',()=>{
  assert.equal(panels('K4',1,'범계').labels.geumjeong,undefined)
  assert.equal(panels('K1S',-1,'군포').labels.geumjeong,undefined)
  assert.equal(panels('K1S',1,'금정','side').labels.geumjeong,undefined)
})
