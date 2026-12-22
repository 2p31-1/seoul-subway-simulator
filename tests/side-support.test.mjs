import test from 'node:test'
import assert from 'node:assert/strict'
import {BoxGeometry,Vector3} from 'three'
import {SidetrackLevels,drawSidetrackBed,sidetrackBed} from '../src/scene/sidetrack-support.ts'
import {SeoulLand} from '../src/scene/seoul-land.ts'
import {audit} from '../scripts/seoul/audit-sidetracks.mjs'

test('a yard turnout crossing a tile edge has one grade regardless of load order',()=>{
  const yards={'0,0':[[234,0,249,0]],'1,0':[[249,0,264,0],[264,9,249,0],[264,0,279,0]]}
  const terrain={ground:x=>x===279?24:10}
  const nodes=[[234,0],[249,0],[264,0],[264,9],[279,0]]
  const sample=order=>{
    const levels=new SidetrackLevels()
    const at=([x,z])=>levels.at(terrain,yards,{},{line:{code:'K9'}},x,z)
    order.forEach(at)
    return nodes.map(at)
  }
  const y=sample(nodes)
  assert.deepEqual(y,sample(nodes.toReversed()))
  assert.equal(y[4],24)
  assert.ok(y[0]>10&&y[3]>10)
  for(const [i,j] of [[0,1],[1,2],[1,3],[2,4]]){
    const d=Math.hypot(nodes[i][0]-nodes[j][0],nodes[i][1]-nodes[j][1])
    assert.ok(Math.abs(y[i]-y[j])/d<=.080001)
  }
})

test('ballast reaches a low terrain vertex inside the footprint and its edges on a ramp',()=>{
  // A 32 m terrain grid with the (0,0) vertex lowered, split along x+z.
  const land={ground:(x,z)=>12*(x*z<0?Math.max(Math.abs(x),Math.abs(z)):Math.abs(x)+Math.abs(z))/32}
  const row=[-6.2,3.4,8.3,-5.1],length=Math.hypot(14.5,8.5)
  const matrix=sidetrackBed(land,row,5,6)
  const at=(q,r,t)=>new Vector3(q,r,t).applyMatrix4(matrix)
  for(let i=0;i<=50;i++)for(let j=0;j<=20;j++){
    const p=at(j/20-.5,-.5,i/50-.5)
    assert.ok(p.y<=land.ground(p.x,p.z))
  }
  for(const sign of [-1,1]){
    const t=sign*.5/(1+.26/Math.hypot(length,1))
    const top=at(0,.5,t),bottom=at(0,-.5,t)
    assert.ok(Math.abs(top.y-(5.84+sign*.5))<1e-8)
    assert.equal(top.x,bottom.x)
    assert.equal(top.z,bottom.z)
  }
})

test('the Sareung siding keeps both rails over a 13 m change in terrain clearance',()=>{
  // OSM 589240726. Adjacent railway height and terrain sampled from Kf.
  const rows=[[17576.2,-9465,17590.1,-9455],[17590.1,-9455,17602.6,-9445.8]]
  const course={line:{code:'Kf'},dir:1,track:{},stations:[]}
  const rail={adjacent:()=>({distance:10.4,height:57.5}),floor:()=>-Infinity}
  const land=new SeoulLand({},course,{},rail)
  land.yards={'70,-38':rows}
  land.ground=x=>44.31+Math.abs(x-17590.1)*.06
  land.water=()=>false
  const result=audit(land,rows)
  assert.equal(result.beds,2)
  assert.equal(result.joins,1)
  assert.deepEqual(result.examples,[])
  assert.ok(Math.abs(land.formation(17590.1,-9455)-56.92)<1e-8)
})

test('the Yeoju retaining wall reaches the low end and overlaps the gravel cap',()=>{
  // The end levels of this yard road differ by 14 mm while the excavated
  // surface under the two ends differs by 4.31 m.
  const row=[57731.8,31463.1,57748.4,31464.4]
  const terrain={ground:x=>54.5747+(x-row[0])*4.3134/(row[2]-row[0])}
  const parts={}
  drawSidetrackBed({add(shape,key,matrix){parts[key]={shape,matrix}}},
    new BoxGeometry(),terrain,row,58.92,58.9056)
  const wall=parts['seoul-pier'],gravel=parts.stone
  const points=wall.shape.attributes.position
  for(let i=0;i<points.count;i++){
    const p=new Vector3().fromBufferAttribute(points,i).applyMatrix4(wall.matrix)
    if(points.getY(i)<0)assert.ok(p.y<terrain.ground(p.x))
    else{
      const bottom=new Vector3(0,-.5,points.getZ(i)).applyMatrix4(gravel.matrix)
      assert.ok(p.y>bottom.y)
    }
  }
})

test('both directions keep the Yongsan yard below the KTX crossing',()=>{
  const lower=[-761.2,3569.8,-750.9,3559.9],upper=[-779.8,3677.9,-785.1,3691.7]
  const yards={'-4,14':[lower,upper]}
  const terrain={ground:()=>15}
  const rail={adjacent:()=>({distance:11,height:33.35})}
  for(const dir of [1,-1]){
    const course={line:{code:'Kc'},dir,stations:[{stop:{name:'용산'},d:0}]}
    const levels=new SidetrackLevels()
    const level=([x,z])=>levels.at(terrain,yards,rail,course,x,z)+.58
    assert.ok(Math.abs(level(lower)-23.3)<.1)
    assert.ok(level(upper)-level(lower)>9)
  }
})

test('mast foot sits on the shoulder and avoids both neighbouring tracks across a tile edge',()=>{
  const road=[249,30,264,30]
  const course={line:{code:'Kf'},dir:1,track:{},stations:[]}
  const rail={adjacent:()=>({distance:12,height:34}),floor:()=>-Infinity}
  const land=new SeoulLand({},course,{},rail)
  land.ground=()=>25
  land.water=()=>false
  land.yards={'1,0':[road,[249,26.15,264,26.15],[249,33.85,264,33.85]]}
  const result=audit(land,[road])
  assert.equal(result.masts,1)
  assert.equal(result.mastGaps,0)
  const bases=[]
  land.sidetrack({add(_,key,matrix){
    if(key==='cement')bases.push(matrix.elements[14])
  }},road)
  assert.equal(bases.length,2)
  assert.equal(Math.abs(bases[0]-30),2)
  assert.ok(Math.abs(bases[1]-30)<1.92)
})
