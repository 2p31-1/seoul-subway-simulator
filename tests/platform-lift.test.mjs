import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import rows from '../native/metal/src/port/data/platform-lift.json' with {type:'json'}
import {platformLift} from '../src/scene/stations/platform-lift.ts'

const db=JSON.parse(readFileSync('public/data/seoul.json'))

test('lift shafts stand on both platforms, clear of columns, benches and the ceiling',()=>{
  for(const {route,id} of rows)for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir>0?0:db[route].stops.length-1,dir),course=new Course(plan.line,dir,tracks)
    const st=course.stations.find(p=>p.stop.code===id),lift=platformLift(route,id),tag=route+'/'+id+' '+dir
    const m=new Station(course,{has:()=>true,material:()=>({}),ownSign(){},tile:{tile:1.2}},st,{},null,{}),b=m.batch,boxes=[],shafts=[]
    for(const part of [b,m.slideA,m.slideB,m.steps])part.add=()=>{}
    b.box=(key,d,x,y,w,h,l)=>boxes.push({key,d:d-st.d,x,y,w,h,l})
    b.pole=(key,d,x,y,r,h)=>{if(h>2&&y-h/2<m.floor+1)shafts.push({d:d-st.d,x,r})}
    b.place=(shape,key,d,x,y,w,h)=>{if(h>2.5)shafts.push({d:d-st.d,x,r:w/2})}
    m.platform();m.furniture()
    const height=m.form.height,panes=boxes.filter(p=>p.key==='glass'&&Math.abs(p.d-lift.at)<=lift.depth/2+.03&&p.x>m.wall&&p.x<m.farWall&&(p.x< -m.edge||p.x>m.gap+m.edge)&&p.y<m.floor+2)
    for(const s of [-1,1]){
      const mine=panes.filter(p=>(p.x-m.gap/2)*s>0);assert.ok(mine.length>=5,tag)
      const front=Math.min(...mine.map(p=>Math.abs(p.x-m.gap/2)-p.w/2))
      // Two metres stay free to walk past.
      assert.ok(front-m.gap/2-m.edge>2,tag)
      for(const p of shafts.filter(p=>(p.x-m.gap/2)*s>0&&Math.abs(p.d-lift.at)<lift.depth/2+p.r))
        assert.ok(Math.abs(p.x-m.gap/2)+p.r<front,tag+' column '+p.d)
    }
    const seats=boxes.filter(p=>p.key==='paint'&&p.y<m.floor+.6&&p.y>m.floor+.3&&p.l>1.5&&Math.abs(p.d-lift.at)<8)
    for(const p of seats)assert.ok(Math.abs(p.d-lift.at)-p.l/2>lift.depth/2+.5,tag+' bench '+p.d)
    assert.ok(boxes.filter(p=>Math.abs(p.d-lift.at)<1.2&&p.y>m.floor&&(p.x<-m.edge-1.5)).every(p=>p.y+p.h/2<m.floor+height+.02||p.w<.4),tag)
  }
})
