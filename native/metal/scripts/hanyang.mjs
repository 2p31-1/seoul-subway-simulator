// Bake the same station geometry as the web game. No JS at runtime: the
// native renderer sweeps these profiles along its own sampled track.
import {readFileSync,writeFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {join} from 'node:path'
import {hanyangSeoul,hillLevel,hillGrid,hanyangRoads} from '../../../src/scene/hanyang-seoul.ts'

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
const [roads]=JSON.parse(gunzipSync(readFileSync(new URL('../../../public/data/seoul-streets.bin',import.meta.url))))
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
