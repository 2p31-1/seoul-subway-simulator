import {test} from 'node:test'
import assert from 'node:assert/strict'
import {Vector3} from 'three'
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
  const b=new Batch(c,{material:()=>({}),has:()=>true,ownSign(){},set(){}})
  const boxes=[],faces=[],sweeps=[],quads=[]
  b.box=(...args)=>boxes.push(args)
  b.face=(...args)=>faces.push(args)
  b.quad=(_key,...args)=>quads.push(args.slice(0,4))
  b.sweep=(...args)=>sweeps.push(args)
  openStation(b,st,aprons,labels,c.line.train.floor-.026,gap,()=>{})
  return {b,c,st,gap,boxes,faces,sweeps,quads}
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

test('the footbridge of Incheon Grand Park clears the road and reaches the mapped exit in both directions',()=>{
  const spots=[1,-1].map(dir=>{
    const {b,c,boxes,faces}=draw('I226',dir)
    // The girder is the longest steel box across the track axis.
    const girder=boxes.filter(([key,,,,w])=>key==='base'&&w>30)
    assert.equal(girder.length,1)
    const [,,,y,,h]=girder[0]
    assert.ok(y-h/2>-7.4+4.1,'headroom '+(y-h/2+7.4))
    const boards=faces.filter(([key])=>/^Incheon Grand Park exit \d$/.test(key))
    assert.deepEqual(boards.map(([key])=>key.at(-1)),['2','3'])
    return boards.map(([,d,x,y])=>b.coord(d,x,y))
  })
  for(const i of [0,1]){
    const off=spots[0][i].distanceTo(spots[1][i])
    assert.ok(off<1.5,'exit '+(i+2)+' moves '+off)
  }
  // The mapped shelter of exit 2 (node 5219266728) stands before the stairs.
  const off=Math.hypot(spots[0][0].x+19879.91,spots[0][0].z-13002.2)
  assert.ok(off>3.75&&off<7,'gap to the shelter '+off)
})

test('the stairs of Geombawi end behind the mapped exits and leave the road clear',()=>{
  const feet=[1,-1].map(dir=>{
    const {quads}=draw('I208',dir),{boxes}=draw('I208',dir)
    const up=q=>new Vector3().subVectors(q[1],q[0]).cross(new Vector3().subVectors(q[2],q[0]))
    const treads=quads.filter(q=>q.every(p=>Math.abs(p.y-q[0].y)<1e-6)&&q[0].distanceTo(q[1])>2.4)
    assert.ok(treads.length>60&&treads.length<100,'treads '+treads.length)
    assert.ok(treads.every(q=>up(q).y>0),'a tread faces down')
    // Each riser is drawn right after its tread and faces the foot.
    for(const [i,q] of quads.entries())if(treads.includes(q)){
      const away=q[2].clone().sub(q[1]);assert.ok(up(quads[i+1]).dot(away)>0,'riser')
    }
    const slabs=boxes.filter(([key,,x,,w,h])=>key==='cement'&&w>8&&h===.3)
    assert.equal(slabs.length,2)
    for(const [,,,y,,h] of slabs)assert.ok(y-h/2>-7.4+4.1,'headroom')
    // A flight ends where the next tread is higher, or there is none.
    return treads.filter((q,i)=>!(treads[i+1]?.[0].y<q[0].y)).map(q=>q[2].clone().add(q[3]).multiplyScalar(.5))
  })
  for(const spots of feet){
    assert.equal(spots.length,3)
    // Exits 2 and 3, OpenStreetMap nodes 5021872851 and 5021872852.
    for(const [x,z] of [[-26544.71,534],[-26581.13,533.36]]){
      const off=Math.min(...spots.map(p=>Math.hypot(p.x-x,p.z-z)))
      assert.ok(off>3.75&&off<7,'gap to the mapped exit '+off)
    }
  }
})
