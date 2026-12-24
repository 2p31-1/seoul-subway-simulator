// node scripts/seoul/audit-road-grade.mjs [K1 K2 K7 Ke ...]
// Compare the same corrected rows and rail-cut DEM with and without
// network grading. Count a 250 m cell once per simulated course.
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../../native/assets/data/seoul.json' with {type:'json'}
import {Course} from '../../src/course.ts'
import {decodeCover} from '../../src/seoul/cover.ts'
import {departure} from '../../src/seoul/network.ts'
import {Clearance} from '../../src/scene/clearance.ts'
import {corrected,roadGrade} from '../../src/scene/road-grade.ts'
import {bridgeRoads,SeoulLand} from '../../src/scene/seoul-land.ts'

const bytes=name=>gunzipSync(readFileSync(new URL('../../native/assets/data/seoul-'+name+'.bin',import.meta.url)))
const [source]=JSON.parse(bytes('streets'))
const raster=JSON.parse(bytes('dem')),cover=decodeCover(Uint8Array.from(bytes('cover')).buffer)

function audit(code,dir){
  const {plan,tracks}=departure(db,code,0,dir)
  const c=new Course(plan.line,dir,tracks)
  const clearance=new Clearance(c)
  const roads=bridgeRoads(c,source),land=new SeoulLand({},c,{},clearance)
  Object.assign(land,{roads,raster,cover})
  land.shapeTerrain()
  const cells=new Set()
  for(let d=0;d<c.length;d+=50){
    if(c.tunnel(d))continue
    const p=c.frame(d),u=Math.floor(p.x/250),v=Math.floor(p.z/250)
    for(let i=u-2;i<=u+2;i++)for(let j=v-2;j<=v+2;j++)cells.add(i+','+j)
  }
  const grade=roadGrade(c,land,clearance,roads)
  land.roadSurface=grade
  const rows=[]
  for(const key of cells)for(const row of corrected(roads[key]??[])){
    if(Math.hypot(row[2]-row[0],row[3]-row[1])>=1)rows.push(row)
  }
  const start=performance.now()
  for(const r of rows)grade.profile(r)
  const ms=Math.round(performance.now()-start)
  function measure(sample,terrain){
    const nodes=new Map()
    let over12=0,over19=0,max=0,steps=0,buried=0,at
    for(const r of rows){
      const [x,z,u,v]=r,{a,b}=sample(r)
      const slope=Math.abs(a-b)/Math.hypot(x-u,z-v)
      if(slope>.12+1e-6)over12++
      if(slope>.19+1e-6)over19++
      if(slope>max){max=slope;at=[x,z,u,v]}
      if((a+b)/2<terrain((x+u)/2,(z+v)/2))buried++
      for(const [key,y] of [[x+','+z,a],[u+','+v,b]]){
        const h=nodes.get(key)
        if(!h)nodes.set(key,[y,y])
        else {h[0]=Math.min(y,h[0]);h[1]=Math.max(y,h[1])}
      }
    }
    for(const [a,b] of nodes.values())if(b-a>.1)steps++
    return {over12,over19,steps,buried,maxPercent:+(100*max).toFixed(2),at}
  }
  return {code,dir,rows:rows.length,ms,before:measure(r=>grade.original(r),land.roadBase.bind(land)),after:measure(r=>grade.profile(r),land.ground.bind(land))}
}
for(const code of process.argv.length>2?process.argv.slice(2):Object.keys(db))
  for(const dir of [1,-1])console.log(JSON.stringify(audit(code,dir)))
