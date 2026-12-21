import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Simulation} from '../src/simulation.ts'
import {bulletin} from '../src/seoul/announcement-scripts.ts'
import {gapAt} from '../src/scene/way.ts'
import {spacing} from '../src/seoul/track-spacing.ts'
import {platformLane} from '../src/scene/boarding.ts'

const code=key=>key==='K4'?'443':'P149'
const index=key=>db[key].stops.findIndex(s=>s[0]===code(key))
function trip(key,dir,booking){
  const origin=booking?booking.run[4][booking.at][0]:index(key)-dir
  const {plan,tracks}=departure(db,key,origin,dir,booking)
  const c=new Course(plan.line,dir,tracks)
  return {c,plan,st:c.stations.find(s=>s.stop.code===code(key))}
}

for(const key of ['K4','K1S','K1D'])for(const dir of [1,-1]){
  test('Geumjeong stopping road, doors and opposing clearance '+key+' '+dir,()=>{
    const {c,plan,st}=trip(key,dir)
    const fourth=key==='K4',side=fourth?1:-1
    assert.equal(c.layoutSign(st.d),1)
    assert.equal(c.doorSide(st),side)
    assert.equal(st.platform,fourth?(dir===1?'4':'1'):(dir===1?'3':'2'))
    const sim=new Simulation(c,plan,'drive')
    assert.match(bulletin('approach',sim).ko,fourth?/오른쪽/:/왼쪽/)
    sim.driverAssist=true
    sim.useDoor();sim.step(4.5);sim.setNotch(5)
    for(let i=0;i<3400&&sim.phase!=='stopped';i++)sim.step(.1)
    assert.equal(sim.phase,'stopped')
    assert.equal(sim.current,st)
    assert.ok(Math.abs(sim.position-st.d)<.02)
    sim.useDoor();sim.step(3)
    assert.equal(sim.left,fourth?0:1)
    assert.equal(sim.right,fourth?1:0)
    for(let id=0;id<8;id++){
      const x=c.doorSide(st)*platformLane([],st.edge,id)
      assert.ok(side*x>st.edge&&side*x<st.edge+st.width)
    }
    sim.useDoor();sim.step(4.5)
    if(fourth){
      assert.ok(sim.changeover.tractionBlocked)
      sim.switchSignal()
      assert.ok(!sim.changeover.tractionBlocked)
    }
    sim.step(1);sim.setNotch(0);sim.setNotch(5);sim.step(.2)
    assert.equal(sim.phase,'driving')
    const gap=gapAt(c,st.d)
    assert.ok(Math.abs(gap-(fourth?35.492:13.9))<1e-6)
    // Use the same six-metre heading sample as Traffic. Test the projected
    // body corners beside the far apron and through both converging leads.
    const axis=d=>c.place(d,gapAt(c,d))
    for(let d=st.d-465;d<=st.d+465;d++){
      const run=Math.abs(d-st.d),g=gapAt(c,d)
      if(run<=135)assert.equal(g,gap)
      if(run>=460)assert.ok(Math.abs(g-spacing(c,d))<1e-6)
      const a=axis(d-6),b=axis(d+6),p=axis(d)
      const length=Math.hypot(b.x-a.x,b.z-a.z)
      const dx=(b.x-a.x)/length,dz=(b.z-a.z)/length
      const half=c.line.train.width/2
      for(const u of [-c.lengthOfCar/2,0,c.lengthOfCar/2])for(const v of [-half,half]){
        const center=c.frame(d+u)
        const x=p.x+dx*u-dz*v,z=p.z+dz*u+dx*v
        const lateral=(z-center.z)*center.dx-(x-center.x)*center.dz
        assert.ok(lateral>half+.5)
        if(Math.abs(d+u-st.d)<=st.half)assert.ok(st.edge+side*(lateral-gap)>.06)
      }
    }
  })
}

test('Geumjeong local and rapid bookings use the islands, Seoul express bypasses them',()=>{
  const checked=new Set()
  for(const group of ['K1','K4'])for(const day of [0,1]){
    const all=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/'+group+'-'+day+'.bin',import.meta.url))))
    for(const run of all){
      const [,type,key,dir,calls]=run,i=index(key)
      if(i<0||dir*(i-calls[0][0])<0||dir*(calls.at(-1)[0]-i)<0)continue
      const pass=type==='서울 급행',row=calls.findIndex(row=>row[0]===i)
      assert.equal(row<0,pass,run[0])
      const category=[key,dir,type,row===0?'from':row===calls.length-1?'to':'via'].join('/')
      if(checked.has(category))continue
      checked.add(category)
      const at=pass?calls.findLastIndex(row=>dir*(i-row[0])>0):Math.max(0,row-1)
      const {c,plan,st}=trip(key,dir,{run,day,at,runs:all.filter(r=>r[2]===key)})
      assert.equal(plan.train.stopIndices.includes(i),!pass)
      if(pass){
        assert.notEqual(st.layout,'twin')
        assert.equal(gapAt(c,st.d),spacing(c,st.d))
      }else{
        assert.equal(st.layout,'twin')
        assert.equal(c.doorSide(st),key==='K4'?1:-1)
      }
    }
  }
  for(const dir of [1,-1])for(const [key,type] of [['K4','급행'],['K1S','서울 급행'],['K1S','급행'],['K1D','일반']]){
    assert.ok(checked.has([key,dir,type,'via'].join('/')))
  }
})
