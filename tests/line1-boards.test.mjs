import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {boardEnglish,line1Boards} from '../src/seoul/line1-boards.ts'
import {hangGuide} from '../src/scene/stations/direction-boards.ts'

const db=JSON.parse(readFileSync('public/data/seoul.json','utf8'))
const lines={K1:db.K1.stops,K1S:db.K1S.stops}
function course(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}

test('Line 1 boards name stations the trains still have ahead',()=>{
  for(const [key,stops] of Object.entries(lines)){
    const order=stops.map(s=>s[1]??s.name),codes=stops.map(s=>s[0]??s.code)
    const fold=name=>({서울:'서울역'}[name]??name)
    codes.forEach((code,i)=>{
      for(const dir of [1,-1]){
        const board=line1Boards(code,dir,'2')
        if(!board)continue
        assert.equal(board.near.number,'2')
        if(dir>0?i===codes.length-1:!i){
          assert.deepEqual(board.near.names,line1Boards(code,-dir).near.names)
          continue
        }
        for(const name of board.near.names){
          assert.ok(boardEnglish(name),`${name} has no romanisation`)
          const at=order.indexOf(fold(name))
          // Branch destinations are not on every route.
          if(at>=0)assert.ok((at-i)*dir>0,`${code} ${dir}: ${name}`)
        }
      }
    })
  }
  assert.equal(line1Boards('126',1),undefined)
  assert.equal(line1Boards('239',1),undefined)
  assert.deepEqual(line1Boards('144',-1,'1').far,{names:['급행열차 통과선'],number:'2'})
  assert.deepEqual(line1Boards('103',1,'3').far.number,'4')
})

test('arrows point to the track from both faces and either direction',()=>{
  for(const dir of [1,-1]){
    const c=course('K1',dir),st=c.stations.find(s=>s.stop.code==='150'),faces=[]
    const b={course:c,box(){},face:(key,d,x,y,w,h,yaw)=>faces.push({key,d,x,yaw})}
    for(const side of [1,-1])hangGuide(b,{near:['near-left','near-right'],far:['far-left','far-right']},st.d,side*7,8,side,3,4,0)
    assert.equal(faces.length,8)
    for(const f of faces){
      const near=f.key.startsWith('near'),apron=Math.sign(f.x)
      const track=(near?-apron:apron)*c.layoutSign(st.d)   // world side of its track
      const viewer=f.yaw?-1:1                              // yaw 0 is read looking along the course
      assert.equal(f.key.endsWith('right'),track*viewer>0,JSON.stringify(f))
      assert.ok(near===(Math.abs(f.x)<7))
    }
  }
})
