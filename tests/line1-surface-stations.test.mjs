import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {platformEnd} from '../src/scene/turnout.ts'
import {forms,gyeonginForm,gyeonginHallRow,hallsOver,soffitAt} from '../src/scene/stations/gyeongin-halls.ts'
import {gyeonginAprons} from '../src/scene/gyeongin-station.ts'
import {gyeonginStation} from '../src/scene/stations/gyeongin.ts'
import {gunzipSync} from 'node:zlib'

const db=JSON.parse(readFileSync('public/data/seoul.json','utf8'))
const labels={korail:true,ads:[],nameFor:()=>''}
function course(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
// Both platforms of the station as the scene builds them.
function aprons(c,st){
  const gap=gapAt(c,st.d),siding=sidingAt(c,st.d)
  if(c.line.code==='K1'&&st.layout==='twin')return gyeonginAprons(st,gap,siding).map(p=>({...p,fence:0}))
  const roads=[0,gap,siding,gap-siding],w=st.width
  if(st.layout==='island'){
    const far=siding>0?siding:gap,first={left:st.edge,right:far-st.edge,fence:0}
    return siding>0?[first,{left:gap-siding+st.edge,right:gap-st.edge,fence:0}]:[first]
  }
  if(st.layout!=='side')return []
  const lo=Math.min(...roads),hi=Math.max(...roads)
  return [{left:lo-st.edge-w,right:lo-st.edge,fence:-1},{left:hi+st.edge,right:hi+st.edge+w,fence:1}]
}

test('Line 1 surface stations keep every running road clear of posts, stairs and halls',()=>{
  let built=0
  const faults=[]
  for(const key of ['K1','K1S','K1D'])for(const dir of [1,-1]){
    const c=course(key,dir)
    for(const st of c.stations){
      if(!gyeonginForm(c,st))continue
      const sides=aprons(c,st)
      if(!sides.length)continue
      const b=new Batch(c,new Map()),a=platformEnd(c,st,-1),z=platformEnd(c,st,1)
      const bad=[]
      const check=(kind,d,left,right,low,high)=>{
        assert.ok([d,left,right,low,high].every(Number.isFinite),`${st.stop.name} ${kind}`)
        if(high<.6||low>4.25)return
        const gap=gapAt(c,d),siding=sidingAt(c,d)
        for(const x of [0,gap,siding,gap-siding])
          if(right>x-1.55&&left<x+1.55)bad.push([kind,(d-st.d).toFixed(1),left.toFixed(2),right.toFixed(2),low.toFixed(2),high.toFixed(2)].join(' '))
      }
      b.add=b.face=b.quad=b.rod=()=>{}
      b.box=(key,d,x,y,w,h)=>check('box '+key,d,x-w/2,x+w/2,y-h/2,y+h/2)
      b.pole=(key,d,x,y,r,h)=>check('pole '+key,d,x-r,x+r,y-h/2,y+h/2)
      b.pipe=()=>{}
      b.sweep=(key,from,to,line,color,u,step,axis)=>{
        for(const d of [from,(from+to)/2,to])for(let i=1;i<line.length;i++){
          const o=axis?.(d)??0,[p,q]=[line[i-1],line[i]]
          check('sweep '+key,d,Math.min(p[0],q[0])+o,Math.max(p[0],q[0])+o,Math.min(p[1],q[1]),Math.max(p[1],q[1]))
        }
      }
      gyeonginStation(b,st,sides,labels,1.07)
      if(bad.length)faults.push(`${key} ${dir} ${st.stop.name} (${bad.length}): ${bad[0]}`)
      assert.ok(z>a)
      built++
    }
  }
  assert.deepEqual(faults,[])
  assert.ok(built>=80,String(built))
})

test('Station halls replace existing city rows and carry the wires at one height',()=>{
  const rows=JSON.parse(gunzipSync(readFileSync('public/data/seoul-buildings.bin')))
  const centres=new Set(rows.map(r=>r[0]+','+r[1]))
  let found=0
  for(const key of centres){
    const [x,z]=key.split(',').map(Number)
    if(gyeonginHallRow(x,z))found++
  }
  assert.equal(found,52)
  for(const dir of [1,-1]){
    const c=course('K1S',dir)
    for(const st of c.stations){
      const hall=gyeonginForm(c,st)?.hall
      if(!hall)continue
      assert.ok(hall.from<hall.to&&hall.left<0&&hall.right>0&&hall.top>10,st.stop.name)
      assert.equal(soffitAt(c,st.d+dir*(hall.from+hall.to)/2),6.46)
    }
    assert.ok(hallsOver(c).length>=18)
  }
  assert.equal(gyeonginForm(course('K2',1),course('K2',1).stations[0]),undefined)
  assert.ok(Object.keys(forms).length>=40)
})

test('Seokgye is one island, and Kwangwoon University one island for trains to Seoul',()=>{
  for(const key of ['K1','K1S','K1D'])for(const dir of [1,-1]){
    const stops=course(key,dir).stations,at=code=>stops.find(s=>s.stop.code===code)
    assert.equal(at('120').layout,'island',key+dir)
    assert.equal(at('119').layout,dir===1?'island':'side',key+dir)
    for(const code of ['118','121'])assert.equal(at(code).layout,'side',key+code)
  }
})

test('Dongducheon, Deokjeong and Uijeongbu have two islands of four faces',()=>{
  for(const key of ['K1','K1S'])for(const dir of [1,-1]){
    const c=course(key,dir)
    for(const code of ['101','105','110']){
      const st=c.stations.find(s=>s.stop.code===code),list=aprons(c,st)
      assert.equal(st.layout,'island',code)
      assert.equal(list.length,2,code)
      for(const p of list)assert.ok(p.right-p.left>8.5&&p.fence===0,code)
    }
  }
})
