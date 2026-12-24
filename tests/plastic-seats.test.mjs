import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import rows from '../native/metal/src/port/data/plastic-seats.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {plasticSeats,ringRadius} from '../src/scene/stations/plastic-seats.ts'

function build(route,id,dir){
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code===id)
  const m=new Station(c,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{})
  const seats=[],poles=[],place=m.batch.place,pole=m.batch.pole
  m.batch.place=function(shape,key,d,x,y,...rest){if(shape.attributes?.position.count===24&&key==='paint'&&shape.index.count===90)seats.push({d,x,y});return place.call(this,shape,key,d,x,y,...rest)}
  m.batch.pole=function(key,d,x,y,r,h,c){poles.push({key,d,x,y,r,h});return pole.call(this,key,d,x,y,r,h,c)}
  m.platform();m.furniture()
  return {m,st,seats,poles}
}

test('listed stations match the platform type of the game',()=>{
  for(const row of rows)if(row.ring)for(const id of row.ids){
    const {st}=build(row.route,id,1)
    assert.ok(st.side>0,row.route+id)
  }
  assert.equal(plasticSeats('K3','328'),undefined)
})
for(const [route,id] of [['K3','326'],['K4','424']])for(const dir of [1,-1])
  test(`rings at ${route} ${id} ${dir} keep both platform edges and the stairs open`,()=>{
    const {m,st,seats}=build(route,id,dir)
    assert.ok(seats.length>=16&&seats.length%8===0)
    const [{left,right}]=m.aprons
    for(const {d,x} of seats){
      // The yellow warning strip and one passenger fit beside every ring.
      assert.ok(x-left>1.3&&right-x>1.3,`${x} in ${left}..${right}`)
      assert.ok(d<st.d-9.5||d>st.d+2)
    }
    assert.ok(ringRadius(.48)<1.1)
  })
