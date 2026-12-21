import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import observations from '../src/seoul/station-survey.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {openStation} from '../src/scene/openStation.ts'
import {stationSurvey} from '../src/scene/station-survey.ts'
import {gapAt} from '../src/scene/way.ts'

test('station finishes address real route and platform pairs and never fall back by name or code',()=>{
  const net=seoulNetwork(db),seen=new Set()
  const colors=['postColor','fascia','beam','band','base','tile','ceiling','floor']
  for(const {route,id,...fields} of observations){
    const key=route+'/'+id
    assert.ok(!seen.has(key)&&net[route]?.stops.some(stop=>stop.code===id),key)
    seen.add(key)
    const survey=stationSurvey(route,id)
    assert.ok(Object.keys(fields).length>0,key)
    for(const [field,value] of Object.entries(fields)){
      if(colors.includes(field)){
        assert.match(value,/^#[0-9a-f]{6}$/i)
        assert.equal(survey[field],Number('0x'+value.slice(1)),key)
      }else if(field==='post'){
        assert.ok(['square','round'].includes(value),key)
        assert.equal(survey.round,value==='round',key)
      }else{
        if(field==='lights')assert.ok(['line','cross','panel','disc'].includes(value),key)
        else assert.ok(['mesh','louver','brace'].includes(field)&&value===true,key)
        assert.equal(survey[field],value,key)
      }
    }
    assert.deepEqual(stationSurvey('',id),{})
  }
  assert.deepEqual(stationSurvey('G','G09'),{})
})

// Record the geometry requests without mounting a scene or uploading meshes.
function outdoor(route,id,dir){
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code===id)
  assert.ok(st.outside)
  const gap=gapAt(c,st.d),e=st.edge
  const aprons=[{left:-e-st.width,right:-e,fence:-1},{left:gap+e,right:gap+e+st.width,fence:1}]
  const b=new Batch(c,{material:()=>({}),has:()=>false,set(){}})
  const calls={box:[],pole:[],sweep:[],rod:[],face:[]}
  for(const [method,list] of Object.entries(calls))b[method]=(...args)=>list.push(args)
  const labels={nameFor:()=>'',ads:[],exit:'exit',led:'led',platform:'platform'}
  openStation(b,st,aprons,labels,c.line.train.floor-.026,gap,()=>{})
  return calls
}

test('round and square post cladding and painted knee braces follow both running directions',()=>{
  const north=stationSurvey('K1','100-3'),east=stationSurvey('K2','214')
  assert.equal(north.round,true)
  assert.equal(east.round,false)
  for(const dir of [1,-1]){
    const yeoncheon=outdoor('K1','100-3',dir)
    assert.ok(yeoncheon.pole.some(([, , , ,r,h,color])=>r===.192&&h>3&&color===north.postColor))
    const gangbyeon=outdoor('K2','214',dir)
    assert.ok(gangbyeon.box.some(([, , , ,w,h,l,color])=>w===l&&h>3&&color===east.postColor))
    assert.ok(gangbyeon.rod.some(([, , ,r,color,width])=>r===.084&&width===.153&&color===east.beam))
  }
})

test('the Wangsimni ceiling grid spans the sides and leaves the stair opening clear',()=>{
  for(const dir of [1,-1]){
    const roof=outdoor('Kd','K210',dir)
    const rails=roof.box.filter(([mat,,,,,h,l])=>mat==='paint'&&h===.103&&l===.04)
    const strips=roof.sweep.filter(([mat,,,profile])=>mat==='paint'&&profile.length===4&&Math.abs(profile[0][1]-profile[1][1]-.094)<1e-6)
    assert.ok(rails.length>100&&strips.length>10)
    const spans=[...new Set(strips.map(([,a,z])=>a+'/'+z))].map(pair=>pair.split('/').map(Number)).sort((a,b)=>a[0]-b[0])
    assert.equal(spans.length,2)
    assert.equal(spans[1][0]-spans[0][1],12)
    assert.ok(rails.every(([,d])=>spans.some(([a,z])=>d>=a&&d<=z)))
  }
})

test('Gyeongchun curved glazing and flat side panels meet their respective roofs',()=>{
  for(const route of ['Kf','KfG'])for(const dir of [1,-1]){
    const galmae=outdoor(route,'P123',dir),cheonmasan=outdoor(route,'P129',dir)
    const sides=galmae.sweep.filter(([mat,,,,color])=>mat==='glass'&&color===stationSurvey(route,'P123').tile)
    assert.equal(sides.length,2)
    for(const [,,,points] of sides){
      const [x,y]=points.at(-1)
      assert.equal(y,5.95)
      assert.ok(galmae.sweep.some(([mat,,,profile])=>mat==='glass'&&profile.some(([u,h])=>Math.abs(x-u)<1e-6&&h===y)))
    }
    const panels=cheonmasan.sweep.filter(([mat,,,,color])=>mat==='base'&&color===stationSurvey(route,'P129').tile)
    assert.equal(panels.length,2)
    assert.ok(cheonmasan.pole.some(([mat,,,,r])=>mat==='lamp'&&r===.19))
  }
})

test('Bosan gable panels leave both tracks clear under the continuous roof light',()=>{
  for(const route of ['K1','K1S'])for(const dir of [1,-1]){
    const {tile,postColor}=stationSurvey(route,'102')
    const {box,sweep,rod}=outdoor(route,'102',dir)
    const panels=box.filter(([mat,,,,w,,,color])=>mat==='base'&&color===tile&&w>3)
    assert.equal(panels.length,4)
    assert.ok(panels.every(([, ,x,,w])=>[0,4.3].every(axis=>Math.abs(x-axis)-w/2>2.5)))
    assert.ok(box.some(([mat,,,,w,,,color])=>mat==='paint'&&w===.23&&color===postColor))
    assert.equal(sweep.filter(([mat,,,points])=>mat==='glass'&&points[0][1]===7.82).length,2)
    assert.ok(rod.some(([mat,,,r,,w])=>mat==='steel'&&r===.046&&w===.079))
  }
})
