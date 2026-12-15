import assert from 'node:assert/strict'
import {test} from 'node:test'
import {getTrainSpec} from '../src/train/fleet.ts'
import {adjacentTrains,metroTgis,trafficDisplay,runCard} from '../src/train/metro-display.ts'

function panel(){
  const words=[],marks=[]
  return new Proxy({
    words,marks,
    fillText(text){words.push(text)},
    fillRect(x,y,w,h){if(this.fillStyle==='#ffcea9')marks.push({x,y,w,h})}
  },{get:(obj,key)=>obj[key]??(()=>{})})
}

test('location tablet orders same-direction trains across the City Hall seam in either direction',()=>{
  const d={stations:Array(43),position:42.7,dir:1,others:[
    {number:'forward',position:.25,dir:1},{number:'far',position:3,dir:1},
    {number:'back',position:41,dir:1},{number:'opposite',position:42.75,dir:-1}]}
  const pair=adjacentTrains('K2',d)
  assert.equal(pair.ahead.number,'forward')
  assert.equal(pair.behind.number,'back')
  d.dir=-1
  const reverse=adjacentTrains('K2',d)
  assert.equal(reverse.ahead,undefined)
  assert.equal(reverse.behind.number,'opposite')
  assert.equal(adjacentTrains('K2D',d).ahead,undefined)
})

test('loop marker direction overrides inbound direction and distinguishes timetable stops from running trains',()=>{
  const d={dir:-1,markerDir:1,position:2.1,stations:['응암','역촌','불광','독바위','연신내','구산','응암','새절','증산'],
    stopped:false,delaySeconds:74,now:86405,number:'S6101',others:[
      {number:'S6102',dir:1,position:1,stopped:true},
      {number:'S6103',dir:1,position:4.25,stopped:false},
      {number:'S6104',dir:-1,position:7,stopped:true}]}
  const p=panel()
  trafficDisplay(p,'K6',d)
  for(const s of ['00:00:05','지연 1분 14초','독바위 방면','역촌 정차','구산 방면','S6102','S6103'])
    assert.ok(p.words.includes(s),s)
  assert.ok(!p.words.includes('S6104'))
})

test('TGIS and the paper schedule stay on the delayed visit including after midnight',()=>{
  const calls=[{name:'응암',arrival:86395,departure:86415},{name:'응암',arrival:87200,departure:87220}]
  const d={number:'S6101',calls,callIndex:0,now:87230,dir:1,ato:false}
  const screen=panel()
  metroTgis(screen,getTrainSpec('K6'),'응암','',0,-9,0,1,true,d)
  for(const s of ['도착 23:59:55','출발 00:00:15','오른쪽 열림','비상제동'])assert.ok(screen.words.includes(s),s)
  assert.ok(!screen.words.includes('출발 00:13:40'))
  const card=panel()
  runCard(card,d,'응암','K6')
  assert.deepEqual(card.marks,[{x:6,y:119,w:292,h:28}])
})

test('free-driving card uses actual itinerary numbers and leaves out schedule columns',()=>{
  const itinerary=Array.from({length:22},(_,i)=>'역'+i)
  const p=panel()
  runCard(p,{number:'2017',calls:[],itinerary,callIndex:21,dir:-1},'역21','K2')
  assert.equal(p.marks[0].y,119+15*28)
  for(const s of ['순번','22','역21'])assert.ok(p.words.includes(s),s)
  for(const s of ['도  착','출  발','—','역5'])assert.ok(!p.words.includes(s),s)
})
