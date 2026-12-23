import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {MeshBasicMaterial} from 'three'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {gyeonggangStation} from '../src/scene/gyeonggang.ts'
import {railedLoop} from '../src/scene/stations/loop-rail.ts'

test('only the loops of Gonjiam and the Pangyo platform of Bubal have a railing',()=>{
  const railed=dir=>{
    const {plan,tracks}=departure(db,'Kh',dir>0?0:11,dir),course=new Course(plan.line,dir,tracks)
    return course.stations.flatMap(st=>[true,false].filter(near=>railedLoop('Kh',st,dir,near)).map(near=>{
      assert.equal(st.siding,'inner')
      return st.stop.name+(near?' near':' far')
    })).sort()
  }
  assert.deepEqual(railed(1),['곤지암 far','곤지암 near','부발 far'])
  assert.deepEqual(railed(-1),['곤지암 far','곤지암 near','부발 near'])
})

test('hanging signs name the direction of the platform they hang over',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'Kh',dir>0?0:11,dir),course=new Course(plan.line,dir,tracks)
    const f=plan.line.train.floor-.026
    let checked=0
    for(const st of course.stations.filter(s=>['K412','K413','K415','K416','K417','K418','K419'].includes(s.stop.code))){
      const gap=gapAt(course,st.d),e=st.edge,extra=st.siding==='inner'?sidingAt(course,st.d):0
      const aprons=extra?[{left:extra+e,right:-e,fence:1},{left:gap+e,right:gap-extra-e,fence:1}]:
        [{left:-e-st.width,right:-e,fence:-1},{left:gap+e,right:gap+e+st.width,fence:1}]
      const mats=new Map(),kit={has:k=>mats.has(k),set:(k,m)=>mats.set(k,m),keep:m=>m,material:k=>{
        if(!mats.has(k))mats.set(k,new MeshBasicMaterial())
        return mats.get(k)
      }}
      const b=new Batch(course,kit),seen={near:[],far:[]},face=b.face
      b.face=(key,d,x,...rest)=>{
        const m=/^way(\d)$/.exec(key)
        if(m)seen[x<gap/2?'near':'far'].push(+m[1])
        else face.call(b,key,d,x,...rest)
      }
      const labels=new Proxy({wayfinding:['way0','way1','way2','way3']},{get:(o,k)=>k in o?o[k]:'label'})
      gyeonggangStation(b,st,aprons,labels,st.d-st.half,st.d+st.half,f)
      assert.ok(seen.near.length&&seen.near.every(i=>i<2),st.stop.name+' near '+seen.near)
      assert.ok(seen.far.length&&seen.far.every(i=>i>1),st.stop.name+' far '+seen.far)
      checked++
    }
    assert.equal(checked,7)
  }
})
