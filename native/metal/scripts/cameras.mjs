// Export the camera geometry of the WebGL build. lens.rs evaluates the same
// expressions as src/scene/world.ts, exterior.ts and flight.ts against it.
import {writeFileSync} from 'node:fs'
import {join} from 'node:path'
import db from '../../../public/data/seoul.json' with {type:'json'}
import {Course} from '../../../src/course.ts'
import {routes,departure} from '../../../src/seoul/network.ts'
import {isTube} from '../../../src/scene/way.ts'
import {bufferSite} from '../../../src/scene/buffer-stop.ts'
import {koreanEye} from '../../../src/train/crew-window.ts'

const result=[]
for(const key of Object.keys(routes)){
  const base=db[key==='K9X'?'K9':key]
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,key,dir>0?0:base.stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks),f=plan.line.train
    const tube=[]
    for(let d=-240;d<=c.length+240;d+=4){
      const on=isTube(c,d)
      if(on!==tube.at(-1)?.[1])tube.push([d,on])
    }
    const stop=bufferSite(c)
    // Positional, in the field order of Row in lens.rs.
    result.push([key,dir,koreanEye(f).toArray(),
      [f.floor,f.height,f.length,f.doors.at(-1)],f.count,f.wire>0,
      c.track.zones.map(([d,under])=>[d,!!under]),tube,stop?.dir===1?stop.face:null,
      c.stations.map(s=>[s.d,s.half,s.side,s.stop.name==='용산'])])
  }
}
writeFileSync(join(process.argv[2],'cameras.json'),JSON.stringify(result))
