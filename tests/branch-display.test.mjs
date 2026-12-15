import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {seoulNetwork} from '../src/seoul/network.ts'
import {branchOptions} from '../src/seoul/branches.ts'
import {drawDiagram} from '../src/seoul/diagram.ts'

const net=seoulNetwork(db)

test('northbound Line 1 continuations show the same Yeoncheon path only once',()=>{
  for(const [key,station] of [['K1G','영등포'],['K1D','의정부'],['K1G','구로']]){
    const routes=branchOptions(net,key,station,-1)
    assert.equal(routes.filter(r=>r.destination==='연천행').length,1)
    for(const r of routes){
      assert.equal(net[r.key].stops[r.index].name,station)
      assert.equal(r.dir,-1)
    }
  }
  assert.deepEqual(branchOptions(net,'K1G','구로',1).map(r=>r.destination),['인천행','신창행','서동탄행'])
})

function diagram(key,index,dir,runs){
  const labels=[],paths=[]
  const ctx={
    scale(){},fillRect(){},beginPath(){},clip(){},rect(){},
    fillText(text,x){if(x===4)labels.push(text)},
    setLineDash(dash){paths.push({dash,points:[]})},
    moveTo(x,y){paths.at(-1).points.push(['move',y])},
    lineTo(x,y){paths.at(-1).points.push(['line',y])},stroke(){}
  }
  drawDiagram({clientWidth:620,clientHeight:200,getContext:()=>ctx},net[key],index,dir,runs,25200)
  return {labels,paths}
}
function run(key,dir,ids){
  return ['1','일반',key,dir,ids.map((id,i)=>[id,i?25200+90*i:0,i===ids.length-1?0:25230+90*i])]
}

test('Line 2 diagram crosses City Hall without disconnecting or drawing a diagonal across the loop',()=>{
  for(const dir of [1,-1]){
    const ids=dir>0?[42,0,1]:[1,0,42]
    const {labels,paths}=diagram('K2',0,dir,[run('K2',dir,ids)])
    const row=labels.indexOf('시청')
    assert.deepEqual(labels.slice(row-1,row+2),ids.map(i=>net.K2.stops[i].name))
    const points=paths[0].points
    assert.equal(points.filter(([op])=>op==='move').length,1)
    assert.ok(points[0][1]<points[2][1]&&points[2][1]<points.at(-1)[1])
  }
})

test('shared Line 5 services use a dashed stroke only for the other branch',()=>{
  for(const [key,other] of [['K5','K5M'],['K5M','K5']]){
    const {paths}=diagram(key,38,1,[run(key,1,[37,38,39]),run(other,1,[37,38])])
    assert.equal(paths[0].dash.length,0)
    assert.ok(paths[1].dash.length>0)
    assert.ok(paths[1].points.at(-1)[1]<paths[0].points.at(-1)[1])
  }
})

test('westbound Line 6 stops at Eungam and Line 9 express uses the original timetable IDs',()=>{
  const west=diagram('K6',7,-1,[])
  assert.equal(west.labels.at(-1),'응암')
  assert.ok(!west.labels.includes('구산'))
  const fast=diagram('K9X',0,1,[run('K9',1,[1,2,3])])
  assert.equal(fast.labels[0],'김포공항')
  assert.equal(fast.paths[0].points[0][1],30)
  assert.equal(fast.paths[0].dash.length,0)
})
