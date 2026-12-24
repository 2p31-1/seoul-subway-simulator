// 지도에 쓸 만한 출구가 없는 역에 걸어 들어갈 입구 하나를 놓는다.
//   node scripts/seoul/place-entrances.mjs [--part 0/6] > rows.json     자리 찾기
//   node scripts/seoul/place-entrances.mjs --merge rows.json ...        자료에 합치기
// 도로, 건물, 선로, 물과 비탈을 피한 빈터 중 승강장 계단에 가장 가까운 곳이다. 위치는 추정이며
// 출구 번호를 붙이지 않는다. 역은 그 역이 처음 나오는 계통에서 한 번만 본다.
import fs from 'node:fs'
import {parseArgs} from 'node:util'
import entrances from '../../native/metal/src/port/data/subway-entrances.json' with {type:'json'}
import db from '../../native/assets/data/seoul.json' with {type:'json'}
import {departure,routes} from '../../src/seoul/network.ts'

const file=new URL('../../native/metal/src/port/data/subway-entrances.json',import.meta.url)
const {values:o,positionals}=parseArgs({allowPositionals:true,options:{part:{type:'string',default:'0/1'},merge:{type:'boolean'},only:{type:'string'}}})
const mapped=entrances.filter(e=>!e.node.startsWith('+'))
if(o.merge){
  const rows=positionals.flatMap(f=>fs.readFileSync(f,'utf8').split('\n').filter(l=>l.startsWith('{"node"')).map(l=>JSON.parse(l)))
  rows.sort((a,b)=>a.node<b.node?-1:1)
  // 지도에서 온 줄은 글자 그대로 둔다.
  const kept=fs.readFileSync(file,'utf8').split('\n').filter(l=>l.startsWith('  {')&&!l.startsWith('  {"node":"+')).map(l=>l.replace(/,$/,''))
  fs.writeFileSync(file,'[\n'+[...kept,...rows.map(r=>'  '+JSON.stringify(r))].join(',\n')+'\n]\n')
  console.log(mapped.length+' + '+rows.length)
  process.exit()
}
const {run}=await import('./walk-host.mjs')
const [part,parts]=o.part.split('/').map(Number),seen=new Set(),jobs=[]
// 지도의 하나뿐인 출구가 다른 건물이나 역사에 묻혀 걸어 들어갈 수 없는 역.
const shut=['시청','한대앞','삼동','경기광주']
// 이름이 같은 다른 역은 따로 본다.
const twins={KcS:'신촌',Kc:'양평'}
for(const route of Object.keys(routes)){
  const stops=departure(db,route,0,1).plan.line.stops,names=[]
  for(const {name} of stops)if(!seen.has(name)||twins[route]===name){seen.add(name);if(!o.only||o.only.split(',').includes(name))names.push(name)}
  if(names.length)jobs.push({route,station:stops[0].name,names})
}
// 역 수로 나누어 조각마다 걸리는 시간을 맞춘다.
const load=Array(parts).fill(0),share=new Map()
for(const j of [...jobs].sort((a,b)=>b.names.length-a.names.length)){
  const k=load.indexOf(Math.min(...load));load[k]+=j.names.length+8;share.set(j,k)
}
for(const [i,{route,station,names}] of jobs.entries()){
  if(share.get(jobs[i])!==part)continue
  const rows=await run({route,station,view:'cab',id:'place'},async({host,w,f,c,input})=>{
    w.city.distanceBlocks=()=>{};w.rivers.reflect=()=>{}
    const land=w.city.land,out=[],{person}=f
    const settle=async()=>{
      for(let i=0,quiet=0;i<900&&quiet<2;i++){
        await new Promise(r=>setTimeout(r,0));w.advance()
        quiet=w.surrounded()?quiet+1:0
      }
    }
    const spread=(x,z,W,L,yaw)=>{
      const s=Math.sin(yaw),k=Math.cos(yaw),g=[]
      for(const u of [-W/2,0,W/2])for(const v of [-L/2-4,-L/2,0,L/2])g.push(land.ground(x+k*u+s*v,z-s*u+k*v))
      return Math.max(...g)-Math.min(...g)
    }
    const built=e=>!land.onTrack(e.x,e.z,e.width,e.length,-e.yaw)&&(()=>{
      const s=Math.sin(e.yaw),k=Math.cos(e.yaw),g=[land.ground(e.x,e.z)]
      for(const u of [.13-e.width/2,e.width/2-.13])for(const v of [-e.length/2,e.length/2])g.push(land.ground(e.x+k*u+s*v,e.z-s*u+k*v))
      return Math.max(...g)-Math.min(...g)<=2.5
    })()
    for(const st of c.stations){
      const name=st.stop.name
      if(!input.names.includes(name)||!input.shut.includes(name)&&input.mapped.some(e=>e.station===name&&w.passages.near(st,e)&&built(e)))continue
      host.sim.position=Math.max(0,st.d);w.mode='free';w.core=-999;f.reset('free',st.d);await settle()
      const stairs=w.passages.stairs(st)[0],end=stairs?c.place(stairs.endD,stairs.endX,0):c.place(st.d,0,0)
      const width=3.16,length=7.5,found=[]
      for(let d=st.d-st.half-60;d<=st.d+st.half+60;d+=3)for(let l=-130;l<=130;l+=3){
        if(Math.abs(l)<9)continue
        const q=c.place(d,l,0),fr=c.frame(d),far=Math.hypot(q.x-end.x,q.z-end.z)
        if(far>150)continue
        found.push([far,q.x,q.z,Math.atan2(fr.dz*Math.sign(l),-fr.dx*Math.sign(l)),d])
      }
      found.sort((a,b)=>a[0]-b[0])
      let row,tries=0
      search:for(const limit of [.9,2.2])for(const [far,x,z,side,d] of found){
        if(!Number.isFinite(land.ground(x,z))||land.roofAt(x,z)>-Infinity||land.water(x,z)||land.yard(x,z)||!land.plantingClear(x,z,width))continue
        for(const turn of [0,Math.PI/2,-Math.PI/2,Math.PI]){
          // yaw는 안쪽(+v)을 본다. 되도록 선로를 등지고 연다.
          const yaw=side+turn,s=Math.sin(yaw),k=Math.cos(yaw)
          if(spread(x,z,width,length,yaw)>limit||land.onTrack(x,z,width+2,length+10,-yaw))continue
          let ok=true
          for(const [u,v] of [[-1.9,-4],[1.9,-4],[-1.9,0],[1.9,0],[-1.9,4],[1.9,4],[0,-6],[0,-8.5]]){
            const a=x+k*u+s*v,b=z-s*u+k*v
            if(land.roofAt(a,b)>-Infinity||!land.plantingClear(a,b,1)||land.yard(a,b)||w.city.envelope.floor(a,b,1,1,0)!==-Infinity){ok=false;break}
          }
          if(!ok)continue
          // 가로등, 나무와 담도 피한다. 가까운 곳만 지어져 있다.
          f.position.set(x,land.ground(x,z)+1.62,z);f.distance=d;w.core=-999;await settle()
          // 스무 번 막히면 지형만 보고 정한다.
          if(tries++<20)for(const v of [-7.5,-5,-2.5,0,2.5])if(ok){
            const a=x+s*v,b=z+k*v,y=land.ground(a,b),g=person.footing(a,y+.1,b,.5,v<-4?.8:1.7)
            if(g===undefined||g-y>.7)ok=false
          }
          if(!ok)continue
          row={node:'+'+name+(input.twin===name?' '+c.line.code:''),station:name,exit:'',x:+x.toFixed(2),z:+z.toFixed(2),yaw:+Math.atan2(s,k).toFixed(6),width,length,roof:'glass',wall:'glass',tint:9746865,
            en:st.stop.en,above:!c.tunnel(st.d),curb:false,apron:[1.2,1.2,3,1.2]}
          out.push(row,[name,'far',Math.round(far),'limit',limit])
          break search
        }
      }
      if(!row)out.push([name,'자리 없음',found.length])
    }
    return out
  },{names,mapped,shut,twin:twins[route]})
  for(const r of rows)console.log(JSON.stringify(r))
}
