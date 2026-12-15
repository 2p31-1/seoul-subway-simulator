import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {Course} from '../src/course.ts'
import {SeoulLand} from '../src/scene/seoul-land.ts'
import {decodeCover} from '../src/seoul/cover.ts'
import {departure} from '../src/seoul/network.ts'
import {waterLevel} from '../src/scene/riverside.ts'
import db from '../public/data/seoul.json' with {type:'json'}

const unz=name=>gunzipSync(readFileSync(new URL('../public/data/seoul-'+name+'.bin',import.meta.url)))
const raster=JSON.parse(unz('dem')),cover=decodeCover(Uint8Array.from(unz('cover')).buffer)
for(const dir of [1,-1]){
  test('Cheongdam preserves Ttukseom park and a continuous Han channel in direction '+dir,()=>{
    const {plan,tracks}=departure(db,'K7',0,dir)
    const course=new Course(plan.line,dir,tracks)
    const land=new SeoulLand(null,course,null,null)
    Object.assign(land,{raster,cover})
    land.shapeTerrain()
    const water=waterLevel(course,...course.track.water[0])
    const station=course.stations.find(s=>s.stop.name==='자양')
    // Windows within each bank checked against 2025-07-10 Sentinel-2.
    // Sample the DEM interpolation too, not just the WorldCover classes.
    for(let offset=112;offset<=896;offset+=8){
      const p=course.frame(station.d+dir*offset)
      if(offset<=232)assert.ok(land.ground(p.x,p.z)>water,'park submerged at '+offset)
      if(offset<352)continue
      for(let side=-288;side<=288;side+=8){
        const h=land.ground(p.x+p.dz*side,p.z-p.dx*side)
        assert.ok(h<water,'terrain breaks water surface at '+offset+' / '+side+' m')
      }
    }
  })
}
