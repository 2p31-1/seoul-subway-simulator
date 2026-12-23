import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {PlatformBatch,platformExits} from '../src/scene/platform-access.ts'
import {openStation,belowConcourse} from '../src/scene/openStation.ts'
import {incheon1} from '../src/scene/stations/incheon1.ts'
import {gapAt} from '../src/scene/way.ts'

const labels={exit:'exit',led:'led',platform:'platform',pole:'pole',farPole:'farPole',nameFor:far=>far?'other':'here'}
function draw(code,dir){
  const {plan,tracks}=departure(db,'Ka',dir===1?0:db.Ka.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code===code)
  const gap=gapAt(c,st.d),e=st.edge
  const aprons=[{left:-e-st.width,right:-e,fence:-1},{left:gap+e,right:gap+e+st.width,fence:1}]
  const b=new PlatformBatch(c,{material:()=>({}),has:()=>true,set(){},ownSign(){}})
  const boxes=[],faces=[],sweeps=[],rods=[]
  const box=b.box.bind(b)
  b.box=(...args)=>{boxes.push(args);box(...args)}
  b.face=(...args)=>faces.push(args)
  b.sweep=(...args)=>sweeps.push(args)
  b.pole=(key,d,x,y,r,h)=>rods.push([key,d,x,y,r,h])
  openStation(b,st,aprons,labels,c.line.train.floor-.026,gap,()=>{})
  b.registerExits(st,gap,aprons)
  return {b,c,st,gap,aprons,boxes,faces,sweeps,rods}
}

test('Gyeyang and Gyulhyeon keep both tracks clear, face their boards inwards and let passengers out',()=>{
  for(const [code,kind] of [['I110','shed'],['I111','yard']])for(const dir of [1,-1]){
    const {c,st,gap,boxes,faces,sweeps,rods}=draw(code,dir),limit=c.line.train.height+.16
    assert.equal(incheon1(c,st),kind)
    assert.equal(belowConcourse(st),kind==='shed')
    const clear=(x,half,y,h,what)=>{
      if(y-h/2>limit||y+h/2<0)return
      for(const axis of [0,gap])assert.ok(Math.abs(x-axis)-half>=st.edge-.02,code+' '+dir+' '+what+' at '+x)
    }
    for(const [key,,x,y,w,h] of boxes)clear(x,w/2,y,h,key)
    for(const [key,,x,y,r,h] of rods)clear(x,r,y,h,key)
    for(const [key,,,profile] of sweeps)for(const [x,y] of profile)if(y>.1&&y<limit)clear(x,0,y,0,key)
    for(const key of ['here','other']){
      const boards=faces.filter(([name])=>name===key)
      assert.equal(boards.length,6)
      for(const [,,x,,w,h,yaw] of boards){
        assert.equal(Math.sign(x-gap/2),key==='here'?st.side:-st.side)
        assert.ok(yaw*(x-gap/2)<0)
        assert.ok(Math.abs(w/h-816/600)<.01)
      }
    }
    // The upright boards face the platform whose trains they describe.
    for(const [,,x,,,,yaw] of faces.filter(([key])=>key==='pole')){
      assert.equal(Math.sign(x-gap/2),st.side);assert.ok(yaw*(x-gap/2)>0)
    }
    assert.equal(faces.filter(([key])=>key==='farPole').length,kind==='yard'?2:0)
    const exits=platformExits(c,st)
    assert.ok(exits.length>=1,code+' '+dir+' has no exit')
    assert.ok(exits.every(e=>kind==='shed'?e.endY<0:e.endY>7))
  }
})

test('the stair, lift, columns and seats at Gyeyang and Gyulhyeon do not run into each other',()=>{
  for(const code of ['I110','I111'])for(const dir of [1,-1]){
    const {c,st,gap,boxes,rods}=draw(code,dir),f=c.line.train.floor-.026
    const e=st.edge+gap/2
    const posts=rods.filter(([,,x,,r,h])=>r>=.12&&h>2.5).map(([,d,x,,r])=>[d,x,2*r,2*r])
    const seats=boxes.filter(([key,,,,,h,l])=>key==='paint'&&h===.07&&l===1.9).map(([,d,x,,w,,l])=>[d,x,w,l])
    const treads=boxes.filter(([key,,,y,w,,l])=>(key==='cement'||key==='granite')&&(code==='I110'?w===1.24||l===14.1:w>2.1&&w<2.2&&l<1.6)&&y<f+2.4).map(([,d,x,,w,,l])=>[d,x,w,l])
    const lifts=boxes.filter(([key,,,,w,h])=>key==='steel'&&w===1.4&&h===2.1).map(([,d,x])=>[d,x,1.9,2.1])
    assert.ok(posts.length>10&&seats.length>=8&&treads.length>8)
    const fits=(a,b,what)=>assert.ok(Math.abs(a[0]-b[0])>=(a[3]+b[3])/2-.001||Math.abs(a[1]-b[1])>=(a[2]+b[2])/2-.001,
      code+' '+dir+' '+what+' at '+(a[0]-st.d).toFixed(2)+' and '+(b[0]-st.d).toFixed(2))
    if(code==='I110'){
      // One stationary escalator per platform stands beside the steps, under
      // the same opening and behind the same guard.
      const belts=boxes.filter(([key,,,,,h,l])=>key==='rubber'&&h===.1&&l>11)
      assert.equal(belts.length,2)
      for(const [,d,x,,w] of belts){
        const kerbs=treads.filter(t=>t[3]===14.1&&(t[1]-gap/2)*(x-gap/2)>0)
        assert.equal(kerbs.length,2)
        assert.ok(kerbs.every(k=>Math.abs(k[1]-x)>w/2+.1)&&(kerbs[0][1]-x)*(kerbs[1][1]-x)<0)
        for(const t of treads.filter(t=>t[2]===1.24&&(t[1]-gap/2)*(x-gap/2)>0))fits([d,x,w,14],t,'escalator and stair')
      }
    }
    for(const p of posts){
      for(const s of seats)fits(p,s,'post and seat')
      for(const t of treads)fits(p,t,'post and stair')
      for(const l of lifts)fits(p,l,'post and lift')
      // A clear strip remains between the doors and the first obstacle.
      assert.ok(Math.abs(p[1]-gap/2)-p[2]/2-e>.85,code+' post '+p[1])
    }
    for(const l of lifts)for(const t of [...treads,...seats])fits(l,t,'lift')
  }
})
