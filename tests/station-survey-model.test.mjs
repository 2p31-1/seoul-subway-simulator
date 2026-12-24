import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import glazing from '../native/metal/src/port/data/station-glazing.json' with {type:'json'}
import observations from '../native/metal/src/port/data/station-survey.json' with {type:'json'}
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {openStation} from '../src/scene/openStation.ts'
import {stationSurvey} from '../src/scene/station-survey.ts'
import {gapAt} from '../src/scene/way.ts'
import {elevated} from '../src/scene/stations/line2-finish.ts'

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
        if(field==='lights')assert.ok(['line','cross','along','panel','disc','flood','dash'].includes(value),key)
        else assert.ok(['mesh','louver','brace','edgeStrip'].includes(field)&&value===true,key)
        assert.equal(survey[field],value,key)
      }
    }
    assert.deepEqual(stationSurvey('',id),{})
  }
  assert.deepEqual(stationSurvey('G','G09'),{})
})

// Record the geometry requests without mounting a scene or uploading meshes.
let cached
function outdoor(route,id,dir,change){
  if(cached?.line.code!==route||cached.dir!==dir){
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
    cached=new Course(plan.line,dir,tracks)
  }
  const c=cached,st=c.stations.find(s=>s.stop.code===id)
  assert.ok(st.outside)
  const gap=gapAt(c,st.d),e=st.edge
  const aprons=[{left:-e-st.width,right:-e,fence:-1},{left:gap+e,right:gap+e+st.width,fence:1}]
  const b=new Batch(c,{material:()=>({}),has:key=>key.startsWith('line2-'),set(){}})
  const calls={box:[],pole:[],sweep:[],rod:[],face:[]}
  for(const [method,list] of Object.entries(calls))b[method]=(...args)=>list.push(args)
  const labels={nameFor:()=>'name',ads:['ad','ad','ad','ad'],exit:'exit',led:'led',platform:'platform',pole:'pole'}
  const f=c.line.train.floor-.026
  openStation(b,change?{...st,...change}:st,aprons,labels,f,gap,()=>{})
  Object.assign(calls,{st,aprons,f,gap,look:elevated(c,st)})
  return calls
}

test('round and square post cladding and painted knee braces follow both running directions',()=>{
  const north=stationSurvey('K1','100-3'),east=stationSurvey('K2','212')
  assert.equal(north.round,true)
  assert.equal(east.round,false)
  for(const dir of [1,-1]){
    const yeoncheon=outdoor('K1','100-3',dir)
    assert.ok(yeoncheon.pole.some(([, , , ,r,h,color])=>r===.165&&h>3&&color===north.postColor))
    const square=outdoor('K2','212',dir)
    assert.ok(square.box.some(([, , , ,w,h,l,color])=>w===l&&h>3&&color===east.postColor))
    assert.ok(square.rod.some(([, , ,r,color,width])=>r===.084&&width===.153&&color===east.beam))
  }
})

test('Line 2 elevated sheds keep both tracks and the walkway beside their stairs clear',()=>{
  for(const dir of [1,-1])for(const id of ['210','213','214','215','231','232','233']){
    const {box,pole,rod,sweep,look,f,gap,aprons,st}=outdoor('K2',id,dir)
    assert.ok(look,id)
    const upright=[...box.map(([,d,x,y,w,h])=>[d,x,y,w,h]),...pole.map(([,d,x,y,r,h])=>[d,x,y,2*r,h])]
    for(const [,x,y,w,h] of upright){
      // Clear box of a car, from the rail head to its roof.
      if(y+h/2<.2||y-h/2>4.3||h>4)continue
      for(const road of [0,gap])assert.ok(Math.abs(x-road)-w/2>1.6,`${id} ${x} ${y}`)
    }
    // Nothing stands on the passenger side between the yellow strip and the posts.
    for(const [d,x,y,w,h] of upright)if(Math.abs(d-st.d)<st.half-.1&&y-h/2<f+1.9&&y+h/2>f+.1&&w<1.8){
      const from=Math.min(...aprons.map(p=>Math.abs(x-(p.fence<0?p.right:p.left))))
      if(aprons.some(p=>x>p.left&&x<p.right))assert.ok(from>1.6,`${id} ${x} ${y} ${from}`)
    }
    assert.ok([...sweep,...rod].length>50)
  }
})

test('the Wangsimni coffers span the sides and leave the stair opening clear',()=>{
  for(const dir of [1,-1]){
    const roof=outdoor('Kd','K210',dir)
    const ribs=roof.sweep.filter(([mat,,,profile])=>mat==='base'&&profile.length===4&&Math.abs(profile[0][1]-profile[1][1]-.07)<1e-6)
    const split=ribs.filter(([,a,z])=>ribs.some(([,u])=>Math.abs(u-z-12.2)<1e-6)||ribs.some(([,,v])=>Math.abs(a-v-12.2)<1e-6))
    assert.ok(ribs.length>10&&split.length>=2)
    const cross=roof.box.filter(([mat,,,y,,h,l])=>mat==='base'&&h===.07&&l===.42&&y>4)
    assert.ok(cross.length>100)
    // The slab over the tracks stays above the wire and its hangers.
    const slab=roof.sweep.filter(([mat,,,profile])=>mat==='cement'&&profile.length===5&&profile[1][1]===7.3)
    assert.equal(slab.length,1)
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
      .filter(([,,,points])=>points[0][1]===-1.3)
    assert.equal(panels.length,2)
    assert.ok(cheonmasan.pole.some(([mat,,,,r])=>mat==='canopy-lamp'&&r===.19))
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
    assert.equal(sweep.filter(([mat,,,points,color])=>mat==='base'&&color===0x7fd9bb&&points[0][1]===7.82).length,2)
    assert.ok(rod.some(([mat,,,r,,w])=>mat==='steel'&&r===.046&&w===.079))
  }
})

test('photographed window walls sit only behind plain side platforms in both directions',()=>{
  const net=seoulNetwork(db)
  const used=new Set()
  for(const route of Object.keys(net))for(const dir of [1,-1]){
    for(const {code:id} of net[route].stops){
      const key=route.slice(0,2)+'/'+id
      if(!(key in glazing))continue
      const [sill,head,pitch,frame]=glazing[key]
      assert.ok(sill>0&&head>sill&&pitch>0)
      assert.match(frame,/^#[0-9a-f]{6}$/i)
      const {sweep,f,aprons,gap,look}=outdoor(route,id,dir)
      used.add(key)
      // Sindaebang to Daerim draw their windows with the rest of the shed.
      if(look){
        assert.ok(Math.abs(look.sill-sill)<.12,key)
        assert.equal(sweep.filter(([mat,,,points])=>mat==='glass'&&points[0][1]===f+look.sill&&points[1][1]===f+look.head).length,2,key)
        continue
      }
      const windows=sweep.filter(([mat,,,,color])=>mat==='glass'&&(color===0xb8d0dc||color===0x7ac4cc||key==='K1/P171'&&color===0x63b59c))
      assert.equal(windows.length,2,key)
      for(const [i,[,,,points]] of windows.entries()){
        const x=i===0?aprons[0].left:aprons[1].right
        assert.deepEqual(points,[[x,f+sill],[x,f+head]])
        assert.ok(x<-4||x>gap+4,key)
      }
    }
  }
  assert.equal(used.size,Object.keys(glazing).length)
  for(const change of [{siding:'outer'},{layout:'island'}]){
    const {sweep}=outdoor('K1','100',1,change)
    assert.ok(!sweep.some(([mat,,,,color])=>mat==='glass'&&color===0xb8d0dc))
  }
})

test('distant signs on either world axis need extra space for float32 rounding',()=>{
  const stations={K1S:['P165','P166','P169','P171','P177'],Kf:['P139'],KfG:['P139'],Kc:['K133','K137','K115']}
  for(const dir of [1,-1])for(const [route,ids] of Object.entries(stations))for(const id of ids){
    const {face,box}=outdoor(route,id,dir)
    const extra=['P165','K115'].includes(id)?0:.015
    const found=new Set()
    for(const [key,d,x,y] of face){
      // Boards on the columns under a viaduct have their own backing.
      if(y<0)continue
      // Older stations use grey post plates, the surveyed Line 1 ones blue.
      const back={pole:box.some(([,,,,,,,color])=>color===0x24548f)?0x24548f:0x8f9395,platform:0x22272b,led:0x22272b,name:0x4a5055,ad:0x575c63}[key]
      // The name pillar on the square below a viaduct is not a platform sign.
      if(!back||y<0)continue
      const [,, , ,width,,length]=box.find(([,at,q,h,,,,color])=>color===back&&h===y&&Math.hypot(d-at,x-q)<.12)
      const offset=key==='platform'||key==='led'?length/2+.006:width/2+(key==='name'?.004:.005)
      assert.ok(box.some(([,at,q,h,,,,color])=>color===back&&h===y&&Math.abs(Math.hypot(d-at,x-q)-offset-extra)<1e-8))
      found.add(key)
    }
    assert.ok(found.has('pole')&&found.has('platform')&&found.has('name'))
  }
})

test('railway platform decks rest on purlins and beams that meet above the posts',()=>{
  for(const [route,id] of [['Kc','K111'],['Kd','K259']])for(const dir of [1,-1]){
    const m=outdoor(route,id,dir)
    const decks=m.sweep.filter(([mat])=>mat==='roof-deck')
    assert.ok(decks.length,route+id)
    for(const [, , ,profile] of decks){
      const middle=Math.max(...profile.map(p=>p[1])),edge=Math.min(...profile.map(p=>p[1]))
      assert.ok(Math.abs(middle-edge-.2)<1e-6)
      const purlins=m.sweep.filter(([mat, , ,p])=>mat==='steel'&&p.length===4&&Math.abs(p[0][1]-p[1][1]-.09)<1e-6)
      assert.ok(purlins.length>=6&&purlins.every(([, , ,p])=>p[1][1]>edge-.1&&p[0][1]<middle))
    }
  }
  assert.equal(outdoor('Kd','K210',1).sweep.filter(([mat])=>mat==='roof-deck').length,0)
})

test('contact shadows of the stair posts end at the edge of a narrow platform',()=>{
  for(const [route,id] of [['Kc','K113'],['Kc','K117'],['Kf','K117']])for(const dir of [1,-1]){
    const m=outdoor(route,id,dir),marks=m.face.filter(([mat, , , , ,h])=>mat==='shadow'&&h===2.8)
    assert.ok(marks.length,id)
    for(const [, ,x, ,w] of marks)
      assert.ok(m.aprons.some(p=>x-w/2>p.left-1e-6&&x+w/2<p.right+1e-6),id)
  }
})

test('floodlights hang on both sides of the columns inside the platform',()=>{
  for(const id of ['K112','K113','K328','K331'])for(const dir of [1,-1]){
    const {box,sweep,aprons}=outdoor('Kc',id,dir)
    const lamps=box.filter(([, , , ,w,h,l])=>w===.34&&h===.045&&l===.24)
    assert.ok(lamps.length>=12,id)
    for(const [, ,x] of lamps)assert.ok(aprons.some(p=>x>p.left+.3&&x<p.right-.3),id)
    // No continuous strip remains above the doors.
    assert.equal(sweep.filter(([key,a,z])=>/lamp$/.test(key)&&z-a>60).length,0,id)
  }
})

test('single tubes hang in broken rows with a gap of about their own length',()=>{
  for(const id of ['K115','K120','K137','K334'])for(const dir of [1,-1]){
    const {box}=outdoor('Kc',id,dir),rows=new Map()
    for(const [key,d,x, ,w, ,l] of box)if(/lamp$/.test(key)&&w===.144&&l===1.24){
      const k=x.toFixed(2);rows.set(k,[...rows.get(k)??[],d])
    }
    assert.ok(rows.size>=2,id)
    for(const row of rows.values()){
      row.sort((p,q)=>p-q)
      for(let i=1;i<row.length;i++)assert.ok(row[i]-row[i-1]>1.24*1.6&&row[i]-row[i-1]<1.24*2.2,id)
    }
  }
})
