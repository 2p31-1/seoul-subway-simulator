// node scripts/seoul/audit-woodland.mjs [--before] [K1 Kf K7 Ke …]
// One JSON line per service and direction. Pass the --before output file to woodland.py.
// Report vegetation instances produced by SeoulLand.grove, excluding street
// and courtyard plantings. Count 16 m cells once per run, even on curves.
// coverCounts uses the cover.ts order [other, water, woodland, crop, grass].
// Each gap is [x,z,track metres,signed offset] at the first transect hit.
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../../native/assets/data/seoul.json' with {type:'json'}
import {Course} from '../../src/course.ts'
import {decodeCover,coverAt} from '../../src/seoul/cover.ts'
import {departure,routes} from '../../src/seoul/network.ts'
import {random} from '../../src/scene/geometry.ts'
import {Clearance} from '../../src/scene/clearance.ts'
import {bridgeRoads,SeoulLand} from '../../src/scene/seoul-land.ts'
import {roadGrade} from '../../src/scene/seoul-roads.ts'
import {riverCover,setHanWater} from '../../src/scene/riverside.ts'

const args=process.argv.slice(2)
const keys=args.filter(arg=>arg!=='--before')
const bin=name=>gunzipSync(readFileSync(new URL('../../native/assets/data/seoul-'+name+'.bin',import.meta.url)))
const data=name=>JSON.parse(bin(name))
const raw=bin('cover')
const sourceCover=decodeCover(raw.buffer.slice(raw.byteOffset,raw.byteOffset+raw.byteLength))
setHanWater(Uint8Array.from(bin('han-water')).buffer)
const raster=data('dem'),yards=data('yards'),[roads]=data('streets')
const woodland=args.includes('--before')?{}:data('woodland')
const id=(u,v)=>u*65536+v

function audit(key,dir){
  const start=dir>0||key==='K2'?0:key==='K9X'?db.K9.stops.length-2:db[key].stops.length-1
  const {plan,tracks}=departure(db,key,start,dir)
  const course=new Course(plan.line,dir,tracks)
  const cover=riverCover(course,sourceCover)
  const cells=new Set(),tiles=new Set(),points=[]
  const coverCounts=[0,0,0,0,0]
  for(let d=0;d<course.length;d+=12){
    if(course.tunnel(d))continue
    const p=course.frame(d)
    for(let r=-336;r<=336;r+=12){
      if(Math.abs(r)<24)continue
      const u=Math.floor((p.x-p.dz*r)/16),v=Math.floor((p.z+p.dx*r)/16)
      const code=id(u,v)
      if(cells.has(code))continue
      cells.add(code)
      const x=16*u+8,z=16*v+8
      const type=coverAt(cover,x,z)
      coverCounts[type]++
      if(type!==2)continue
      points.push([x,z,d,r])
      // Include neighbouring tiles whose secondary trees lean across a seam.
      for(let i=Math.floor((x-32)/250);i<=Math.floor((x+32)/250);i++)
        for(let j=Math.floor((z-32)/250);j<=Math.floor((z+32)/250);j++)tiles.add(i+','+j)
    }
  }
  const gaps=[]
  let blocked=0
  if(tiles.size){
    const kit={has:()=>true}
    const envelope=new Clearance(course)
    const land=new SeoulLand({},course,kit,envelope)
    Object.assign(land,{cover,raster,yards,woodland,roads:bridgeRoads(course,roads)})
    land.shapeTerrain()
    land.roadSurface=roadGrade(course,land,envelope,land.roads)
    const roots=new Map()
    const probe={kit,add(shape,key,matrix){
      if(key!=='Seoul foliage')return
      const e=matrix.elements,x=e[12],z=e[14]
      if(e[5]<4)return // Low brush alone does not provide a tree canopy.
      const k=id(Math.floor(x/16),Math.floor(z/16))
      if(!roots.has(k))roots.set(k,[])
      roots.get(k).push([x,z])
    }}
    for(const tile of tiles){
      const [i,j]=tile.split(',').map(Number)
      land.grove(probe,i,j,random(i*7821+j*1309))
    }
    for(const [x,z,d,r] of points){
      let nearest=Infinity
      for(let i=Math.floor(x/16)-1;i<=Math.floor(x/16)+1;i++){
        for(let j=Math.floor(z/16)-1;j<=Math.floor(z/16)+1;j++){
          for(const [a,b] of roots.get(id(i,j))??[])nearest=Math.min(nearest,(x-a)**2+(z-b)**2)
        }
      }
      if(nearest<16*16)continue
      // Reserve a 7.56 m radius for the crown, brush and their clearance.
      if(land.root(x,z,12)===undefined){blocked++;continue}
      gaps.push([x,z,d,r])
    }
  }
  return {key,dir,coverCounts,blocked,gaps}
}
for(const key of keys.length?keys:Object.keys(routes))for(const dir of [1,-1]){
  const result=audit(key,dir)
  console.log(JSON.stringify(result))
  console.error(key,dir,result.coverCounts.join('/'),result.blocked,result.gaps.length)
}
