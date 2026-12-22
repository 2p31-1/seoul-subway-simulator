import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Clearance} from '../src/scene/clearance.ts'
import {roadGrade} from '../src/scene/road-grade.ts'
import {SeoulLand,bridgeRoads} from '../src/scene/seoul-land.ts'
import {decodeCover} from '../src/seoul/cover.ts'
import {gyeyangOverpass} from '../src/scene/arex-road.ts'

const bytes=name=>gunzipSync(readFileSync('public/data/seoul-'+name+'.bin'))
const [source]=JSON.parse(bytes('streets'))

const raster=JSON.parse(bytes('dem')),cover=decodeCover(Uint8Array.from(bytes('cover')).buffer)

test('Jangje-ro clears the airport railway and comes back down on both sides of Gyeyang',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'Ke',dir>0?0:db.Ke.stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    const clearance=new Clearance(c),roads=bridgeRoads(c,source),land=new SeoulLand({},c,{},clearance)
    Object.assign(land,{roads,raster,cover})
    land.shapeTerrain()
    const grade=roadGrade(c,land,clearance,roads)
    land.roadSurface=grade
    // The Ke table inherits every untouched cell from the common one.
    const all=[]
    for(const k in roads)all.push(...roads[k])
    const rows=[...new Set(all)].filter(r=>gyeyangOverpass(c,r))
    assert.ok(rows.length>=6)
    const st=c.stations.find(s=>s.stop.code==='A06').d
    let crossings=0
    for(const r of rows){
      const p=grade.profile(r)
      for(let d=st-400;d<=st+400;d+=2){
        const f=c.frame(d),l=(r[2]-r[0])**2+(r[3]-r[1])**2,t=((f.x-r[0])*(r[2]-r[0])+(f.z-r[1])*(r[3]-r[1]))/l
        if(t<0||t>1||Math.hypot(r[0]+(r[2]-r[0])*t-f.x,r[1]+(r[3]-r[1])*t-f.z)>1.5)continue
        crossings++
        const gap=p.a+(p.b-p.a)*t-f.y
        // The girders reach 1.6 m below the road surface.
        assert.ok(gap>10.5&&gap<13,String(gap))
      }
    }
    assert.ok(crossings>0)
    // The approaches keep a drivable slope down to the mapped bridge ends.
    for(const row of all)if(row[4]===20&&row[5]&&Math.abs(row[0]+21130)<140&&Math.abs(row[1]+650)<300){
      const p=grade.profile(row),l=Math.hypot(row[2]-row[0],row[3]-row[1])
      assert.ok(Math.abs(p.a-p.b)/l<.075)
    }
  }
})
