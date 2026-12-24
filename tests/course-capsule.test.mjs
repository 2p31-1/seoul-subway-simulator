import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {expressPlaque} from '../src/scene/stations/express-plaques.ts'

test('노란 띠 위 역명판은 이웃 역을 띠에 적고 글자가 겹치지 않는다',t=>{
  const old=globalThis.Path2D;globalThis.Path2D=class{};t.after(()=>{globalThis.Path2D=old})
  const {plan,tracks}=departure(db,'Kd',0,1),stops=new Course(plan.line,1,tracks).line.stops
  for(const code of ['K215','K216','K218','K219','K220'])for(const side of [-1,1]){
    const i=stops.findIndex(s=>s.code===code),panel=expressPlaque({code:'Kd'},stops[i]),words=[]
    assert.equal(panel.width,6,code)
    panel.paint(new Proxy({fillText:(value,x,y,w)=>words.push([value,x,y,w])},{get:(o,k)=>o[k]??(()=>{}),set:()=>true}),side,stops[i-1],stops[i+1])
    const x=value=>words.find(w=>w[0].replaceAll(' ','')===value)[1]
    assert.equal(Math.sign(x(stops[i+1].name)-1024),side,code)
    assert.equal(Math.sign(x(stops[i-1].name)-1024),-side,code)
    for(const [value,at,,w] of words)assert.ok(at-w/2>0&&at+w/2<2048,code+value)
    for(const [a,ax,,aw] of words)if(ax<1024-300||ax>1024+300)assert.ok(ax+aw/2<640||ax-aw/2>1390,code+a)
  }
})
