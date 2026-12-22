import assert from 'node:assert/strict'
import {test} from 'node:test'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {getGaebong,gaebongJunction,gyeonginAprons} from '../src/scene/gyeongin-station.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'

const runs=[0,1].flatMap(day=>JSON.parse(gunzipSync(
  readFileSync(new URL('../public/data/service/K1-'+day+'.bin',import.meta.url))
))).filter(r=>r[2]==='K1')
const expressCalls=new Set(runs.filter(r=>r[1]==='급행').flatMap(r=>
  r[4].filter(([,arrival],i)=>!i||arrival).map(([i])=>i)))

function corridor(dir,kind){
  const run=runs.find(([,type,,direction,calls])=>dir===direction&&type===(kind==='express'?'급행':'일반')&&
    calls.at(dir===1?-1:0)[0]>=63&&(kind==='guro'?calls.at(dir===1?0:-1)[0]===44:calls.at(dir===1?0:-1)[0]<44))
  const {plan,tracks}=departure(db,'K1',run[4][0][0],dir,{run,at:0,runs:[],day:0})
  return new Course(plan.line,dir,tracks)
}
const close=(a,b)=>assert.ok(Math.abs(a-b)<.0001,`${a} vs ${b}`)

function checkStation(c,st,express){
  // Defer canvas creation but run the same station geometry jobs as the game.
  const station=new Station(c,{has:()=>true},st,{},null,{})
  const bases=[]
  let sliding=0,rails=0
  for(const b of [station.batch,station.slideA,station.slideB,station.steps]){
    b.box=(key,d,x,y,w,h)=>{
      if(key==='glass'&&b===station.slideA&&h>2){
        const setback=st.side*x-st.edge
        assert.ok(setback>.1&&setback<.3)
        sliding++
      }
    }
    b.face=b.pole=()=>{}
    b.sweep=(key,a,z,p,color,repeat,bend,start)=>{
      if(key==='ballast'){
        // Every piece is drawn from its own left side.
        const xs=p.map(([x])=>x+start((a+z)/2))
        bases.push([a,z,Math.min(...xs),Math.max(...xs)])
        assert.ok(Math.max(...p.map(([,y])=>y))<-.42)
      }
    }
  }
  station.batch.pole=(key,d,x,y,r,h)=>{if(key==='rubber'&&h===.392)rails++}
  station.platform()
  station.platformDoors()
  if(st.stop.code==='144')assert.equal(bases.length,0)
  else {
    // The bed is laid in pieces around the openings over the stairs: they run
    // from end to end, never overlap and leave only the openings out.
    const [a,z,l,r]=[0,1,2,3].map(i=>Math[i%2?'max':'min'](...bases.map(b=>b[i])))
    close(a,st.d-st.half)
    close(z,st.d+st.half)
    bases.forEach(([a,z,l,r],i)=>bases.slice(i+1).forEach(([u,v,m,s])=>
      assert.ok(Math.min(z,v)-Math.max(a,u)<1e-6||Math.min(r,s)-Math.max(l,m)<1e-6)))
    const laid=bases.reduce((n,[a,z,l,r])=>n+(z-a)*(r-l),0),whole=(z-a)*(r-l)
    assert.ok(laid<=whole+1e-6&&laid>whole*.95,`${laid} of ${whole}`)
  }
  assert.equal(station.aprons.length,2)
  assert.equal(sliding,express||st.side===1?40:0)
  assert.equal(rails>0,!express)
}

for(const dir of [1,-1])for(const kind of ['local','express','guro']){
  test(`Gyeongin twin platforms and Gaebong crossovers (${kind}, ${dir})`,()=>{
    const c=corridor(dir,kind)
    const twins=c.stations.filter(s=>s.layout==='twin'&&Number(s.stop.code)>=143)
    assert.equal(twins.length,18)
    for(const st of twins){
      const express=expressCalls.has(st.i)
      for(const d of [st.d-st.half,st.d,st.d+st.half]){
        const gap=gapAt(c,d),sid=sidingAt(c,d)
        const [p,q]=gyeonginAprons(st,gap,sid)
        const [l,x,y,r]=[0,sid,gap-sid,gap].sort((a,b)=>a-b)
        close(y-x,4.3)
        close(p.left-l,st.edge)
        close(x-p.right,st.edge)
        close(q.left-y,st.edge)
        close(r-q.right,st.edge)
        close(p.right-p.left,st.width)
        close(q.right-q.left,st.width)
        assert.equal(p.fence,express||st.stop.code==='147'?0:1)
        assert.equal(q.fence,express||st.stop.code==='147'?0:-1)
      }
      if(['143','144','149','160'].includes(st.stop.code))checkStation(c,st,express)
    }
    const terminal=c.stations.find(s=>s.stop.code==='161')
    close(gapAt(c,terminal.d)-terminal.edge*2,terminal.width)
    const plan=getGaebong(c)
    for(const d of [plan.a,plan.z]){
      close(gapAt(c,d-.001),gapAt(c,d+.001))
      close(sidingAt(c,d-.001),sidingAt(c,d+.001))
    }
    for(let d=plan.a;d<=plan.z;d+=.5){
      const roads=plan.roads.map(x=>x(d))
      close(roads[1]-roads[0],4.15)
      close(roads[3]-roads[2],4.15)
      assert.ok(roads[2]-roads[1]>=3.86)
      close(gapAt(c,d),roads[0]+roads[3])
      close(sidingAt(c,d),plan.siding(d))
      if(kind==='guro')close(plan.links[0](d),0)
    }
    for(const [d,near,far] of [[plan.start,1,2],[plan.end,0,3]]){
      close(plan.links[0](d),plan.roads[near](d))
      close(plan.links[1](d),plan.roads[far](d))
    }
    const links=[],ties=[]
    gaebongJunction({course:c,frame:d=>c.frame(d),sweep(){},box(key,d,x,y,w,h){
      if(key==='sleeper')ties.push({d,x,y,w,h})
    }},plan.a,plan.z,plan,(_,a,z,x,axis)=>links.push({a,z,x,axis}))
    assert.equal(links.length,4)
    assert.ok(ties.length>40)
    for(const {d,x,y,w,h} of ties){
      close(y+h/2,-.161)
      assert.ok(plan.roads.every(axis=>Math.abs(axis(d)-x)>=1.235+w/2-.0001))
    }
  })
}
