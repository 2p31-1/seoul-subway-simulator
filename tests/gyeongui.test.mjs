import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {gyeonguiMargin,outerRail} from '../src/scene/gyeongui.ts'
import {barriers,verge} from '../src/scene/verge.ts'

const runs=['Kc','KcS'].flatMap(code=>[1,-1].map(dir=>{
  const {plan,tracks}=departure(db,code,dir>0?0:17,dir)
  return new Course(plan.line,dir,tracks)
}))
const at=(course,from,to,f)=>{
  const stop=name=>course.stations.find(s=>s.stop.name===name).d
  return stop(from)+(stop(to)-stop(from))*f
}
const batch=course=>({
  course,kit:{has:()=>true},boxes:[],blocks:[],sweeps:[],
  box(...args){this.boxes.push(args)},
  block(...args){this.blocks.push(args)},
  sweep(...args){this.sweeps.push(args)}
})

test('the Munsan and Susaek fans remain on the mapped side in both Gyeongui services',()=>{
  for(const c of runs){
    for(const [from,to,f] of [['문산','파주',.38],['행신','강매',.5],['한국항공대','수색',.59]]){
      const d=at(c,from,to,f),right=c.dir*c.layoutSign(d)
      assert.equal(gyeonguiMargin(c,d,right).kind,'yard')
      assert.notEqual(gyeonguiMargin(c,d,-right)?.kind,'yard')
    }
    const field=at(c,'파주','월롱',.45)
    assert.equal(gyeonguiMargin(c,field,c.dir*c.layoutSign(field)).kind,'field')
    assert.equal(gyeonguiMargin(c,at(c,'수색','디지털미디어시티',.5),1),undefined)
  }
  assert.equal(gyeonguiMargin({line:{code:'Ki'}},0,1),undefined)
})

test('Wollong stack has one owner at a stream boundary and stable coordinates across directions',()=>{
  let reference
  for(const c of runs){
    const d=at(c,'파주','월롱',.825),right=c.dir*c.layoutSign(d),b=batch(c)
    assert.equal(verge(b,d-30,d,right,()=>0),true)
    assert.equal(b.blocks.length,0)
    assert.equal(verge(b,d,d+30,right,()=>0),true)
    const apron=b.blocks.filter(([key])=>key==='cement')
    assert.equal(apron.length,1)
    const [,x,y,z,,h]=apron[0]
    const p=c.frame(d)
    assert.ok(Math.hypot(p.x-x,p.z-z)>35)
    assert.ok(b.blocks.some(([key])=>key==='paint'))
    for(const [key,,cy,,,ch] of b.blocks)if(key==='paint')assert.ok(cy-ch*.5>=y+h*.5)
    if(reference)assert.deepEqual(b.blocks,reference)
    reference=b.blocks
  }
})

test('Pungsan cutting replaces both slopes and carries one footbridge above the wires',()=>{
  for(const c of runs){
    const d=at(c,'풍산','백마',.503),b=batch(c)
    for(const side of [-1,1])assert.equal(verge(b,d-29,d+31,side,()=>side<0?0:4.5),true)
    const decks=b.boxes.filter(([key,,,,w])=>key==='cement'&&w===19)
    assert.equal(decks.length,1)
    const [,,,y,,h]=decks[0]
    assert.ok(y-h/2>7)
    const walls=b.sweeps.filter(([key])=>key==='cement').filter(([,,,profile])=>
      profile.some(([,y])=>y>5)&&profile.some(([,y])=>y<0))
    assert.equal(walls.length,2)
  }
})

test('Haengsin amber hood and Gangmae striped panels face the mapped left side towards Seoul',()=>{
  for(const c of runs)for(const [from,to,style] of [['능곡','행신','hood'],['강매','한국항공대','stripe']]){
    const d=at(c,from,to,.55),[run]=barriers(c,d-30,d+30)
    assert.equal(run.style,style)
    assert.equal(run.side*c.layoutSign(d)*c.dir,-1)
    assert.ok(run.first<run.a&&run.z<run.last)
  }
})

test('yard-side screens sit outside the other service even where tracks fan apart',()=>{
  const sections=[['대곡','능곡',.58,.79],['능곡','행신',.44,.7],
    ['행신','강매',.2,.79],['강매','한국항공대',.08,.87]]
  for(const [from,to,a,z] of sections)for(let f=a;f<=z;f+=.002){
    const frames=runs.map(c=>c.frame(at(c,from,to,f)))
    for(const [i,c] of runs.entries()){
      const d=at(c,from,to,f),side=-c.dir*c.layoutSign(d),p=frames[i]
      const mapped=Math.max(...frames.map(q=>((q.z-p.z)*p.dx-(q.x-p.x)*p.dz)*-c.dir))
      const offset=outerRail(c,d,side)-mapped
      assert.ok(offset>-.75&&offset<3,from+' '+c.line.code+' '+c.dir+' '+f+' '+offset)
      assert.equal(outerRail(c,d,-side),0)
    }
  }
})

test('both roads through Sinchon pass the same bores on the way to Seoul Station',()=>{
  // OSM distances past Gajwa and Sinchon, in metres.
  const wanted=[['가좌',1667,1747],['신촌',114,942],['신촌',1423,1804]]
  for(const c of runs.filter(c=>c.line.code==='KcS')){
    const stop=name=>c.stations.find(s=>s.stop.name===name).d
    for(const [from,a,z] of wanted){
      const origin=stop(from)
      assert.ok(c.tunnel(origin+c.dir*(a+z)/2),`${c.dir} ${from} ${a}-${z}`)
    }
    for(const name of ['가좌','신촌','서울역'])assert.equal(c.tunnel(stop(name)),false,name)
    assert.equal(c.tunnel(stop('신촌')+c.dir*1180),false)
  }
})
