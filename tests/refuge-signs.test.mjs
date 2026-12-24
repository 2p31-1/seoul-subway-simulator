import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {signs} from '../src/scene/signs.ts'

const db=JSON.parse(readFileSync('public/data/seoul.json','utf8')),net=seoulNetwork(db)
const recorder=()=>{
  const words=[]
  return new Proxy({words},{get:(o,k)=>k==='words'?words:k==='fillText'?(value,x)=>words.push({value,x}):k==='measureText'?()=>({width:10}):k in o?o[k]:()=>({addColorStop(){}}),set:()=>true})
}

test('refuge islands keep their direction on the rear edge',t=>{
  const old=[globalThis.Path2D,globalThis.document]
  globalThis.Path2D=class{}
  globalThis.document={documentElement:{lang:'ko'},createElement:()=>{const ctx=recorder();return {getContext:()=>ctx}}}
  t.after(()=>[globalThis.Path2D,globalThis.document]=old)
  for(const [route,name] of [['Kc','백마'],['Kf','마석'],['Kc','도농']])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:net[route].stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    const st=c.stations.find(s=>s.stop.name===name),materials=new Map(),jobs=[]
    const labels=signs({sign:(key,map)=>materials.set(key,{map}),material:key=>materials.get(key)},c,st,net,jobs)
    for(const paint of jobs)paint()
    const next=c.stations[st.index+1].stop.name,side=c.doorSide(st)
    const at=(key,word)=>materials.get(key).map.image.getContext('2d').words.find(w=>w.value.replaceAll(' ','')===word)?.x
    // Ahead lies on opposite hands of the two edges.
    assert.equal(Math.sign(at(labels.header,next)-384),side)
    assert.equal(Math.sign(at(labels.refugeHeaders[0],next)-384),-side)
    assert.notEqual(labels.nameFor(false,true),labels.nameFor(true))
  }
})
