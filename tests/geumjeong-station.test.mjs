import assert from 'node:assert/strict'
import {test} from 'node:test'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {openStation} from '../src/scene/openStation.ts'
import {gapAt} from '../src/scene/way.ts'
import {geumjeongMapped,geumjeongAprons,geumjeongLevel} from '../src/scene/geumjeong.ts'

const map=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/seoul-yards.bin',import.meta.url))))
const yard=Object.values(map).flat().filter(([x,z])=>Math.abs(x+3060)<150&&Math.abs(z-21495)<205)
const close=(a,b)=>Math.abs(a-b)<1e-6
const geumjeong=[1,2,3,4].map(n=>({left:'left'+n,right:'right'+n,header:'header'+n,name:'name'+n}))
const labels={geumjeong,geumjeongSos:'sos',nameFor:()=>'name',exit:'exit',led:'led',platform:'platform',pole:'pole'}

for(const route of ['K1S','K1D','K4'])for(const dir of [1,-1]){
  test('Geumjeong same-direction transfer and clearance '+route+' '+dir,()=>{
    const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.name==='금정')
    const gap=gapAt(c,st.d),e=st.edge
    const aprons=geumjeongAprons(c,st,gap)
    const b=new Batch(c,{material:()=>({}),has:()=>false,set(){}})
    const calls={box:[],pole:[],sweep:[],rod:[],face:[]}
    for(const [method,list] of Object.entries(calls))b[method]=(...args)=>list.push(args)
    openStation(b,st,aprons,labels,c.line.train.floor-.026,gap,()=>{})
    const four=route==='K4'
    assert.equal(c.doorSide(st),four?1:-1)
    assert.equal(st.layout,'twin')
    assert.ok(close(gap,four?35.492:13.9))
    assert.ok(calls.face.some(([sign])=>sign==='sos'))
    assert.ok(calls.face.some(([sign])=>sign==='led'))
    // The arched bridge must stay on the north side when the train reverses.
    const vault=calls.box.filter(([mat,,,,,,,color])=>mat==='paint'&&color===0x388c83)
    assert.equal(vault.length,12)
    assert.ok(vault.every(([,d])=>dir*(d-st.d)<-57))
    const local=four?2*e+7.5:0
    const axes=[local-2*e-7.5,local,local+13.9/3,gap-local-13.9/3,gap-local,gap-local+2*e+7.5]
    const next=c.stations[st.index+1].stop.name
    const main={군포:3,산본:4,명학:2,범계:1}[next]
    assert.ok(main)
    for(const {left,right,fence:s} of aprons){
      assert.ok(close(right-left,7.5))
      const active=s===st.side
      const n=active?main:5-main,other=({1:2,2:1,3:4,4:3})[n]
      const axis=active?0:gap,edge=axis+s*(e+7.5),companion=edge+s*e
      assert.ok(close(s>0?left:right,axis+s*e))
      const side=calls.face.filter(([,,x])=>x>left&&x<right)
      const stairs=side.filter(([name])=>name==='exit')
      assert.equal(stairs.length,2)
      assert.ok(stairs.some(([,d])=>d<st.d)&&stairs.some(([,d])=>d>st.d))
      assert.equal(side.some(([name])=>name==='led'),active)
      for(const id of [n,other])for(const orientation of ['left','right']){
        const boards=side.filter(([name])=>name===orientation+id)
        assert.ok(boards.length>=4)
        assert.ok(boards.every(([,,x])=>(s*(x-(axis+s*(e+3.75)))>0)===(id===other)))
        for(const [,,x,,,,yaw] of boards){
          const onRight=x>(left+right)/2
          assert.equal(yaw===0?onRight:!onRight,orientation==='right')
        }
      }
      const headers=side.filter(([name])=>name==='header'+other)
      assert.equal(headers.length,40)
      assert.ok(headers.every(([,d,x])=>Math.abs(d-st.d)<101&&close(x,edge-s*.309)))
      const rails=calls.sweep.filter(([mat,,,p])=>mat==='steel'&&p.length===4&&p[1][1]===0&&close(Math.abs((p[1][0]+p[2][0])/2-companion),.751))
      assert.equal(rails.length,2)
      assert.ok(rails.every(([,a,z])=>a<st.d-105&&z>st.d+105))
      for(const delta of [-105,0,105]){
        const {x,z}=b.coord(st.d+delta,companion,0)
        assert.ok(geumjeongMapped(c,x,z))
        const far=b.coord(st.d+delta,axis+(active?-20:20),0)
        assert.ok(!geumjeongMapped(c,far.x,far.z))
      }
    }
    const rails=calls.sweep.filter(([mat,,,p])=>mat==='steel'&&p.length===4&&p[1][1]===0)
    assert.equal(rails.length,8)
    for(const axis of axes.filter(x=>!close(x,0)&&!close(x,gap))){
      for(const o of [-.751,.751])assert.ok(rails.some(([,,,p])=>close((p[1][0]+p[2][0])/2,axis+o)))
    }
    // Every visual road must run into a mapped endpoint or ease onto
    // the running pair. Check the two ends in both driving directions.
    const beds=calls.sweep.filter(([mat,,,p])=>mat==='cement'&&p[0][1]<=-8)
    assert.equal(beds.length,4)
    for(const [,a,z,p,,,,shift] of beds){
      const axis=(p[1][0]+p[2][0])/2
      for(const d of [a,z]){
        const q=axis+shift(d)
        if(!four&&axis>0&&axis<gap){
          assert.ok(close(q,axis<gap/2?0:gapAt(c,d)))
          continue
        }
        const {x,y,z}=b.coord(d,q,0)
        assert.ok(yard.some(([i,j,u,v])=>!geumjeongMapped(c,(i+u)/2,(j+v)/2)&&
          Math.min(Math.hypot(x-i,z-j),Math.hypot(x-u,z-v))<.001))
        assert.ok(close(geumjeongLevel(c,x,z,40)+.593,y))
      }
    }
    for(const [mat,d,x,y,w,h] of calls.box){
      if(y+h/2<0||y-h/2>4.22)continue
      for(const axis of axes)assert.ok(Math.abs(x-axis)-w/2>=e-.04,mat+' at '+(d-st.d)+' x '+x)
    }
  })
}
