import assert from 'node:assert/strict'
import {test} from 'node:test'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {stationFront,stationFrontOf} from '../src/scene/stations/station-front.ts'

const listed={K3:['314','316'],K4:['445','446','447','448','450','451','452','454','455','456']}
const kit={material:()=>({}),has:()=>true,ownSign(){},tile:{}}
const course=(key,dir)=>{
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
/** World points of one front. */
function points(c,st){
  const b=new Batch(c,kit,'front'),out=[]
  const gap=gapAt(c,st.d),outside=Math.min(0,sidingAt(c,st.d))
  const wide=st.layout==='island'?2.36:st.edge+(st.width??5.8),lo=Math.min(outside-2.36,-wide),hi=Math.max(gap-outside+2.36,gap+wide)
  const put=m=>out.push([m.elements[12],m.elements[13],m.elements[14]])
  b.add=(_s,_k,m)=>put(m)
  b.quad=(_k,...q)=>{for(const p of q.slice(0,4))out.push([p.x,p.y,p.z])}
  b.sweep=(_k,a,z,p)=>{for(const d of [a,(a+z)/2,z])for(const [x,y] of p){const v=b.coord(d,x,y);out.push([v.x,v.y,v.z])}}
  stationFront(b,st,lo,hi)
  return {out,lo,hi}
}
for(const [key,ids] of Object.entries(listed))test('the street fronts of '+key+' stay beside the tracks and keep their side of the line',()=>{
  for(const dir of [1,-1]){
    const c=course(key,dir)
    for(const id of ids){
      const st=c.stations.find(s=>s.stop.code===id)
      assert.ok(stationFrontOf(c,st))
      const {out,lo,hi}=points(c,st),f=c.frame(st.d),turn=c.layoutSign(st.d)
      assert.ok(out.length>10&&out.every(p=>p.every(Number.isFinite)))
      for(const [x,,z] of out){
        const u=x-f.x,w=z-f.z,along=u*f.dx+w*f.dz
        // The nearest frame, for the stations on a bend.
        const g=c.frame(st.d+along),across=((x-g.x)*-g.dz+(z-g.z)*g.dx)*turn
        assert.ok(across<lo+.05||across>hi-.05,id+' '+dir+' '+across)
      }
      // The model shifts an island station with the direction of travel, so
      // compare the side of the station and not the place on the map.
      const middle=c.place(st.d,(lo+hi)/2*turn),mean=[0,2].map(k=>out.reduce((s,p)=>s+p[k],0)/out.length)
      const side=((mean[0]-middle.x)*-f.dz+(mean[1]-middle.z)*f.dx)*dir
      if(stationFrontOf(c,st).sides.length===1)assert.equal(Math.sign(side),stationFrontOf(c,st).sides[0],id+' '+dir)
      else assert.ok(Math.abs(side)<2,id+' '+dir+' '+side)
    }
  }
})
test('no street runs through the ground floor of a front',()=>{
  const [roads]=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/seoul-streets.bin',import.meta.url))))
  const rows=Object.values(roads).flat().filter(r=>!r[5]&&r[4]>=6)
  for(const [key,ids] of Object.entries(listed)){
    const c=course(key,1)
    for(const id of ids){
      if(id==='316'||id==='446'||id==='448'||id==='450')continue // The road passes below these.
      const st=c.stations.find(s=>s.stop.code===id),p=c.frame(st.d),ground=st.ground??0
      const near=rows.filter(([x,z])=>Math.hypot(x-p.x,z-p.z)<220)
      for(const [x,y,z] of points(c,st).out){
        if(y>ground+4.5)continue
        for(const [a,b,u,v,w] of near){
          const l=(u-a)**2+(v-b)**2,t=l?Math.max(0,Math.min(1,((x-a)*(u-a)+(z-b)*(v-b))/l)):0
          assert.ok(Math.hypot(x-a-t*(u-a),z-b-t*(v-b))>w/2,id+' stands on a street')
        }
      }
    }
  }
})
test('the footbridge at Surisan spans the whole street and stands clear of it',()=>{
  const [roads]=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/seoul-streets.bin',import.meta.url))))
  for(const dir of [1,-1]){
    const c=course('K4',dir),st=c.stations.find(s=>s.stop.code==='445'),f=c.frame(st.d),turn=c.layoutSign(st.d),ground=st.ground-f.y
    const across=([x,,z])=>((x-f.x)*-f.dz+(z-f.z)*f.dx)*turn
    const {out}=points(c,st),side=stationFrontOf(c,st).sides[0]*dir*turn
    const far=Math.max(...out.map(p=>across(p)*side))
    const street=Object.values(roads).flat().filter(r=>!r[5]&&r[4]>=6&&Math.hypot(r[0]-f.x,r[1]-f.z)<150).map(([x,z,,,w])=>[across([x,0,z])*side,w/2]).filter(([q])=>q>15&&q<50)
    assert.ok(street.length)
    for(const [q,w] of street)assert.ok(far>q+w,dir+' '+far+' '+q)
    // The deck leaves room for lorries.
    const middle=street.reduce((n,[q])=>n+q,0)/street.length
    const deck=out.filter(p=>Math.abs(across(p)*side-middle)<3).map(p=>p[1]-f.y-ground)
    assert.ok(deck.length>3&&Math.min(...deck)>4.6,dir+' '+Math.min(...deck))
  }
})
