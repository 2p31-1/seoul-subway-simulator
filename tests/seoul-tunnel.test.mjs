import assert from 'node:assert/strict'
import {test} from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gapAt,isTube,proportions,sidingAt} from '../src/scene/way.ts'
import {lineNineLinks,openLinks} from '../src/scene/tunnel-links.ts'
import {turnoutsBetween} from '../src/seoul/turnouts.ts'
import {loopLeads,loopWidth} from '../src/scene/nine-loop.ts'
import {boreAt,earlyBores,lineNineArch,saetgangCuts,saetgangPortal,seoulTunnel,tunnelProfile,cityVaults,sharedArch,sillimArch,sillimCuts,lineNineVaults,lineNineWall} from '../src/scene/seoul-tunnel.ts'

function route(key,dir){
  const stops=db[key==='K9X'?'K9':key].stops
  const {plan,tracks}=departure(db,key,dir===1?1:stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
function between(c,a,b){
  const at=name=>c.stations.find(s=>s.stop.name===name).d
  return (at(a)+at(b))/2
}
function segment(c,d){
  const b=new Batch(c,{}),boxes=[],sweeps=[]
  b.box=(...args)=>boxes.push(args)
  b.rod=b.pole=b.quad=()=>{}
  b.sweep=(...args)=>sweeps.push(args)
  assert.ok(seoulTunnel(b,d-24,d+24,isTube(c,d)))
  return {boxes,sweeps}
}

test('Line 9 shares the Yeouido box, Saetgang vault and Seokchon shield across both services and directions',()=>{
  for(const key of ['K9','K9X'])for(const dir of [1,-1]){
    const c=route(key,dir)
    for(const [a,b,shape] of [
      ['여의도','샛강','box'],['샛강','노량진','arch'],['언주','선정릉','arch'],
      ['석촌','송파나루','shield'],['한성백제','올림픽공원','shield']
    ]){
      const d=between(c,a,b)
      const label=key+' '+dir+' '+a+'–'+b
      assert.equal(isTube(c,d),shape==='shield',label)
      assert.equal(lineNineArch(c,d),shape==='arch',label)
      const {boxes,sweeps}=segment(c,d)
      assert.equal(boxes.some(([name])=>name==='column'),shape==='box',label)
      assert.ok(boxes.some(([name])=>name==='lamp'),label)
      const [,start,end,points,,,,shift,,banked,stretch]=sweeps[0]
      assert.equal(banked,false)
      for(const at of [start,d,end]){
        for(const [offset,y] of points){
          const x=shift(at)+offset*stretch(at)
          const road=shape==='shield'?Math.abs(x):Math.min(Math.abs(x),Math.abs(x-gapAt(c,at)))
          if(road<1.77)assert.ok(y>c.line.train.height+.1||y<-.25,label)
          if(road<.3)assert.ok(y>c.line.train.wire+.2||y<-.25,label)
        }
      }
    }
  }
})

test('Rectangular tunnels use unbanded concrete piers elongated in the direction of travel',()=>{
  for(const key of ['K1','K2','K9'])for(const dir of [1,-1]){
    const c=route(key,dir)
    const d=key==='K1'?between(c,'시청','종각'):key==='K2'?between(c,'강남','교대'):between(c,'여의도','샛강')
    const {boxes,sweeps}=segment(c,d)
    const piers=boxes.filter(([name])=>name==='column')
    assert.ok(piers.length>=4)
    for(const [,at,x,,width,,length] of piers){
      assert.equal(x,gapAt(c,at)/2)
      assert.ok(length>=1.8&&length>width*4)
    }
    assert.ok([...boxes,...sweeps].every(([name])=>name!=='paint'))
  }
})

test('Urban arch and shield have separate crowns above the rectangular tunnel roof',()=>{
  for(const shape of ['arch','shield']){
    const profile=tunnelProfile(shape,shape==='shield'?3.42:2.94,5.86)
    assert.ok(profile[0][1]<0&&profile.at(-1)[1]<0)
    assert.ok(Math.max(...profile.map(([,y])=>y))>5.86)
    assert.ok(profile.every(([x,y])=>Number.isFinite(x)&&Number.isFinite(y)))
  }
})

test('Gonghang Market has a continuous centre wall and both National Assembly drives have independent bores',()=>{
  for(const key of ['K9','K9X'])for(const dir of [-1,1]){
    const c=route(key,dir)
    const spans=earlyBores(c)
    assert.deepEqual(spans.map(p=>p.z-p.a),[533,1195,612])
    for(const bore of spans){
      const {a,z,from,to,partition}=bore
      const middle=(a+z)/2
      assert.ok(a>from&&z<to)
      assert.equal(boreAt(c,a-1),undefined)
      assert.equal(boreAt(c,z+1),undefined)
      assert.equal(isTube(c,middle),!partition)
      const {boxes,sweeps}=segment(c,middle)
      assert.equal(boxes.filter(([material])=>material==='column').length,0)
      if(partition){
        assert.equal(lineNineArch(c,middle),true)
        assert.ok(sweeps.some(([material,,,profile])=>material==='cement'&&profile.some(([x,y])=>x===.105&&y>6)))
      }else{
        const rings=sweeps.filter(([material])=>material==='liner')
        assert.equal(rings.length,2)
        assert.equal(rings[1][7](middle),gapAt(c,middle))
      }
      for(let d=a;d<z;d+=2)assert.equal(gapAt(c,d),partition?4.65:8.64)
      for(const d of [a,z])assert.ok(Math.abs(gapAt(c,d+.05)-gapAt(c,d-.05))<.001)
    }
  }
})

test('Saetgang separates two arches and the 916S shaft at the same chainages in both directions',()=>{
  for(const key of ['K9','K9X'])for(const dir of [-1,1]){
    const c=route(key,dir)
    const origin=c.stations.find(s=>s.stop.code==='916').d
    const cuts=saetgangCuts(c)
    assert.deepEqual(cuts.map(d=>Math.round((d-origin)*dir*1000)).sort((a,b)=>a-b),[299000,614420,645720,807096])
    const b=new Batch(c,{}),faces=[]
    b.place=(...args)=>faces.push(args)
    for(const d of cuts){
      assert.notEqual(lineNineArch(c,d-.01),lineNineArch(c,d+.01))
      saetgangPortal(b,d)
    }
    assert.equal(faces.length,4)
    for(const [mesh,,d,centre,,span] of faces){
      const vertices=mesh.getAttribute('position')
      for(let j=0;j<vertices.count;j++){
        const x=centre+vertices.getX(j)*span,y=vertices.getY(j)
        const clearance=Math.min(Math.abs(x),Math.abs(x-gapAt(c,d)))
        if(clearance<1.7)assert.ok(y>c.line.train.height+.12)
        if(clearance<.25)assert.ok(y>c.line.train.wire+.12)
      }
    }
    for(const [s,arch] of [[270,false],[435,true],[630,false],[714,true],[885,false]]){
      const d=origin+s*dir
      assert.equal(lineNineArch(c,d),arch)
      const {boxes}=segment(c,d)
      assert.equal(boxes.some(([name])=>name==='column'),!arch)
      assert.equal(boxes.filter(([name,,,,,,length])=>name==='rubber'&&length===4.72).length,s===630?6:0)
    }
  }
  assert.deepEqual(saetgangCuts(route('Kg',1)),[])
})

test('Gireum–Sungshin and Suseo–Irwon run in one vault without piers, in both directions',()=>{
  for(const [key,from,to] of [['K4','417','418'],['K3','348','349']])for(const dir of [1,-1]){
    const c=route(key,dir),at=code=>c.stations.find(s=>s.stop.code===code)
    const p=at(from),q=at(to),spans=cityVaults(c)
    assert.equal(spans.length,1)
    const [a,z]=spans[0]
    // The vault stays between the two platforms.
    assert.ok(a>Math.min(p.d+p.half*(p.d<q.d?1:-1),q.d+q.half*(p.d<q.d?-1:1)))
    assert.ok(z<Math.max(p.d+p.half*(p.d<q.d?1:-1),q.d+q.half*(p.d<q.d?-1:1)))
    assert.equal(segment(c,(a+z)/2).boxes.some(([name])=>name==='column'),false)
    for(const d of spans[0])assert.notEqual(sharedArch(c,d-.01),sharedArch(c,d+.01))
  }
  assert.deepEqual(cityVaults(route('K2',1)),[])
})

test('Sillim trains share one vault with a clear walkway, and boxes surround every platform',()=>{
  for(const dir of [-1,1]){
    const c=route('Kn',dir),cuts=sillimCuts(c)
    assert.equal(cuts.length,2*(c.stations.length+3))
    for(let i=1;i<cuts.length;i++)assert.ok(cuts[i]>cuts[i-1])
    for(const st of c.stations)assert.equal(sillimArch(c,st.d),false)
    const at=code=>c.stations.find(s=>s.stop.code===code).d
    const d=(at('S406')+at('S407'))/2
    assert.equal(sillimArch(c,d),true)
    const {boxes,sweeps}=segment(c,d)
    assert.equal(boxes.filter(([name])=>name==='column').length,0)
    // The handrails stay outside the guide rails and the car body.
    const mid=gapAt(c,d)/2,rails=sweeps.filter(([name,,,profile])=>name==='steel'&&profile.some(([,y])=>y===1.4))
    assert.equal(rails.length,2)
    for(const [,,,profile] of rails)for(const [x] of profile)assert.ok(mid-Math.abs(x)>c.line.train.width/2+.25)
    const profile=tunnelProfile('arch',mid+2.49,4.53,2.07,2,3.5)
    for(const [x,y] of profile)if(Math.abs(Math.abs(x)-mid)<c.line.train.width/2)assert.ok(y<0||y>c.line.train.height+.3)
  }
  assert.deepEqual(sillimCuts(route('Kg',1)),[])
})
test('The vaults of Line 9 lie at the same places in both directions and clear both roads',()=>{
  for(const key of ['K9','K9X'])for(const dir of [-1,1]){
    const c=route(key,dir),at=code=>c.stations.find(s=>s.stop.code===code).d
    const spans=lineNineVaults(c)
    assert.equal(spans.length,17)
    for(const [code,share,arch] of [
      ['904',.5,false],['907',.5,false],['908',.5,true],['909',.6,false],['917',.3,false],['917',.8,true],
      ['918',.5,true],['919',.5,true],['920',.5,true],['921',.25,true],['921',.7,false],['922',.2,false],['922',.7,true],
      ['923',.4,true],['924',.6,true],['925',.5,true],['926',.5,true],['927',.5,true],['928',.6,true],['929',.1,false],['929',.6,true]
    ]){
      const next=String(Number(code)+1)
      assert.equal(lineNineArch(c,at(code)+(at(next)-at(code))*share),arch,[key,dir,code,share].join())
    }
    // Only Dongjak to Gubanpo and Gonghang Market keep a wall between the roads.
    const walled=spans.filter(p=>p.wall)
    assert.equal(walled.length,1)
    assert.ok(Math.abs(walled[0].z-walled[0].a-478)<8)
    const wall=(at('920')+at('921'))/2
    assert.ok(lineNineWall(c,wall)&&!lineNineWall(c,(at('919')+at('920'))/2))
    assert.ok(segment(c,wall).sweeps.some(([material,,,profile])=>material==='cement'&&profile.some(([x,y])=>x===.105&&y>6)))
    for(const {a,z,wall} of spans)for(let d=a+.5;d<z;d+=5){
      // Clear of the platforms and anything drawn as a tube.
      assert.ok(!isTube(c,d)&&Math.abs(c.nearest(d).d-d)>c.nearest(d).half,[key,dir,d].join())
      const gap=gapAt(c,d),span=proportions(c).side+gap/2
      const roof=x=>2.54+4.05*Math.sqrt(1-((x-gap/2)/span)**2)
      for(const road of [0,gap])for(const o of [-1.6,1.6])assert.ok(roof(road+o)>c.line.train.height+.1,[key,dir,d,gap].join())
      if(wall)assert.ok(gap/2-.19>c.line.train.width/2+.15,[gap,c.line.train.width].join())
    }
  }
  assert.deepEqual(lineNineVaults(route('Kg',1)),[])
})

test('Line 9 crossovers lie clear of walls and piers, and the train sounds over them',()=>{
  for(const dir of [-1,1]){
    const c=route('K9',dir),links=lineNineLinks(c)
    assert.equal(links.length,5)
    for(const l of links){
      // The one before the terminus is in the wide box, the others under vaults.
      const box=c.nearest(l.start).stop.code==='938'
      for(const d of [l.low,l.high])assert.ok(lineNineArch(c,d)!==box&&!lineNineWall(c,d)&&!isTube(c,d))
      const gap=gapAt(c,l.start)
      assert.deepEqual([l.axis(l.start),l.axis(l.end)].map(x=>Math.abs(x-(dir<0?0:gap))<.01),[true,false])
      assert.ok(turnoutsBetween(c,l.low-5,l.high+5).length>0)
      assert.ok(segment(c,(l.low+l.high)/2).sweeps.some(([name])=>name==='chrome'))
    }
  }
  assert.deepEqual(lineNineLinks(route('Kg',1)),[])
})

test('The third road joins the road for Gaehwa on both sides of Sinnonhyeon and before the terminus',()=>{
  for(const dir of [-1,1]){
    const c=route('K9',dir),leads=loopLeads(c),gap=d=>dir<0?0:gapAt(c,d)
    assert.deepEqual(leads.map(l=>c.nearest(l.from).stop.code).sort(),['925','925','938'])
    for(const l of leads){
      const st=c.nearest(l.from),span=(l.from-st.d)*l.out
      assert.ok(Math.abs(l.axis(l.toe)-gap(l.toe))<1e-6&&span>=st.half)
      // It leaves the platform where the station draws it, on the outer side.
      assert.ok((l.axis(l.from)-gap(l.from))*dir>10)
      assert.ok(turnoutsBetween(c,Math.min(l.toe,l.from)-5,Math.max(l.toe,l.from)+5).length>0||dir>0)
      for(let d=l.low;d<=l.high;d+=5)assert.ok(Math.abs(loopWidth(c,d))>=Math.abs(l.axis(d)-gap(d))-1e-6)
    }
    const [stub]=leads.flatMap(l=>l.stub??[])
    assert.ok(Math.abs(Math.abs(stub.axis(stub.end)-gap(stub.end))-4.25)<.01)
    const s=c.stations.find(v=>v.stop.code==='925')
    assert.ok(segment(c,s.d+dir*206).boxes.some(v=>v[0]==='paint'))
  }
})

test('Airport railway crossovers join both roads clear of platforms, tubes and passing loops',()=>{
  for(const dir of [-1,1]){
    const c=route('Ke',dir),links=openLinks(c),count={}
    for(const l of links){
      const st=c.nearest((l.low+l.high)/2),gap=gapAt(c,l.start)
      count[st.stop.code]=(count[st.stop.code]??0)+1
      const first=Math.abs(l.axis(l.start))<.01
      assert.ok(first||Math.abs(l.axis(l.start)-gap)<.01)
      assert.ok(Math.abs(l.axis(l.end)-(first?gapAt(c,l.end):0))<.01)
      for(const d of [l.low,l.high]){
        assert.ok(Math.abs(d-st.d)>st.half&&!isTube(c,d)&&Math.abs(sidingAt(c,d))<.05)
      }
      assert.ok(turnoutsBetween(c,l.low-5,l.high+5).length>0)
      if(c.tunnel(l.low))for(const [name,d,x] of segment(c,(l.low+l.high)/2).boxes)
        assert.ok(name!=='column'||d<=l.low-3||d>=l.high+3,[st.stop.code,d-l.low,x].join())
    }
    assert.deepEqual(count,{A01:2,A06:2,A07:1,A072:1,A10:4,A11:1})
  }
  assert.deepEqual(openLinks(route('K9',1)),[])
})
