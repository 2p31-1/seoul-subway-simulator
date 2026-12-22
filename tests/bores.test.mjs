import assert from 'node:assert/strict'
import {test} from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {boreEnds,boreForm,surveyedBores} from '../src/scene/bores.ts'
import {gapAt,isTube,proportions,sidingAt} from '../src/scene/way.ts'
import {seoulTunnel} from '../src/scene/seoul-tunnel.ts'

function route(key,dir){
  const stops=db[key].stops,{plan,tracks}=departure(db,key,dir===1?1:stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const between=(c,a,b,t)=>{
  const at=name=>c.stations.find(s=>s.stop.name===name).d
  return at(a)+(at(b)-at(a))*t
}

test('Shinbundang and GTX-A tunnels follow the cab video in both directions',()=>{
  for(const [key,from,to,t,form] of [
    ['Kg','신사','논현',.3,'arch'],['Kg','논현','신논현',.5,'divided'],['Kg','청계산입구','판교',.5,'arch'],
    ['Kg','청계산입구','판교',.92,undefined],['Kg','판교','정자',.15,undefined],['Kg','상현','광교중앙',.8,undefined],
    ['KoS','동탄','구성',.5,'arch'],['KoS','구성','성남',.965,'ring'],
    ['KoS','구성','성남',.9,'arch'],['KoS','수서','성남',.25,'divided'],['Ko','대곡','연신내',.57,'divided'],['Ko','연신내','서울역',.5,'arch']
  ])for(const dir of [1,-1]){
    const c=route(key,dir),d=between(c,from,to,t)
    assert.equal(boreForm(c,d),form,[key,dir,from,to,t].join(' '))
    assert.equal(isTube(c,d),form==='ring')
  }
  assert.deepEqual(boreEnds(route('Kh',1)),[])
})

test('Surveyed tunnel stretches do not overlap or reach a platform',()=>{
  for(const key of ['Kg','Ko','KoS'])for(const dir of [1,-1]){
    const c=route(key,dir),bores=surveyedBores(c)
    bores.forEach((p,i)=>{
      assert.ok(p.z>p.a)
      if(i)assert.ok(p.a>=bores[i-1].z-1e-6)
      for(const st of c.stations)assert.ok(p.z<st.d-st.half||p.a>st.d+st.half,st.stop.name)
      // An arch or a dividing wall never meets a widened station throat.
      if(p.form==='arch')for(let d=p.a;d<p.z;d+=20)assert.ok(Math.abs(sidingAt(c,d))<.01)
    })
  }
})

test('Low wall fittings stay clear of the trains',()=>{
  for(const [key,from,to,t] of [['Kg','양재','양재시민의숲',.5],['Kg','논현','신논현',.5],['Ko','연신내','서울역',.5],['KoS','구성','성남',.965]]){
    const c=route(key,1),d=between(c,from,to,t),b=new Batch(c,{}),boxes=[]
    b.box=(...args)=>boxes.push(args);b.rod=()=>{};b.sweep=()=>{}
    seoulTunnel(b,d-24,d+24,isTube(c,d))
    const lamps=boxes.filter(([name])=>name==='lamp')
    assert.ok(lamps.length>=(key==='KoS'?2:4))
    for(const [name,at,x,y,w,h] of boxes){
      if(y-h/2>c.line.train.height||y+h/2<0)continue
      for(const road of isTube(c,d)?[0]:[0,gapAt(c,at)])assert.ok(Math.abs(x-road)-w/2>1.7,name+' '+x)
    }
    for(const [,at,x,y] of lamps)if(isTube(c,d))assert.ok(Math.hypot(x,y-proportions(c).cy)<proportions(c).tubeR)
  }
})
