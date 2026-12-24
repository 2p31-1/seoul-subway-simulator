import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {crossBeam} from '../src/scene/stations/cross-beam.ts'
import {gullCanopy,gullRoof,gullRoom,gullRoomAt,gullWaiting} from '../src/scene/stations/gyeonggang-canopy.ts'
import {platformAccess,platformEnd} from '../src/scene/turnout.ts'

function course(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
for(const dir of [1,-1])test(`Gyeonggang gull roofs stand on columns clear of the doors and rooms, direction ${dir}`,()=>{
  const c=course('Kh',dir),stations=c.stations.filter(st=>gullRoof(c,st))
  assert.deepEqual(stations.map(st=>st.stop.code).sort(),['K415','K416','K417','K418','K419','K420'])
  for(const st of stations){
    const id=st.stop.code,roof=gullRoof(c,st),f=c.line.train.floor-.026
    const island=st.side>0,left=island?st.edge:-st.edge-st.width,right=left+(island?st.width:st.width)
    const center=(left+right)/2,half=(right-left)/2+.12
    // The middle is lowest and the edge is a little below the highest point.
    const y=t=>roof.at(center+half*t,center,half)
    assert.ok(y(0)<y(.4)&&y(.4)<y(.8)&&y(1)<y(.82)&&y(1)>y(.4),id)
    assert.ok(y(0)-.3>f+3.4,id)
    const b=new Batch(c,{material:()=>({}),has:()=>false}),poles=[],boxes=[]
    b.add=()=>{}
    b.pole=(key,...a)=>{if(key==='paint')poles.push(a)}
    b.box=(key,...a)=>boxes.push(a)
    const a=platformEnd(c,st,-1),z=platformEnd(c,st,1)
    gullCanopy(b,st,roof,a,z,left,right,f,platformAccess(c,st),.25)
    assert.ok(poles.length>=15,id)
    for(const [d,x] of poles){
      assert.ok(d>a&&d<z&&Math.min(x-left,right-x)>1,`${id} column at ${x}`)
      if(gullRoom(c,st)===undefined)continue
      const at=gullRoomAt(c,st),q=island?center:center-1.55,w=island?2.5:2.3,l=island?7.2:5.6
      assert.ok(Math.abs(d-at)>l/2+.17||Math.abs(x-q)>w/2+.17,`${id} column in the waiting room`)
    }
    for(const [d,x,,w] of boxes)assert.ok(x-w/2>left-.3&&x+w/2<right+.3,`${id} box at ${x}`)
  }
})

test('cross members keep their depth upright on every heading',()=>{
  for(const [key,dir] of [['Kh',1],['Kk',-1],['Kd',1],['K2',1]]){
    const c=course(key,dir)
    for(const d of [900,c.length/2,c.length-900]){
      const b=new Batch(c,{material:()=>({}),has:()=>false})
      let e
      b.add=(shape,k,m)=>{e=m.elements}
      for(const [u,y,v,h] of [[0,5,2,6],[2,6,0,5],[0,5,-2,6],[-1,6,1,5]]){
        crossBeam(b,'paint',d,u,y,v,h,.1,.3,0)
        const p=b.coord(d,u,y),q=b.coord(d,v,h),end=[1,-1].map(s=>[12,13,14].map((i,k)=>e[i]+s*e[k]/2))
        const near=o=>Math.min(...end.map(t=>Math.hypot(t[0]-o.x,t[1]-o.y,t[2]-o.z)))
        assert.ok(near(p)<1e-6&&near(q)<1e-6,`${key} ${d}`)
        // The thickness runs along the line and has no vertical part.
        assert.ok(Math.abs(e[9])<1e-9)
        assert.ok(e[5]>0)
      }
    }
  }
})

test('posts at Yamok and Sari carry the tape and the steel shoes of the photographs',()=>{
  const c=course('Kd',1),f=c.line.train.floor-.026
  for(const code of ['K249','K250','K266']){
    const st=c.stations.find(s=>s.stop.code===code),roof=gullRoof(c,st),b=new Batch(c,{material:()=>({}),has:()=>false})
    const left=st.side>0?st.edge:-st.edge-st.width,right=left+st.width,black=[],shoes=[],yellow=[]
    b.add=()=>{}
    b.pole=(key,d,x,y,r,h,color)=>{if(color===0x1d1d1c)black.push([y-f,r,h])}
    b.quad=(key,p,q,u,v,color)=>{if(key==='chrome')shoes.push(p.y);if(color===0xe8c22c)yellow.push(...[p,q,u,v].map(o=>o.y))}
    gullCanopy(b,st,roof,st.d-60,st.d+60,left,right,f,st.d,.25)
    assert.equal(black.length>0,code!=='K266',code)
    assert.equal(shoes.length>0,code==='K250',code)
    // Round the posts as well at Yamok, only round the pipes at Sari.
    assert.equal(black.some(([,r])=>r>.1),code==='K249',code)
    if(!black.length)continue
    const [low,high]=roof.plan.tape,base=b.coord(st.d,0,f).y
    assert.ok(Math.min(...yellow)>base+low-.2&&Math.max(...yellow)<base+high+.2,code)
  }
})
