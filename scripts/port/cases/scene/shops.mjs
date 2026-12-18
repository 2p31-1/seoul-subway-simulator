// storefronts.ts·shopfronts.ts·korean-cafes.ts: 점포 배치와 전면 형상, 간판 그림.
import fs from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {Storefronts,shops,storefrontSite} from '../../../../src/scene/storefronts.ts'
import {Shopfronts,shopLayout} from '../../../../src/scene/shopfronts.ts'
import {onHanyangHill} from '../../../../src/scene/hanyang-seoul.ts'
import {batch,finished,land,ops} from './city-kit.mjs'

const read=name=>JSON.parse(gunzipSync(fs.readFileSync(new URL('../../../../public/data/seoul-'+name+'.bin',import.meta.url))))
const key=(x,z)=>x*262144+z,blocks=new Map()
for(const row of read('buildings'))blocks.set(key(row[0],row[1]),row)
const tenants=new Map()
for(const s of read('shops'))tenants.set(key(s[0],s[1]),[...tenants.get(key(s[0],s[1]))??[],s])
const storeRows=shops.map(s=>blocks.get(key(s[0],s[1]))).filter(Boolean)
const sites=storeRows.flatMap((row,i)=>[8,3,26.5].map(h=>[row,h+i%5]))
const modes=['day','dusk','night']
const numbers=row=>[...row.slice(0,9),...Array(Math.max(0,9-row.length)).fill(0)].map(v=>v??0)
const block=row=>({n:numbers(row),outline:row[9]??null})
const layouts=[...tenants].map(([k,s],i)=>[blocks.get(k),s,1+i%7]).filter(([row],i)=>row&&!onHanyangHill(row[0],row[1]))
const tiles=[]
for(let i=0;i<60;i++)tiles.push({mode:modes[i%3],rows:layouts.filter((_,k)=>k%60===i).slice(0,14)})
const front=s=>[s.x,s.z,s.angle,s.width,s.offset,s.edge,s.name,s.kind,s.density,s.floor,s.floors,s.known,s.seed]
function tile({mode,rows}){
  const b=batch(),shops=new Shopfronts()
  for(const [row,s,floors] of rows)shops.add(b,shopLayout(row,s,floors),land.ground(row[0],row[1])+.4,3.1,land,mode)
  b.finish();shops.finish(b)
  return b
}
function stores(mode,k){
  const b=batch(),fronts=new Storefronts(),kept=[]
  storeRows.filter((_,i)=>i%3===k).forEach(row=>{
    const site=storefrontSite(row,9)
    if(site)kept.push(fronts.add(b,site,land.ground(site.x,site.z)+3.2+kept.length%4*.35,land,mode))
  })
  b.finish();fronts.finish(b)
  return {b,kept}
}
const drawing=b=>b.group.children.filter(o=>!o.isInstancedMesh).map(o=>ops(o.material.map))
export default {
  sites:()=>({input:sites.map(([row,h])=>({...block(row),h})),output:sites.map(([row,h])=>{
    const s=storefrontSite(row,h);return s?[s.x,s.z,s.angle,s.width,s.brand]:null})}),
  layouts:()=>({input:layouts.map(([row,,floors])=>({...block(row),floors})),output:layouts.map(([row,s,floors])=>shopLayout(row,s,floors).map(front))}),
  stores:()=>({input:modes.map((mode,k)=>({mode,rows:storeRows.filter((_,i)=>i%3===k).map(block)})),output:modes.map((mode,k)=>{
    const {b,kept}=stores(mode,k);return {kept,...finished(b)}})}),
  tiles:()=>({input:tiles.map(t=>({mode:t.mode,rows:t.rows.map(([row,,floors])=>({...block(row),floors}))})),output:tiles.map(t=>finished(tile(t)))}),
  drawings:()=>{
    const list=tiles.slice(0,24).map(t=>drawing(tile(t))),store=drawing(stores('day',0).b)[0]
    return {input:{tiles:tiles.slice(0,24).map((t,i)=>({mode:t.mode,rows:t.rows.map(([row,,floors])=>({...block(row),floors})),ops:list[i]})),store},
      output:{tiles:list.map(l=>l.map(()=>'same')),store:'same'}}
  }
}
