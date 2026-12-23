import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {seoulNetwork} from '../src/seoul/network.ts'
import {isKorail,koreanSigns} from '../src/scene/koreanSigns.ts'
import {readings} from '../src/scene/signReadings.ts'

const net=seoulNetwork(db)
test('station boards use the operator of the section, even on through routes',()=>{
  for(const [route,metro,rail] of [['K1','133','134'],['K1S','124','P177'],['K3','319','318'],['K4','434','435']]){
    assert.equal(isKorail(net[route],metro),false)
    assert.equal(isKorail(net[route],rail),true)
  }
  assert.equal(isKorail(net.Kd,'K245'),true)
})
test('station labels use local readings and omit missing aliases',()=>{
  assert.equal(readings['용산'],'龍山   ヨンサン')
  assert.equal(readings['시청'],'市廳   シチョン')
  assert.equal(readings['강남'],'江南   カンナム')
  assert.equal(readings['차량기지임시승강장'],undefined)
})
test('a screen door strip only identifies its station, the way out belongs on the stairs',()=>{
  const stop=net.K1.stops.find(s=>s.name==='노량진')
  const board=koreanSigns(net.K1,{stop},[net.K9])
  const words=[]
  const ctx=new Proxy({fillText:t=>words.push(t)},{get:(o,k)=>o[k]??(()=>{})})
  board.header(ctx)
  assert.deepEqual(words,['136','노량진','Noryangjin'])
  const Path=globalThis.Path2D
  try{
    globalThis.Path2D=class{}
    board.exit(ctx)
    assert.deepEqual(words.slice(-3),['갈아타는 곳','Transfer','9'])
    assert.ok(words.includes('나가는 곳'))
  }finally{if(Path)globalThis.Path2D=Path;else delete globalThis.Path2D}
})
test('Seongnam and Byeollae print the way to the other line beside the way out',()=>{
  const Path=globalThis.Path2D
  try{
    globalThis.Path2D=class{}
    for(const [route,code,other,name] of [['K7','761','Kb','인천2'],['K8','804','Kf','경춘']]){
      const words=[],ctx=new Proxy({fillText:t=>words.push(t)},{get:(o,k)=>o[k]??(()=>{})})
      const stop=net[route].stops.find(s=>s.code===code)
      koreanSigns(net[route],{stop},[net[other]]).exit(ctx)
      for(const word of ['나가는 곳','갈아타는 곳',name])assert.ok(words.includes(word),code+' '+word)
    }
  }finally{if(Path)globalThis.Path2D=Path;else delete globalThis.Path2D}
})
test('Sangbong lists the exits and the lines on the surface on a white board',()=>{
  const Path=globalThis.Path2D
  try{
    globalThis.Path2D=class{}
    const words=[],ctx=new Proxy({fillText:t=>words.push(t)},{get:(o,k)=>o[k]??(()=>{})})
    koreanSigns(net.K7,{stop:net.K7.stops.find(s=>s.code==='720')},[net.Kc]).exit(ctx)
    for(const word of ['출구','1','8','KTX','경의중앙','경춘선'])assert.ok(words.includes(word),word)
  }finally{if(Path)globalThis.Path2D=Path;else delete globalThis.Path2D}
})
