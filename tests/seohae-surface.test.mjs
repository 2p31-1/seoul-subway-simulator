import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {PlatformBatch,platformExits} from '../src/scene/platform-access.ts'
import {openStation} from '../src/scene/openStation.ts'
import {barEdge,barFence,seohae} from '../src/scene/stations/seohae.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'

// Islands lie between a through road and the platform loop next to it.
const labels={exit:'exit',led:'led',platform:'platform',nameFor:far=>far?'other':'here'}
test('Daegok and Neunggok islands stay clear of all four roads and lead up to the bridge',()=>{
  for(const [code,kind] of [['S11','vault'],['S12','wings']])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'Ki',dir===1?0:db.Ki.stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code===code)
    assert.equal(seohae(c,st),kind)
    const gap=gapAt(c,st.d),siding=sidingAt(c,st.d),e=st.edge
    const roads=[0,siding,gap-siding,gap]
    const aprons=[{left:e,right:siding-e,fence:0},{left:gap-siding+e,right:gap-e,fence:0}]
    const b=new PlatformBatch(c,{material:()=>({}),has:()=>true,set(){},ownSign(){}})
    const solids=[],faces=[],box=b.box.bind(b)
    b.box=(...a)=>{solids.push([a[0],a[2],a[4]/2,a[3],a[5]]);box(...a)}
    b.pole=(key,d,x,y,r,h)=>solids.push([key,x,r,y,h])
    b.face=(...a)=>faces.push(a)
    b.sweep=(key,a,z,profile)=>{for(const [x,y] of profile)if(y>.1)solids.push([key,x,0,y,0])}
    openStation(b,st,aprons,labels,c.line.train.floor-.026,gap,()=>{})
    // Neunggok has railings instead of doors along the two inner roads.
    assert.equal(barEdge(c,st),code==='S12')
    if(barEdge(c,st))for(const [x,out] of [[siding-e,1],[gap-siding+e,-1]]){
      const from=solids.length
      barFence(b,st.d-st.half,st.d+st.half,x,out,c.line.train.floor-.026)
      assert.ok(solids.length-from>200)
      for(const [,u] of solids.slice(from))assert.ok((x-u)*out>.3&&(x-u)*out<.5)
    }
    const limit=c.line.train.height+.16
    for(const [key,x,half,y,h] of solids){
      if(y-h/2>limit||y+h/2<0)continue
      for(const road of roads)assert.ok(Math.abs(x-road)-half>=e-.02,code+' '+dir+' '+key+' at '+x+' beside road '+road)
    }
    assert.ok(faces.filter(([k])=>k==='here').length>=4)
    assert.equal(faces.filter(([k])=>k==='here').length,faces.filter(([k])=>k==='other').length)
    const own=faces.filter(([k])=>k.startsWith(code==='S11'?'Daegok board':'Neunggok board'))
    assert.ok(own.length>=4,code)
    // Seen from the same side, the two islands at Daegok point apart.
    if(code==='S11')for(const right of [true,false])for(const near of [true,false])
      assert.ok(own.some(([k])=>k.endsWith(near+' '+right)))
    b.registerExits(st,gap,aprons)
    const exits=platformExits(c,st)
    assert.ok(exits.length>=1&&exits.every(x=>x.endY>7),code+' '+dir+' exits '+exits.length)
  }
})
