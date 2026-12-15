import {test} from 'node:test'
import assert from 'node:assert/strict'
import {gunzipSync} from 'node:zlib'
import {readFileSync} from 'node:fs'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {departures} from '../src/seoul/service.ts'
import {Batch} from '../src/scene/geometry.ts'
import {guilLimits,guilAxis,guilTrack,guilStation} from '../src/scene/guil.ts'
import {guroTraffic} from '../src/scene/guro-junction.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {switches} from '../src/scene/turnout.ts'

const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))
  .filter(r=>r[2]==='K1')
const close=(x,y,e=.001)=>assert.ok(Math.abs(x-y)<e,x+' vs '+y)
function route(dir,type){
  const i=dir>0?44:49
  const booking=departures(runs,'K1',i,dir,0).find(({run:r})=>{
    if(type==='급행')return r[1]===type&&r[4].at(dir>0?-1:0)[0]>=63
    return r[1]==='일반'&&(r[4].at(dir>0?0:-1)[0]===44)===(type==='구로')
  })
  assert.ok(booking)
  const {plan,tracks}=departure(db,'K1',i,dir,booking)
  return new Course(plan.line,dir,tracks)
}
for(const dir of [1,-1])for(const type of ['일반','급행','구로']){
  test('Guil, four roads on two levels, '+type+' '+dir,()=>{
    const c=route(dir,type),g=guilLimits(c),st=g.st
    const inner=type!=='일반'
    const active=dir>0?(inner?1:0):(inner?2:3)
    assert.equal(g.active,active)
    assert.equal(st.platform,String(4-active))
    assert.equal(!!c.track.service.times[st.i],type!=='급행')
    // Seen from 315 m before Guil, the elevated crossing used to receive
    // a second pair of switch blades and overhanging turnout bearers.
    const approach=st.d-dir*st.half
    const east=new Batch(c,{})
    east.add=()=>assert.fail('Unexpected switch at Guil flyover')
    switches(east,Math.min(g.entry,approach),Math.max(g.entry,approach),d=>gapAt(c,d),d=>sidingAt(c,d))
    for(let d=Math.min(g.entry,approach);d<Math.max(g.entry,approach);d+=.625){
      assert.ok(Math.abs(sidingAt(c,d))>2.47)
    }
    const at=(d,i)=>{
      const {x,y}=guilAxis(c,g,d,i)
      return c.place(d,x*c.layoutSign(d),y)
    }
    for(const i of [0,1,2,3]){
      const p=at(st.d,i)
      close(p.y,i===0?26.3:17.5)
      // The same four OSM roads must stay in place whichever one we drive.
      close(p.x,[-9573,-9575.5,-9580.8,-9583.1][i],.25)
      close(p.z,[7760,7755.6,7746.45,7742.36][i],.25)
    }
    for(const express of [true,false]){
      const p=guroTraffic(c,g.entry,express)
      const q=at(g.entry,dir>0?(express?2:3):(express?1:0))
      close(Math.hypot(p.x-q.x,p.y-q.y,p.z-q.z),0)
    }
    for(let d=g.a;d<=g.b;d+=2){
      const axis=[0,1,2,3].map(i=>guilAxis(c,g,d,i))
      close(axis[active].x,0)
      close(axis[active].y,0)
      for(let i=0;i<4;i++)for(let j=i+1;j<4;j++){
        const a=axis[i],b=axis[j]
        assert.ok(Math.abs(a.x-b.x)>3.9||Math.abs(a.y-b.y)>=7.8)
      }
    }
    const exit=st.d+dir*855,gap=gapAt(c,exit),extra=sidingAt(c,exit)
    const target=inner?[extra,0,gap,gap-extra]:[0,extra,gap-extra,gap]
    target.forEach((x,i)=>close(guilAxis(c,g,exit,dir>0?i:3-i).x,x))
    const b=new Batch(c,{has:()=>true,ownSign:()=>{}})
    const signs=new Set(),floors=[]
    const posts=[]
    const pole=b.pole.bind(b)
    b.pole=(key,d,x,y,r,h,...args)=>{
      if(key==='base'&&h===2.62)posts.push(c.frame(d).y+y-1.32)
      pole(key,d,x,y,r,h,...args)
    }
    const railings=[]
    const box=b.box.bind(b)
    b.box=(key,d,x,y,w,h,length,...args)=>{
      if(key==='steel'&&w===.049&&length===2.42)railings.push([d,length])
      box(key,d,x,y,w,h,length,...args)
    }
    b.add=(_,key,matrix)=>{
      assert.ok(matrix.elements.every(Number.isFinite)&&matrix.determinant()>0)
      if(key?.startsWith('Guil platform'))signs.add(key.split(' ').pop())
    }
    const sweep=b.sweep.bind(b)
    b.sweep=(key,a,z,profile,...args)=>{
      if(key==='granite')floors.push(Math.max(...profile.map(p=>p[1]))+c.frame(st.d).y)
      sweep(key,a,z,profile,...args)
    }
    guilTrack(b,g.a,g.b,g)
    const floor=c.line.train.floor-.026
    guilStation(b,st,{nameFor:()=>''},floor)
    assert.ok(railings.length>70)
    const t=c.line.train
    for(let j=0;j<t.count;j++)for(const door of t.doors){
      const d=st.d+c.halfTrain-(j+.5)*t.length-door
      for(const [u,length] of railings)assert.ok(Math.abs(u-d)>(length+t.doorWidth)/2+.25)
    }
    assert.deepEqual([...signs].sort(),['1','2','3','4'])
    assert.equal(posts.length,8)
    posts.forEach((y,i)=>close(y-floor,i<2?26.3:17.5))
    assert.equal(floors.length,3)
    floors.forEach((y,i)=>close(y-floor,i===0?26.3:17.5))
  })
}
