import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {heading} from '../src/scene/stations/incheon1-guide.ts'
import {bound} from '../src/scene/stations/incheon2-guide.ts'
import {ahead} from '../src/scene/stations/seohae-guide.ts'

const course=(id,dir)=>{
  const {plan,tracks}=departure(db,id,dir===1?0:db[id].stops.length-1,dir)
  return new Course(plan.line,dir,tracks).stations
}
/** The names on a board for trains towards `end`, whichever way the player runs. */
const names=(pick,id,code,end)=>[1,-1].map(dir=>{
  const list=course(id,dir),st=list.find(s=>s.stop.code===code)
  return pick(list,st,list.at(-1).stop.name===end).map(s=>s.name).join(' ')
})
const same=(pick,id,code,end,want)=>{
  for(const got of names(pick,id,code,end))assert.equal(got,want,code)
}

test('Incheon Line 1 boards name the stops in the photographs',()=>{
  const north='검단호수공원',south='송도달빛축제공원'
  same(heading,'Ka','I107',south,'신검단중앙 계양 부평 송도달빛축제공원')
  same(heading,'Ka','I134',north,'캠퍼스타운 부평 검단호수공원')
  same(heading,'Ka','I135',north,'테크노파크 검단호수공원')
  same(heading,'Ka','I138',north,'센트럴파크 부평 검단호수공원')
  same(heading,'Ka','I128',north,'문학경기장 검단호수공원')
  same(heading,'Ka','I108',north,north)
  same(heading,'Ka','I139',south,'')
})

test('Incheon Line 2 boards put the end of the line next to the arrow',()=>{
  same(bound,'Kb','I212','검단오류','검단오류 검암 가정')
  same(bound,'Kb','I220','검단오류','검단오류 시민공원')
  same(bound,'Kb','I222','운연','운연 모래내시장')
  same(bound,'Kb','I202','검단오류','검단오류')
  same(bound,'Kb','I227','운연','')
})

test('Seohae Line boards name the next stop, the hubs and the end',()=>{
  for(const list of [course('Ki',1),course('Ki',-1)])for(const near of [true,false]){
    const st=list.find(s=>s.stop.code==='S24'),got=ahead(list,st,near).map(s=>s.name)
    const south=(list.at(-1).stop.name==='원시')===near
    assert.deepEqual(got,south?['선부','초지','원시']:['시흥능곡','김포공항','대곡','일산'],String(near))
  }
})
