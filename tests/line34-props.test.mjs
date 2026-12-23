import assert from 'node:assert/strict'
import {test} from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {centreBlocks} from '../src/scene/stations/line34-props.ts'
import {platformForm} from '../src/scene/stations/platform-form.ts'

function drawn(route,id,dir){
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir),course=new Course(plan.line,dir,tracks)
  const st=course.stations.find(p=>p.stop.code===id)
  const kit=new Proxy({has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},{})
  const station=new Station(course,kit,st,{},null,{}),b=station.batch,boxes=[],posts=[]
  const none=()=>{}
  for(const part of [b,station.slideA,station.slideB,station.steps])part.add=none
  b.box=(key,d,x,y,w,h,l,color,...turn)=>boxes.push({key,d:d-st.d,x,y,w,h,l,color,turn})
  for(const name of ['sweep','quad','rod','hoop','wrap','place','face','plate','pipe'])if(typeof b[name]==='function')b[name]=none
  b.pole=(key,d,x,y,r,tall)=>{if(r>.4&&tall>2)posts.push({d:d-st.d,x,w:2*r})}
  b.octagon=b.pole
  b.place=(shape,key,d,x,y,w)=>{if(key.startsWith('post'))posts.push({d:d-st.d,x,w})}
  station.platform()
  if(station.outdoor)station.canopy();else station.furniture()
  return {boxes,posts,station,st}
}
test('two escalators of Garak Market and Byeollae-byeolgaram stand side by side, clear of the wall',()=>{
  for(const [route,id] of [['K3','350'],['K4','408']])for(const dir of [1,-1]){
    const {boxes,station}=drawn(route,id,dir),form=platformForm(route,id,dir)
    const treads=boxes.filter(p=>p.key==='rubber'&&p.color===0x2b2d30)
    const lanes=[...new Set(treads.map(p=>+p.x.toFixed(2)))].sort((a,b)=>a-b)
    assert.equal(lanes.length%2,0,id);assert.ok(lanes.length>=2,id)
    for(let i=0;i<lanes.length;i+=2)assert.ok(Math.abs(lanes[i+1]-lanes[i]-1.3)<.02,id+' '+lanes)
    assert.ok(Math.min(...lanes.map(x=>Math.abs(x-station.wall)))-.65>=form.flightGap-.06,id)
  }
})
test('single objects from photographs stand on the platforms they were seen on',()=>{
  for(const dir of [1,-1]){
    const has=(route,id,color)=>drawn(route,id,dir).boxes.filter(p=>p.color===color).length
    assert.ok(has('K4','412',0x1d55a5)>0,'Changdong locker')
    assert.ok(has('K3','335',0x1f7a4c)>0,'Oksu locker')
    assert.ok(has('K4','440',0x565a60)>0,'Indeogwon shop')
    assert.ok(has('K4','450',0xc7a988)>0,'Jungang bench')
    assert.ok(has('K4','431',0xcfcdc6)>0,'Dongjak lift')
  }
  // Both directions see an object at the same place on the ground.
  for(const [route,id,color] of [['K4','412',0x1d55a5],['K4','431',0xcfcdc6],['K4','440',0x565a60],['K3','335',0x1f7a4c]]){
    const [there,back]=[1,-1].map(dir=>drawn(route,id,dir).boxes.filter(p=>p.color===color).map(p=>dir*p.d).sort((a,b)=>a-b))
    assert.equal(there.length,back.length,id)
    there.forEach((d,i)=>assert.ok(Math.abs(d-back[i])<1.2,id+' '+d+' '+back[i]))
  }
})
test('the block at the Oido end of Dongdaemun leaves both ways along the doors',()=>{
  const {from,to,half}=centreBlocks['K4/421']
  for(const dir of [1,-1]){
    const {boxes,station:m}=drawn('K4','421',dir),mid=m.gap/2
    const inside=boxes.filter(p=>p.d*dir>from-1&&p.d*dir<to+1&&Math.abs(p.x-mid)<mid-m.edge-1.6&&p.y<m.floor+2.8)
    assert.equal(inside.length,8,'only the two ends, '+dir)
    for(const p of inside)assert.ok(p.w<=half*2)
    assert.ok(mid-m.edge-half>2.8)
  }
})
test('the broad stairs of Gyodae and Sadang fit between the columns and the doors',()=>{
  for(const [route,id,wide,rows] of [['K3','340',4.8,1],['K4','433',4.6,2]])for(const dir of [1,-1]){
    const {station:m,posts}=drawn(route,id,dir),mid=m.gap/2
    assert.equal(m.stairWidth,wide,id)
    assert.ok(m.gap/2-m.edge-wide/2>3,id+' leaves the ways along the doors')
    const at=[...new Set(posts.map(p=>Math.round((p.x-mid)*100)/100))]
    assert.equal(at.length,rows,id+' '+at)
    if(rows===2)for(const p of posts)assert.ok(Math.abs(p.x-mid)-p.w/2>wide/2+.1,id)
  }
})
test('islands seen with one row of columns have it in the middle, clear of cases and machines',()=>{
  const one={K3:['309','313','320','321','323','324','326','328','329','330','332','333','334','340','345'],K4:['417','419','424','426']}
  const two={K4:['421','422','425','433']}
  for(const [set,rows] of [[one,1],[two,2]])for(const [route,ids] of Object.entries(set))for(const id of ids){
    const {boxes,posts,station:m}=drawn(route,id,1),mid=m.gap/2,line=[...posts,...boxes.filter(p=>p.h>2.4&&p.w===p.l&&p.w>.6&&p.w<1.6)].filter(p=>rows===1?Math.abs(p.x-mid)<.05:Math.abs(p.x-mid)>1)
    const at=new Set(line.map(p=>Math.round((p.x-mid)*20)/20))
    assert.equal(at.size,rows,route+id+' '+[...at])
    assert.ok(m.gap/2-m.edge-m.stairWidth/2>2.7,id+' ways beside the stairs')
    if(rows>1)continue
    // Machines are 1.15 m long and rescue cases .62 m.
    for(const q of boxes)if((q.l===1.15||q.l===.62)&&q.h>1.5&&Math.abs(q.x-mid)<.2)
      for(const p of line)assert.ok(Math.abs(p.d-q.d)>(p.w+q.l)/2,id+' '+q.d)
  }
})
test('Banwol has a glazed screen on both sides of its stairs',()=>{
  for(const dir of [1,-1]){
    const {boxes,station:m}=drawn('K4','447',dir)
    const dado=boxes.filter(p=>p.color===0xe2dcc4&&p.l>14)
    assert.equal(dado.length,4,'two platforms, two sides each')
    for(const p of dado)assert.ok(Math.abs(p.y+p.h/2-m.floor-1.02)<1e-6)
    // One end closes above the foot of the flight, the mouth stays open.
    const ends=boxes.filter(p=>p.color===0xe2dcc4&&p.w>2)
    assert.equal(ends.length,2)
    for(const p of ends)assert.ok(Math.abs(p.d-dado[0].d-7)<1e-6)
  }
})
