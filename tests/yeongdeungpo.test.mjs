import {test} from 'node:test'
import assert from 'node:assert/strict'
import {gunzipSync} from 'node:zlib'
import {readFileSync} from 'node:fs'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {SeoulLand} from '../src/scene/seoul-land.ts'
import {hanOverpass} from '../src/scene/seoul-roads.ts'
import {openStation} from '../src/scene/openStation.ts'
import {intercityAxis} from '../src/scene/intercity.ts'
import {yeongdeungpoLayout,yeongdeungpoMapped,yeongdeungpoYard} from '../src/scene/yeongdeungpo.ts'

const read=name=>JSON.parse(gunzipSync(readFileSync(new URL('../public/data/'+name+'.bin',import.meta.url))))
const runs=read('service/K1-0'),raster=read('seoul-dem')
function route(key,dir,type){
  const run=type&&runs.find(r=>r[2]===key&&r[1]===type&&r[3]===dir&&
    r[4].some(([i])=>db[key].stops[i][1]==='영등포'))
  if(type)assert.ok(run)
  const start=run?run[4][0][0]:dir===1?0:db[key].stops.length-1
  const {plan,tracks}=departure(db,key,start,dir,run&&{run,at:0,runs:[],day:0})
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code==='139')
  return {c,st}
}

for(const dir of [1,-1]){
  const down=dir===1
  test('Yeongdeungpo has a shared ground formation below the overhead road '+dir,()=>{
    const {c,st}=route('K1',dir)
    assert.equal(st.ground,15.5)
    assert.equal(st.railZ,undefined)
    assert.equal(c.frame(st.d).y,16)
    const land=new SeoulLand(null,c,null,null)
    land.raster=raster
    land.shapeTerrain()
    for(let t=-135;t<=385;t+=10){
      const d=st.d+dir*t
      for(const q of yeongdeungpoLayout(c,st,d)){
        const p=c.place(d,q)
        assert.equal(p.y,16)
        assert.ok(yeongdeungpoMapped(p.x,p.z))
        const depth=p.y-land.ground(p.x,p.z)
        assert.ok(depth>.49&&depth<1.05,'rail-to-ground '+depth+' m at '+t)
      }
    }
    for(const [x,z] of [[-6249,5669],[-6300,5659],[-6363,5662],[-6410,5665],[-6457,5667]]){
      assert.ok(hanOverpass(c,x,z,38)-1.63>c.frame(st.d).y+7.5)
    }
  })
  test('Local, express, shuttle and through services use their own roads at Yeongdeungpo '+dir,()=>{
    for(const [key,type,platform] of [['K1',undefined,down?2:1],['K1','급행',down?4:3],
      ['K1D','일반·급행선',down?4:3],['K1S','급행',down?2:1],['K1G',undefined,5],['K1S','서울 급행',down?8:5]]){
      const {c,st}=route(key,dir,type)
      assert.equal(Number(st.platform),platform)
      assert.equal(st.side,key==='K1G'?dir:-1)
      assert.equal(c.frame(st.d).y,16)
      for(let t=-380;t<=380;t+=20){
        const d=st.d+t*dir,xs=yeongdeungpoLayout(c,st,d)
        assert.equal(xs.length,9)
        assert.ok(xs[platform-1]===0)
        for(let i=1;i<xs.length;i++)assert.ok((xs[i-1]-xs[i])*dir>=4.29)
        for(const towards of [1,-1]){
          const x=intercityAxis(c,{forward:towards*dir},d)
          assert.equal(x,xs[towards===1?(platform===8?8:7):(platform===8?5:6)])
        }
      }
    }
  })
  test('Five unobstructed platform decks and nine rail pairs under Yeongdeungpo hall '+dir,()=>{
    const {c,st}=route('K1',dir)
    const b=new Batch(c,{has:key=>key==='ballast'}),decks=[],heads=[],f=c.line.train.floor-.026
    b.add=()=>{}
    b.sweep=(key,a,z,points,color,tile,step,axis,lum,banked,width)=>{
      assert.ok(z>a)
      if(key==='chrome')heads.push(Math.max(...points.map(p=>p[1])))
      if(key!=='paving-open')return
      decks.push([Math.round(z-a),points[1][1]])
      for(let d=a;d<=z;d+=6){
        for(const x of yeongdeungpoLayout(c,st,d))
          assert.ok(Math.abs(axis(d)-x)-width(d)*points.at(-1)[0]>1.6)
      }
    }
    b.box=(key,d,x,y,w,h)=>{
      if(y+h/2<.1||y-h/2>4.52)return
      for(const axis of yeongdeungpoLayout(c,st,d)){
        assert.ok(Math.abs(x-axis)-w/2>1.6,key+' encroaches on '+axis+' near '+(d-st.d))
      }
    }
    const labels={nameFor:()=>'',exit:'exit',exterior:'exterior'}
    openStation(b,st,[],labels,f,4.3,()=>{})
    assert.deepEqual(decks,[[274,f],[274,f],[274,f],[461,.5],[446,.5]])
    yeongdeungpoYard(b,st,st.d-16,st.d+16)
    // The two active roads use the normal way renderer.
    assert.deepEqual(heads,Array(14).fill(0))
  })
}
