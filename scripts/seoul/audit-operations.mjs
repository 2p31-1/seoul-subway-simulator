// Exhaustive offline timetable replay. Use a route prefix to narrow it down.
// node scripts/seoul/audit-operations.mjs [K1...] > outputs/operations.jsonl
import {readdirSync,readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../../native/assets/data/seoul.json' with {type:'json'}
import {departure,seoulNetwork} from '../../src/seoul/network.ts'
import {corridorRuns} from '../../src/seoul/service.ts'
import {Dispatch} from '../../src/seoul/dispatch.ts'
import {Course} from '../../src/course.ts'
import {Simulation} from '../../src/simulation.ts'

import {loadDynamics} from '../../src/seoul/dynamics.ts'

if(process.argv.includes('--wasm')){
  const bytes=readFileSync(new URL('../../public/wasm/rail_core.wasm',import.meta.url))
  if(await loadDynamics(bytes)!=='wasm')throw Error('Unable to load rail_core.wasm')
}
const net=seoulNetwork(db)
const directory=new URL('../../native/assets/data/service/',import.meta.url)
const ato=process.argv.includes('--ato')
const prefixes=process.argv.slice(2).filter(p=>p!=='--ato'&&p!=='--wasm')
let n=0,errors=0
for(const file of readdirSync(directory).filter(f=>f.endsWith('.bin')).sort()){
  if(prefixes.length&&!prefixes.some(p=>file.startsWith(p.slice(0,2))))continue
  const day=Number(file[3])
  const source=JSON.parse(gunzipSync(readFileSync(new URL(file,directory))))
  for(const key of new Set(source.map(r=>r[2]))){
    if(prefixes.length&&!prefixes.some(p=>key.startsWith(p)))continue
    const runs=corridorRuns(source,key)
    for(const run of runs){
      if(run[2]!==key)continue
      const [number,type,,dir,rows]=run
      const start=rows[0][0]
      const result={key,day,number,type,dir,start,ato}
      try{
        const {plan,tracks}=departure(db,key,start,dir,{run,day,runs,at:0})
        const c=new Course(plan.line,dir,tracks)
        const sim=new Simulation(c,plan,ato?'drive':'ride')
        if(ato&&!sim.atoAvailable)continue
        n++
        const display=plan.service.runs?new Dispatch(sim,net):null
        await display?.load(sim)
        let positions=0
        const scheduled=rows.slice(1).filter(r=>r[1])
        const deadline=rows.at(-1)[1]-sim.serviceTime+3600
        let peak=0,drift=0,worst=''
        let arrivals=0,over=0
        sim.events=e=>{
          if(ato&&e==='depart'&&(!sim.ato||sim.doors>0||sim.serviceTime<sim.departureTime))throw Error('Invalid ATO dispatch')
          if(e!=='arrival')return
          if(ato&&sim.ato)throw Error('ATO stayed active at a stop')
          const row=scheduled[arrivals++]
          const station=sim.current.stop.name
          if(!row||db[key].stops[row[0]][1]!==station)throw Error('Unexpected arrival at '+station)
          if(display){
            const data=display.update(sim)
            const shown=data.calls[data.callIndex]
            if(shown?.name!==station||shown?.arrival!==row[1]||data.stations[Math.round(data.position)%data.stations.length]!==station)
              throw Error('Cab stop mismatch at '+station)
            for(const train of data.others){
              if(train.number===number||!(train.position>=0&&train.position<data.stations.length))throw Error('Invalid neighbour at '+station)
            }
            positions+=data.others.length
          }
          const delay=sim.serviceTime-row[1]
          if(Math.abs(delay)>Math.abs(peak)){peak=delay;worst=station}
          drift=delay
        }
        while(sim.phase!=='end'&&sim.elapsed<deadline){
          // Emulate Space and F from the driving cab at every station.
          if(ato){
            if(sim.phase==='stopped'||sim.phase==='open'&&sim.stage>=sim.dwell)sim.useDoor()
            if(sim.canDispatch&&!sim.ato)sim.operateATO()
          }
          sim.step(1)
          if(sim.velocity>sim.lineSpeed+1)over++
        }
        if(arrivals!==scheduled.length||sim.phase!=='end')throw Error('Incomplete run '+arrivals+'/'+scheduled.length)
        if(ato&&sim.results.some(r=>!r.automatic))throw Error('Manual run during ATO replay')
        if(sim.results.some(r=>r.corrected))throw Error('Stop correction required')
        Object.assign(result,{arrivals,positions,peak:Math.round(peak),worst,drift:Math.round(drift),over})
      }catch(e){
        errors++;result.error=e.message
      }
      console.log(JSON.stringify(result))
    }
    console.error(key,day,n,'runs,',errors,'failed')
  }
}
if(!n||errors)process.exitCode=1
