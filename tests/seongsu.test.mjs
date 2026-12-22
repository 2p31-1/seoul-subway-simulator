import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {eastYard,seongsuRows} from '../src/seoul/seongsu.ts'
import {routeBarriers} from '../src/scene/verge.ts'
import {junctionTracks} from '../src/scene/seongsu.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'

const kit={has:()=>true,material:()=>({}),ownSign(){}}

// Intersect the two 3D polylines in plan; interpolate rail heights on
// each independently. Their path distances are not interchangeable.
function crossings(rows,main,side){
  const hits=[]
  for(let i=1;i<rows.length;i++)for(let j=1;j<rows.length;j++){
    const [x,y,z]=rows[i-1][main],[a,b,c]=rows[j-1][side]
    const [u,v,w]=rows[i][main],[r,s,t]=rows[j][side]
    const det=(u-x)*(t-c)-(r-a)*(w-z)
    if(Math.abs(det)<1e-6)continue
    const h=((a-x)*(t-c)-(c-z)*(r-a))/det,k=((a-x)*(w-z)-(c-z)*(u-x))/det
    if(h>=0&&h<1&&k>=0&&k<1)hits.push([x+h*(u-x),z+h*(w-z),y+h*(v-y)-b-k*(s-b)])
  }
  return hits
}

for(const dir of [1,-1])for(const [key,index] of [['K2',0],['K2',10],['K2S',0]]){
  test(`Seongsu ${key} ${dir} origin ${index}: east scissors and two buffer tracks`,()=>{
    const {plan,tracks}=departure(db,key,index,dir)
    const c=new Course(plan.line,dir,tracks)
    const yard=eastYard(c),{rows,links,start,sign}=yard
    assert.equal(links.length,6)
    if(key==='K2S')assert.ok(rows.length>yard.buffers+100)
    for(const [i,row] of rows.entries()){
      for(const k of i>yard.buffers?[1]:[0,1,2]){
        const [x,y,z]=row[k],[u,v,w]=row[k+1]
        assert.ok(Math.hypot(x-u,z-w)>3.8)
        assert.ok(Math.abs(y-v)<.01)
      }
      if(key==='K2'){
        const p=c.frame(start+sign*i*5),[x,y,z]=row[dir===1?1:2]
        assert.ok(Math.hypot(p.x-x,p.y-y,p.z-z)<.01)
      }
    }
    // OSM X centres and approach pairs, independently projected on the
    // local grid used by scripts/seoul/extract.py.
    for(const [n,left,right,lon,lat] of [[0,1,2,127.0576597,37.5441057],[2,0,1,127.0584996,37.543814],[4,2,3,127.0585335,37.5438853]]){
      const {i,path}=links[n],other=links[n+1].path
      assert.deepEqual(path[0],rows[i][left])
      assert.deepEqual(other[0],rows[i][right])
      assert.deepEqual(path.at(-1),rows[i+path.length-1][right])
      assert.deepEqual(other.at(-1),rows[i+path.length-1][left])
      const hits=crossings(path.map((p,i)=>[p,other[i]]),0,1)
      assert.equal(hits.length,1)
      const [[x,z,dy]]=hits
      assert.ok(Math.hypot(x-(lon-126.978)*88400,z-(37.566-lat)*110990)<2)
      assert.ok(Math.abs(dy)<.01)
    }
    const buffers=[],rails=[]
    const b=new Batch(c,kit)
    b.quad=()=>{}
    b.rod=(key,p,q,r,color)=>{
      if(key==='paint'&&color===0xe7e2db)buffers.push(p.clone().lerp(q,.5))
      if(key==='chrome')rails.push([p,q])
    }
    junctionTracks(b,yard,-Infinity,Infinity)
    assert.equal(rails.length,links.reduce((n,{path})=>n+2*(path.length-1),0))
    assert.equal(buffers.length,2)
    for(const [i,lon,lat] of [[0,127.0613453,37.5429355],[1,127.0614016,37.5430461]]){
      const {x,y,z}=buffers[i]
      assert.ok(Math.hypot(x-(lon-126.978)*88400,z-(37.566-lat)*110990)<5)
      assert.ok(Math.abs(y-25.7)<.01)
    }
  })
  test(`Seongsu ${key} ${dir} origin ${index}: independent viaducts and running rails`,()=>{
    const {plan,tracks}=departure(db,key,index,dir)
    const c=new Course(plan.line,dir,tracks),junction=seongsuRows(c)
    const {rows,start,end,sign}=junction
    const own=key==='K2'?(dir===1?1:2):(dir===1?3:0)
    for(const main of [1,2]){
      const hits=crossings(rows,main,0)
      assert.equal(hits.length,1)
      const [[x,z,height]]=hits
      assert.ok(Math.abs(x-(main===1?6489:6480))<5&&Math.abs(z-(main===1?2223:2216))<4)
      assert.ok(height>8.5&&height<10,`rail separation ${height}`)
      assert.deepEqual(crossings(rows,main,3),[])
    }
    const gap=gapAt(c,start),side=sidingAt(c,start)
    for(const axis of [0,gap,side,gap-side]){
      const p=c.place(start,-axis)
      assert.ok(rows[0].some(([x,y,z])=>Math.hypot(x-p.x,y-p.y,z-p.z)<.01))
    }
    assert.equal(sidingAt(c,end)+0,0)
    for(const [i,row] of rows.entries()){
      const d=start+i*5*sign,p=c.frame(d),[x,y,z]=row[own]
      assert.ok(Math.hypot(x-p.x,y-p.y,z-p.z)<.01)
      assert.ok(Math.abs(c.grade(d))<=.035)
    }
    const b=new Batch(c,kit),heads=[],piers=[]
    b.quad=(key,p,q,r,s)=>{if(key==='chrome')heads.push(p.clone().lerp(s,.5))}
    b.rod=(key,p,q)=>{if(key==='cement'&&p.y-q.y>3)piers.push(p)}
    junctionTracks(b,junction,Math.min(start,end),Math.max(start,end))
    assert.equal(heads.length,(rows.length-1)*8)
    assert.ok(piers.length>40)
    for(const p of piers)for(const [[x,y,z]] of rows){
      if(p.y>y)assert.ok(Math.hypot(p.x-x,p.z-z)>4,`pier in south road at ${x}, ${z}`)
    }
    for(let i=0;i<rows.length-1;i++)for(let k=0;k<4;k++){
      const a=heads[2*(k*(rows.length-1)+i)],b=heads[2*(k*(rows.length-1)+i)+1]
      assert.ok(Math.abs(a.distanceTo(b)-1.502)<.001)
      const p=a.clone().lerp(b,.5),[x,y,z]=rows[i][k]
      assert.ok(Math.hypot(x-p.x,y-p.y,z-p.z)<.001)
    }
  })
}

for(const dir of [1,-1])test(`Seongsu ${dir}: screens line both sides of the shared deck and clear every train`,()=>{
  const {plan,tracks}=departure(db,'K2',0,dir),c=new Course(plan.line,dir,tracks)
  for(const junction of [seongsuRows(c),eastYard(c)]){
    const {rows,start,end,sign}=junction,b=new Batch(c,kit),walls=[]
    b.quad=()=>{};b.rod=()=>{};b.box=()=>{}
    b.sweep=(key,a,z,points,color,tile,step,shift)=>walls.push({key,a,z,points,shift})
    junctionTracks(b,junction,Math.min(start,end),Math.max(start,end))
    const runs=routeBarriers(c)
    let bays=0
    for(let i=2;i<rows.length-2;i++){
      const d=start+sign*i*5,p=c.frame(d)
      if(!runs.some(r=>r.first<d-3&&r.last>d+3))continue
      const here=walls.filter(w=>w.a<=d&&w.z>=d),track=rows[i].map(([x,y,z])=>
        [((z-p.z)*p.dx-(x-p.x)*p.dz)*c.layoutSign(d),y-p.y])
      const glass=here.filter(w=>w.key==='acrylic').map(w=>w.shift(d))
      assert.ok(glass.some(x=>x<-2)&&glass.some(x=>x>2),`open side at ${i}`)
      bays++
      for(const w of here)for(const [x,h] of w.points)for(const [t,y] of track)
        // Loading gauge of a car: 1.6 m to either side, 3.9 m high.
        if(h>y+.3&&h<y+3.9)assert.ok(Math.abs(w.shift(d)+x-t)>1.75,`${w.key} ${i} ${(w.shift(d)+x-t).toFixed(2)}`)
    }
    assert.ok(bays>50)
  }
})
