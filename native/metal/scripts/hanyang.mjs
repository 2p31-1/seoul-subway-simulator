// Bake the same station geometry as the web game. No JS at runtime: the
// native renderer sweeps these profiles along its own sampled track.
import {readFileSync,writeFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {join} from 'node:path'
import {ShapeUtils,Vector2} from 'three'
import {hanyangSeoul,hillLevel,hillGrid,hanyangRoads,onHanyangHill} from '../../../src/scene/hanyang-seoul.ts'
import {campusNetwork,campusLinks,campusSteps} from '../../../src/scene/campus.ts'
import {fitBuilding,insideBuilding} from '../../../src/scene/building-clearance.ts'
import {seoulBuildingHeight} from '../../../src/scene/seoul-facades.ts'
import ways from '../../../public/data/seoul-campus.json' with {type:'json'}

const out=process.argv[2]
const materials={cement:0x42000000,tile:0x41000000,steel:0x02000000,paint:0,base:0,glass:0x43000000}
for(const dir of [1,-1]){
  const boxes=[],sweeps=[]
  const colour=(key,c)=>{
    if(!(key in materials))throw Error(`Unmapped station finish: ${key}`)
    return materials[key]|c
  }
  const batch={
    course:{dir},
    box(key,d,x,y,w,h,l,c){
      if(key==='glass')sweeps.push([d-l/2,d+l/2,[[-x,y-h/2],[-x,y+h/2]],colour(key,c)])
      else boxes.push([[d,-x,y],[w,h,l],colour(key,c)])
    },
    sweep(key,a,b,profile,c){
      sweeps.push([a,b,profile.map(([x,y])=>[-x,y]),colour(key,c)])
    }
  }
  const edge=1.61,outer=edge+6.01
  hanyangSeoul(batch,{d:0,half:105,edge},-outer,3.86+outer,1.13)
  writeFileSync(join(out,`station-${dir}.json`),JSON.stringify([boxes,sweeps]))
}
// Store the hill's blend weight and crest; the base DEM remains native.
const heights=[]
for(let z=896;z<=1280;z+=hillGrid)for(let x=5728;x<=5920;x+=hillGrid){
  const h=hillLevel(x,z,0)
  heights.push(h,1+h-hillLevel(x,z,1))
}
writeFileSync(join(out,'hill.bin'),new Uint8Array(Float32Array.from(heights).buffer))
const read=name=>JSON.parse(gunzipSync(readFileSync(new URL(`../../../public/data/seoul-${name}.bin`,import.meta.url))))
const roads=campusNetwork(read('streets')[0],ways)
const adjusted=hanyangRoads(roads)
const lanes=[]
for(const [key,rows] of Object.entries(roads)){
  if(rows===adjusted[key])continue
  rows.forEach((row,i)=>{
    const next=adjusted[key][i]
    if(row[0]!==next[0]||row[2]!==next[2]||row[4]!==next[4])
      lanes.push([row.slice(0,4),next.slice(0,8)])
  })
}
writeFileSync(join(out,'wangsimni.json'),JSON.stringify(lanes))

// Clip against both the shifted curb and campus walks before triangulating.
// Preserve the same polygon for roof, wall, and planting clearance.
const sites=read('buildings').filter(([x,z])=>onHanyangHill(x,z)).map(row=>fitBuilding(row,adjusted))
const buildings=sites.map(row=>{
  const [x,z,w,l,yaw,,,floors,,ring]=row
  const points=[]
  if(ring){
    for(let i=0;i<ring.length;i+=2)points.push(new Vector2(x+ring[i],z+ring[i+1]))
  }else{
    const c=Math.cos(.001*yaw),s=Math.sin(.001*yaw)
    for(const [u,v] of [[-1,-1],[1,-1],[1,1],[-1,1]])
      points.push(new Vector2(x+(c*u*w-s*v*l)/2,z+(s*u*w+c*v*l)/2))
  }
  if(!ShapeUtils.isClockWise(points))points.reverse()
  const faces=ShapeUtils.triangulateShape(points,[])
  const height=seoulBuildingHeight(row)
  return [[x,z,height,floors||Math.max(1,Math.round(height/3.5))],points.map(p=>p.toArray()),faces]
})
const nearby=[]
for(let i=22;i<=23;i++)for(let j=3;j<=5;j++)nearby.push(...adjusted[`${i},${j}`]??[])
const walks=nearby.filter(r=>campusLinks.has(r)&&onHanyangHill(r[0],r[1])&&onHanyangHill(r[2],r[3]))
const planting=[]
for(let z=948;z<1240;z+=7)for(let x=5742;x<5916;x+=7){
  const a=x+2*Math.sin(x+z),b=z+2*Math.cos(x-z)
  if(sites.some(site=>insideBuilding(site,a,b)))continue
  let distance=Infinity
  for(const [u,v,p,q,w] of nearby){
    const dx=p-u,dz=q-v
    const t=Math.max(0,Math.min(1,((a-u)*dx+(b-v)*dz)/(dx*dx+dz*dz||1)))
    distance=Math.min(distance,Math.hypot(a-u-t*dx,b-v-t*dz)-w/2)
  }
  if(distance>3.8&&distance<12)planting.push([a,b])
}
writeFileSync(join(out,'campus.json'),JSON.stringify([buildings,walks.map(r=>[...r.slice(0,5),campusSteps(r)?-1:r[6]]),planting]))
