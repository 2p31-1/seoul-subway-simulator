import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {openStation,belowConcourse} from '../src/scene/openStation.ts'
import {incheon2} from '../src/scene/stations/incheon2.ts'
import {stationPlaque} from '../src/scene/station-plaques.ts'
import {gapAt} from '../src/scene/way.ts'

const kinds={I201:'shell',I202:'shell',I207:'deck',I208:'deck',I226:'hall'}
const labels={exit:'exit',led:'led',platform:'platform',nameFor:far=>far?'other':'here'}

function draw(code,dir){
  const {plan,tracks}=departure(db,'Kb',dir===1?0:db.Kb.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code===code)
  const gap=gapAt(c,st.d),e=st.edge
  const aprons=[{left:-e-st.width,right:-e,fence:-1},{left:gap+e,right:gap+e+st.width,fence:1}]
  const b=new Batch(c,{material:()=>({}),has:()=>false,set(){}})
  const boxes=[],faces=[],sweeps=[]
  b.box=(...args)=>boxes.push(args)
  b.face=(...args)=>faces.push(args)
  b.sweep=(...args)=>sweeps.push(args)
  openStation(b,st,aprons,labels,c.line.train.floor-.026,gap,()=>{})
  return {b,c,st,gap,boxes,faces,sweeps}
}

test('the elevated stations of Incheon Line 2 keep clear of both tracks and mirror with the direction',()=>{
  for(const [code,kind] of Object.entries(kinds)){
    const counts=[]
    for(const dir of [1,-1]){
      const {c,st,gap,boxes,faces,sweeps}=draw(code,dir)
      assert.equal(incheon2(c,st),kind)
      assert.ok(st.outside&&belowConcourse(st),code)
      const limit=c.line.train.height+.16
      for(const [key,d,x,y,w,h] of boxes){
        if(y-h/2>limit||y+h/2<0)continue
        for(const axis of [0,gap])assert.ok(Math.abs(x-axis)-w/2>=1.4,code+' '+key+' at '+(d-st.d))
      }
      for(const [key,,,profile] of sweeps){
        if(!Array.isArray(profile))continue
        for(const [x,y] of profile)if(y>.1&&y<limit)
          for(const axis of [0,gap])assert.ok(Math.abs(x-axis)>=1.4,code+' '+key+' '+x+','+y)
      }
      for(const key of ['here','other']){
        const boards=faces.filter(([name])=>name===key)
        assert.equal(boards.length,2)
        for(const [,,x,,width,height,yaw] of boards){
          assert.equal(Math.sign(x-gap/2),key==='here'?st.side:-st.side)
          assert.ok(yaw*(x-gap/2)<0)
          const plate=stationPlaque(c.line,st)
          assert.ok(Math.abs(width/height-plate.px/plate.py)<.01)
        }
      }
      assert.equal(faces.filter(([key])=>key==='exit').length,4)
      counts.push([boxes.length,faces.length,sweeps.length])
    }
    assert.deepEqual(counts[0],counts[1])
  }
})

test('nothing on the platforms of Incheon Line 2 stands inside a pier or another fitting',()=>{
  for(const code of Object.keys(kinds))for(const dir of [1,-1]){
    const {c,st,gap,boxes}=draw(code,dir),f=c.line.train.floor-.026
    // Seats, name panels, machines and the piers by the wall.
    const items=boxes.filter(([key,,,y,w,h,l])=>
      key==='paint'&&h===.07&&l===1.9||key==='rubber'&&h===2.4||key==='paint'&&(l===.96||l===.9)&&h>1.8||key==='base'&&l===.86)
    assert.ok(items.length>=12,code)
    for(const [i,a] of items.entries())for(const o of items.slice(i+1)){
      const apart=Math.abs(a[1]-o[1])-(a[6]+o[6])/2,beside=Math.abs(a[2]-o[2])-(a[4]+o[4])/2
      assert.ok(apart>-.001||beside>-.001,code+' '+(a[1]-st.d)+' and '+(o[1]-st.d))
    }
    assert.ok(items.every(([,,x])=>Math.abs(x-gap/2)>st.edge+gap/2+2))
    assert.ok(items.every(([,,,y])=>y>f))
  }
})
