// Every alignment a player can drive: both directions of each route and one
// run of each express, branch and passing pattern in the timetables.
import {readFileSync,readdirSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../../native/assets/data/seoul.json' with {type:'json'}
import {routes} from '../../src/seoul/network.ts'
import {guroLocal} from '../../src/seoul/guro-profile.ts'

export function* journeys(keys=[],services=false){
  const selected=key=>!keys.length||keys.includes(key)
  for(const key of Object.keys(routes).filter(selected)){
    const end=key==='K9X'?db.K9.stops.length-2:db[key].stops.length-1
    for(const dir of [1,-1])yield {key,dir,start:dir===1||key==='K2'?0:end}
  }
  if(!services)return
  const url=new URL('../../native/assets/data/service/',import.meta.url),seen=new Set()
  for(const file of readdirSync(url).filter(f=>f.endsWith('.bin')).sort()){
    const runs=JSON.parse(gunzipSync(readFileSync(new URL(file,url))))
    for(const run of runs){
      const [,type,key,dir,stops]=run
      if(!selected(key)||type==='일반'&&!guroLocal({run}))continue
      const branch=key==='Kd'&&stops.some(([i])=>db[key].stops[i][1]==='오이도')
      const pass=key.startsWith('Kc')&&stops.some(([i,arrival],j)=>j>0&&!arrival&&db[key].stops[i][0]==='K119')
      const id=JSON.stringify([key,type,dir,branch,pass])
      if(seen.has(id))continue
      seen.add(id)
      yield {key,dir,start:stops[0][0],booking:{run,runs:[],day:Number(file.at(-5)),at:0}}
    }
  }
}
