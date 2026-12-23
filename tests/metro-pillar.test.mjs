import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {metroPillar} from '../src/scene/stations/metro-pillar.ts'

// Records what a sheet writes, and where its arrow points.
function read(panel,side,prev,next){
  const words=[],arrows=[],at=[]
  const p=new Proxy({},{get:(_,k)=>k==='fillText'?(t,x)=>words.push([t,x]):k==='scale'?x=>arrows.push(Math.sign(x)):()=>{},set:()=>true})
  const old=globalThis.Path2D;globalThis.Path2D=class{}
  try{panel.paint(p,side,prev,next)}finally{globalThis.Path2D=old}
  return {words,arrows,at}
}

test('column sheets of Lines 5 and 6 name both neighbours and point towards the next one',()=>{
  let seen=0
  for(const route of ['K5','K5M','K6'])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    c.stations.forEach((st,i)=>{
      const panel=metroPillar(plan.line,st);if(!panel)return
      seen++
      const prev=c.stations[i-1]?.stop,next=c.stations[i+1]?.stop
      for(const side of [1,-1]){
        const {words,arrows}=read(panel,side,prev,next),find=s=>words.find(([t])=>t.replaceAll(' ','')===s.name)
        assert.ok(find(st.stop),st.stop.name)
        if(next){assert.deepEqual(arrows,[side],st.stop.name);assert.ok((find(next)[1]-panel.px/2)*side>0,st.stop.name)}
        if(prev&&next&&prev.name!==next.name)assert.ok((find(prev)[1]-panel.px/2)*side<0,st.stop.name)
      }
    })
  }
  assert.ok(seen>150,String(seen))
})

test('Sinnae and the Hanam extension have no column sheet',()=>{
  const line=code=>({code})
  for(const [route,id] of [['K6','648'],['K5','554'],['K5','558'],['K7','711']])assert.equal(metroPillar(line(route),{stop:{code:id,name:'',en:''}}),undefined,id)
  assert.ok(metroPillar(line('K5M'),{stop:{code:'P549',name:'둔촌동',en:''}}))
})
