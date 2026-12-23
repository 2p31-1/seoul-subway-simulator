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
import {Station} from '../src/scene/station.ts'
import {stairHoles} from '../src/scene/platform-access.ts'
import {railViaduct} from '../src/scene/rail-ground.ts'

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
      // One exit board per platform; its two faces carry arrows to opposite hands.
      const exits=faces.filter(([key])=>key.startsWith('Incheon 2 exit'))
      assert.equal(exits.length,4,code)
      assert.equal(new Set(exits.filter(([,,x])=>x>gap/2).map(([key])=>key)).size,2,code)
      assert.equal(new Set(exits.filter(([,,x])=>x<gap/2).map(([key])=>key)).size,2,code)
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

test('the closed way of Geombawi starts at mapped exit 4 and joins the box above exit 3',()=>{
  for(const dir of [1,-1]){
    const {quads}=draw('I208',dir)
    // OpenStreetMap node 5021872853. The mouth and its pavement meet there.
    const at=new Vector3(-26579.29,0,473.76),flat=p=>new Vector3(p.x,0,p.z)
    const treads=quads.filter(q=>q.every(p=>Math.abs(p.y-q[0].y)<.02)&&Math.abs(q[0].distanceTo(q[1])-1.4)<.02&&q[1].distanceTo(q[2])<.4)
    assert.ok(treads.length>20&&treads.length<50,'treads '+treads.length)
    const low=treads[0],high=treads.at(-1)
    assert.ok(high[0].y-low[0].y>3.5)
    const mouth=quads.map(q=>Math.min(...q.map(p=>flat(p).distanceTo(at))))
    assert.ok(Math.min(...mouth)<2)
    // It climbs away from the mouth, towards the station.
    assert.ok(flat(high[0]).distanceTo(at)>flat(low[0]).distanceTo(at)+7)
  }
})

test('the covered stairs of Geomdan Oryu and Wanggil stand in one place for both directions',()=>{
  for(const [code,moving] of [['I201','2'],['I202','1']]){
    const spots=[1,-1].map(dir=>{
      const {b,faces,quads}=draw(code,dir)
      const names=faces.filter(([key])=>/ exit [12]$/.test(key))
      assert.equal(names.length,2,code)
      const steps=quads.filter(q=>q.every(p=>Math.abs(p.y-q[0].y)<.01)&&Math.abs(q[0].distanceTo(q[1])-3.06)<.02&&q[1].distanceTo(q[2])<.4)
      assert.ok(steps.length>25&&steps.length<50,code+' steps '+steps.length)
      const place=key=>{const [,d,x,y]=names.find(([k])=>k.endsWith(key));return b.coord(d,x,y)}
      const one=place('1'),two=place('2'),far=place(moving)
      // The steps belong to the exit without escalators and climb to the middle.
      const still=moving==='1'?two:one,foot=steps[0][0],head=steps.at(-1)[0]
      assert.ok(foot.distanceTo(still)<foot.distanceTo(far))
      assert.ok(head.y-foot.y>4.5&&head.distanceTo(far)<foot.distanceTo(far))
      return [one,two]
    })
    // The first course begins some 70 m along from where the return one ends,
    // and the terminus moves with it. Only the order can be compared there.
    for(const i of [0,1]){
      const [out,back]=spots
      if(code==='I202')assert.ok(out[i].distanceTo(back[i])<2.5,code+' '+out[i].distanceTo(back[i]))
      else assert.ok(out[1].clone().sub(out[0]).dot(back[1].clone().sub(back[0]))>0)
    }
  }
})

test('no slab closes the steps down to the ticket hall',()=>{
  const all=[['Ka','I110'],...Object.keys(kinds).map(code=>['Kb',code])]
  for(const [route,code] of all)for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code===code)
    const kit={material:()=>({}),has:()=>true,ownSign(){},tile:new Proxy({},{get:()=>1})}
    const model=new Station(c,kit,st,{},null,{}),b=model.batch,slabs=[]
    b.add=()=>{};b.quad=()=>{}
    b.sweep=(key,a,z,p,_c,_t,_s,shift,_l,_b,stretch)=>{
      const x=p.map(q=>q[0]*(stretch?.(st.d)??1)+(shift?.(st.d)??0)),y=p.map(q=>q[1])
      if(['cement','granite','paving','paving-open'].includes(key)&&Math.max(...y)<model.floor+.02&&Math.min(...y)>-2)slabs.push([a,z,Math.min(...x),Math.max(...x),key])
    }
    model.platform();model.canopy()
    railViaduct(b,st.d-26,st.d+26,()=>0,()=>model.gap,false,st)
    const holes=stairHoles(c,st,model.gap);assert.equal(holes.length,2)
    for(const [l,r] of holes)for(const [a,z,lo,hi,key] of slabs)
      assert.ok(z<=st.d-6.99||a>=st.d+6.99||hi<=model.gap/2+l+.01||lo>=model.gap/2+r-.01,code+' '+dir+' '+key+' '+[a-st.d,z-st.d,lo,hi].map(v=>v.toFixed(2)))
  }
})
