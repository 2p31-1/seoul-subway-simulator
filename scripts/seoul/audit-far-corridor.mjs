// node scripts/seoul/audit-far-corridor.mjs [K1 Kc ...]
// Render one drone window per surface service and direction at both detail
// levels. Check the actual uploaded strip edges, not just the source OSM rows.
import {Scene} from 'three'
import {FarCorridor} from '../../src/scene/far-corridor.ts'
import {corrected} from '../../src/scene/road-grade.ts'
import {farBridgeDeck} from '../../src/scene/han-crossings.ts'
import {routes} from '../../src/seoul/network.ts'
import {scenery} from './audit-sidetracks.mjs'

function surface(c){
  const zones=c.track.zones,last=c.stations.at(-1)
  const open=[]
  for(let i=0;i<zones.length;i++){
    if(zones[i][1])continue
    const a=i?zones[i][0]:c.stations[0].d-c.stations[0].half
    const b=zones[i+1]?.[0]??last.d+last.half
    if(open.at(-1)?.[1]===a)open.at(-1)[1]=b
    else open.push([a,b])
  }
  return open
}

function sample(c,open){
  const site={K1:['용산',1540],K7:['자양',640],Kc:['서빙고',600],K4:['한대앞',400]}[c.line.code]
  if(site){
    const d=c.stations.find(s=>s.stop.name===site[0])?.d+site[1]*c.dir
    if(open.some(([a,b])=>a<=d&&d<=b))return d
  }
  const [a,b]=open.reduce((p,q)=>q[1]-q[0]>p[1]-p[0]?q:p)
  return (a+b)/2
}

// Independent near-side nodes. Dedicated bridges and submerged or
// obstructed rows have different geometry and are audited separately.
function roadNodes(land,x,z){
  const u=Math.floor(x/250),v=Math.floor(z/250)
  const near=new Map(),handoff=new Map()
  for(const ring of [2,3]){
    for(let i=u-ring;i<=u+ring;i++)for(let j=v-ring;j<=v+ring;j++){
      if(Math.max(Math.abs(i-u),Math.abs(j-v))!==ring)continue
      for(const row of corrected(land.roads[i+','+j]??[])){
        const [x,z,s,t,w,bridge,,,freeway]=row
        if(Math.hypot(s-x,t-z)<1||ring===3&&(bridge&&w>=7||farBridgeDeck(row,land.c)))continue
        const p=land.roadSurface.known(row)
        if(!p||p.roof>Math.min(p.a,p.b)-.7&&p.roof<Math.max(p.a,p.b)+9.1-1e-6)continue
        if(!bridge&&!freeway&&p.a+p.b<12.6&&land.water((x+s)/2,(z+t)/2))continue
        for(const [a,b,h] of [[x,z,p.a],[s,t,p.b]]){
          const key=a+','+b
          if(ring===2)near.set(key,[a,b,h])
          else if(near.has(key))handoff.set(key,near.get(key))
        }
      }
    }
  }
  return Array.from(handoff.values())
}

function verify(scene,c,open,[a,b],range,nodes){
  const issues=[],edges=[],triangles={}
  const streets=[]
  for(const {name,geometry:g} of scene.children){
    const count=g.drawRange.count
    triangles[name]=count/3
    if(count===0)continue
    const {position:p,sectionData:field}=g.attributes
    if(!Number.isFinite(count)||count%6||count>g.index.count||count/6*4>p.count){
      issues.push('invalid draw range '+name)
      continue
    }
    const mid=(i,coord)=>(p.getComponent(i,coord)+p.getComponent(i+1,coord))/2
    for(let i=0;i<count/6*4;i++){
      if(!Number.isFinite(p.getX(i)+p.getY(i)+p.getZ(i)+field.getX(i)+field.getY(i)+field.getZ(i)+field.getW(i))){
        issues.push('invalid vertex '+name+' #'+i)
        break
      }
      if(name==='Distant track'&&field.getY(i)<0&&i%2===0)edges.push([mid(i,0),mid(i,1),mid(i,2)])
      if(name==='Distant streets'&&field.getY(i)>0&&i%4===0){
        const x=mid(i,0),y=mid(i,1),z=mid(i,2)
        streets.push({x,y,z,dx:mid(i+2,0)-x,dy:mid(i+2,1)-y,dz:mid(i+2,2)-z})
      }
    }
  }
  // Include short daylight sections between tunnels. Expect each portal,
  // detailed-track handoff and outer edge within Float32 metre precision.
  let checks=0
  for(const [from,to] of [[a-range,a],[b,b+range]]){
    for(const [start,end] of open){
      const lo=Math.max(from,start),hi=Math.min(to,end)
      if(hi-lo<.0001)continue
      for(const d of [lo,hi]){
        const p=c.frame(d)
        if(!edges.some(([x,y,z])=>Math.hypot(p.x-x,p.y-.19-y,p.z-z)<.025))
          issues.push('missing track edge at '+d)
        checks++
      }
    }
  }
  if(!checks&&edges.length)issues.push('unexpected surface track')
  for(const [x,z,y] of nodes){
    const joined=streets.some(s=>{
      const u=x-s.x,v=z-s.z
      if(Math.abs(u)>Math.abs(s.dx)+.03||Math.abs(v)>Math.abs(s.dz)+.03)return false
      const t=Math.max(0,Math.min(1,(s.dx*u+s.dz*v)/(s.dx*s.dx+s.dz*s.dz)))
      return Math.hypot(u-t*s.dx,y-s.y-t*s.dy,v-t*s.dz)<.025
    })
    if(!joined)issues.push('missing road joint at '+x+','+z)
  }
  return {checks,roadChecks:nodes.length,triangles,issues}
}

const selected=process.argv.slice(2)
for(const key of selected.length?selected:Object.keys(routes))for(const dir of [1,-1]){
  const land=scenery(key,dir),c=land.c,open=surface(c)
  if(!open.length){
    console.log(JSON.stringify({key,dir,skipped:'underground'}))
    continue
  }
  const scene=new Scene(),far=new FarCorridor(scene,c,land,land.roads,land.roadSurface)
  const d=sample(c,open),{x,z}=c.frame(d),i=Math.floor(d/60)
  const extent=[(i-Math.ceil((c.halfTrain+570)/60))*60,(i+1+Math.ceil((c.halfTrain+620)/60))*60]
  const nodes=roadNodes(land,x,z)
  for(const low of [true,false]){
    far.update(x,z,true,true,low,'day',extent,d)
    const result=verify(scene,c,open,extent,low?2100:2880,nodes)
    console.log(JSON.stringify({key,dir,d,low,...result}))
    if(result.issues.length)process.exitCode=1
  }
  far.dispose()
}
